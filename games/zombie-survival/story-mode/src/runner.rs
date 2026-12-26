//! Headless deterministic 60 Hz mission runner.
//!
//! Runs any validated [`MissionDef`] without a browser, renderer, or audio
//! backend. Frame rate and audio never decide simulation outcomes.

use crate::contracts::{BossContractState, BossResolution, CompanionCommand, CompanionState};
use crate::dialogue::{DialogueLine, DialogueState, DialogueTrigger, SubtitleCue};
use crate::mission::{ActiveMissionState, MissionDef};
use crate::registry::{CampaignFlags, DecisionBranch, DecisionFlag, MissionId};
use rg_abilities::Tick;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// One discrete post-motion input submitted to [`MissionRunner::step`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunnerInput {
    /// Whether the simulation is paused (ticks do not advance when true).
    pub paused: bool,
    /// Whether the player is currently in active danger (pauses dialogue).
    pub in_danger: bool,
    /// Confirmed fact classes emitted on this tick (`fact_class -> count delta`).
    pub facts: Vec<(u16, u32)>,
    /// Optional explicit choice commit (`(choice_id, option_id)`).
    pub commit_choice: Option<(String, String)>,
    /// Optional dialogue completion signal (player/auto advance).
    pub finish_dialogue: bool,
    /// Optional failure recovery trigger ID.
    pub trigger_recovery: Option<String>,
    /// Optional companion command.
    pub companion_command: Option<CompanionCommand>,
    /// Optional boss resolution event.
    pub resolve_boss: Option<BossResolution>,
}

/// Deterministic event emitted by one 60 Hz runner tick.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RunnerEvent {
    /// A subtitle cue began displaying (guaranteed free of acting notes).
    Subtitle(SubtitleCue),
    /// Active dialogue was paused by danger.
    DialogueInterrupted,
    /// A beat completed and the mission advanced.
    BeatCompleted(String),
    /// A checkpoint was reached.
    CheckpointReached(String),
    /// A persistent campaign decision was recorded.
    DecisionRecorded {
        /// Decision flag.
        flag: DecisionFlag,
        /// Selected branch.
        branch: DecisionBranch,
    },
    /// Failure recovery moved play to a safe fallback target.
    Recovered {
        /// Trigger ID.
        trigger_id: String,
        /// Fallback target.
        fallback_target: String,
    },
    /// Boss encounter resolved.
    BossResolved {
        /// Resolution method.
        how: BossResolution,
        /// False when running a practice copy.
        awards_supplies: bool,
    },
    /// The entire mission completed.
    MissionCompleted(MissionId),
}

/// Self-contained headless 60 Hz runner for one [`MissionDef`].
#[derive(Clone, Debug)]
pub struct MissionRunner {
    /// Current 60 Hz simulation tick.
    pub tick: Tick,
    /// Loaded mission definition.
    pub mission: MissionDef,
    /// Runtime progress inside `mission`.
    pub state: ActiveMissionState,
    /// Campaign flags ledger.
    pub flags: CampaignFlags,
    /// Dialogue lines indexed by trigger order.
    pub script: Vec<DialogueLine>,
    /// Dialogue playback state (once-only + interrupt/resume).
    pub dialogue: DialogueState,
    /// Optional active companion.
    pub companion: Option<CompanionState>,
    /// Optional active boss contract.
    pub boss: Option<BossContractState>,
    /// True once all beats in `mission` have completed.
    pub completed: bool,
    /// Objective ID -> accumulated counts within the current run.
    choice_flags: BTreeMap<(String, String), (DecisionFlag, DecisionBranch)>,
}

impl MissionRunner {
    /// Creates a new headless runner at tick 0 for `mission`.
    pub fn new(mission: MissionDef, script: Vec<DialogueLine>, flags: CampaignFlags) -> Self {
        let mut choice_flags = BTreeMap::new();
        for ch in &mission.choices {
            if let Some(flag) = ch.flag {
                for opt in &ch.options {
                    if let Some(branch) = opt.branch {
                        choice_flags.insert((ch.id.clone(), opt.id.clone()), (flag, branch));
                    }
                }
            }
        }
        let state = ActiveMissionState::new(&mission);
        let mut runner = Self {
            tick: 0,
            mission,
            state,
            flags,
            script,
            dialogue: DialogueState::default(),
            companion: None,
            boss: None,
            completed: false,
            choice_flags,
        };
        runner.trigger_beat_dialogue(0, false);
        runner
    }

    fn trigger_beat_dialogue(&mut self, beat_idx: usize, in_danger: bool) -> Vec<RunnerEvent> {
        let Some(beat) = self.mission.beats.get(beat_idx) else {
            return Vec::new();
        };
        let beat_id = beat.id.clone();
        let mut events = Vec::new();
        for line in self.script.clone() {
            if matches!(&line.trigger, DialogueTrigger::OnBeatStart(id) if id == &beat_id)
                && let Some(cue) = self.dialogue.enqueue(line, in_danger)
            {
                events.push(RunnerEvent::Subtitle(cue));
            }
        }
        events
    }

    /// Advances the simulation by exactly one 60 Hz tick.
    pub fn step(&mut self, input: RunnerInput) -> Vec<RunnerEvent> {
        if input.paused {
            return Vec::new();
        }
        self.tick = self.tick.saturating_add(1);
        let mut events = Vec::new();

        // Dialogue danger interrupt / safe resume.
        if input.in_danger {
            if self.dialogue.interrupt_for_danger() {
                events.push(RunnerEvent::DialogueInterrupted);
            }
        } else if input.finish_dialogue {
            if let Some(cue) = self.dialogue.finish_active(false) {
                events.push(RunnerEvent::Subtitle(cue));
            }
        } else if let Some(cue) = self.dialogue.resume_if_safe(false) {
            events.push(RunnerEvent::Subtitle(cue));
        }

        // Companion command.
        if let (Some(cmd), Some(comp)) = (input.companion_command, self.companion.as_mut()) {
            comp.issue(cmd, comp.rally_anchor);
        }

        // Boss resolution.
        if let (Some(how), Some(boss)) = (input.resolve_boss, self.boss.as_mut()) {
            let awards_supplies = boss.resolve(how);
            events.push(RunnerEvent::BossResolved {
                how,
                awards_supplies,
            });
        }

        // Failure recovery.
        if let Some(trigger_id) = input.trigger_recovery
            && let Some(rule) = self
                .mission
                .failure_recovery
                .iter()
                .find(|r| r.trigger_id == trigger_id)
        {
            self.state.recovery_count = self.state.recovery_count.saturating_add(1);
            events.push(RunnerEvent::Recovered {
                trigger_id,
                fallback_target: rule.fallback_target.clone(),
            });
        }

        // Explicit choice commit (no timed defaults).
        if let Some((choice_id, option_id)) = input.commit_choice
            && let Some(&(flag, branch)) = self
                .choice_flags
                .get(&(choice_id.clone(), option_id.clone()))
        {
            self.state
                .choices_made
                .insert(choice_id.clone(), option_id.clone());
            self.flags.set_decision(flag, branch);
            events.push(RunnerEvent::DecisionRecorded { flag, branch });
            for line in self.script.clone() {
                if matches!(&line.trigger, DialogueTrigger::OnChoice(id) if id == &option_id)
                    && let Some(cue) = self.dialogue.enqueue(line, input.in_danger)
                {
                    events.push(RunnerEvent::Subtitle(cue));
                }
            }
        }

        if self.completed {
            return events;
        }

        // Apply confirmed facts to current beat objectives.
        let beat_idx = self.state.beat_index;
        let Some(beat) = self.mission.beats.get(beat_idx).cloned() else {
            self.completed = true;
            return events;
        };

        for (fact_class, delta) in input.facts {
            for obj in &beat.objectives {
                if obj.fact_class == fact_class {
                    let count = self
                        .state
                        .objective_counts
                        .entry(obj.id.clone())
                        .or_insert(0);
                    *count = count.saturating_add(delta).min(obj.threshold);
                }
            }
        }

        let done_count = beat
            .objectives
            .iter()
            .filter(|o| self.state.objective_counts.get(&o.id).copied().unwrap_or(0) >= o.threshold)
            .count();
        let beat_done = match beat.join {
            crate::mission::JoinPolicy::All => done_count == beat.objectives.len(),
            crate::mission::JoinPolicy::Any => done_count > 0,
            crate::mission::JoinPolicy::Threshold(n) => n > 0 && done_count >= n,
        };

        if beat_done {
            self.state.completed_beats.insert(beat.id.clone());
            events.push(RunnerEvent::BeatCompleted(beat.id.clone()));

            // Update checkpoint if one matches this beat.
            if let Some(cp) = self
                .mission
                .checkpoints
                .iter()
                .find(|c| c.beat_id == beat.id)
            {
                self.state.last_checkpoint = Some(cp.id.clone());
                events.push(RunnerEvent::CheckpointReached(cp.id.clone()));
            }

            self.state.beat_index += 1;
            if self.state.beat_index >= self.mission.beats.len() {
                self.completed = true;
                events.push(RunnerEvent::MissionCompleted(self.mission.id));
            } else {
                events.extend(self.trigger_beat_dialogue(self.state.beat_index, input.in_danger));
            }
        }

        events
    }
}

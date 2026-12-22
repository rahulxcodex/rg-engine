//! Campaign mission/objective state machine, fact-indexed Phase 5 updates, merge branch
//! cancellation, durable one-time reward grants, dialogue recovery, and sequence skip (`13.2`, `13.3`).

use rg_core::{EventId, LocaleId};
use rg_infra::vfs::{IdempotentOutbox, RewardGrantKey};
use std::collections::{BTreeMap, BTreeSet};

/// Lifecycle state of one mission (`docs/logic/13.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MissionState {
    /// Prerequisites not yet satisfied.
    Unavailable,
    /// Eligible to start; visible only to eligible participants.
    Available,
    /// Currently running with an active activation ID.
    Active {
        /// Unique activation iteration.
        iteration: u32,
    },
    /// Suspended with saved progress.
    Suspended {
        /// Preserved iteration.
        iteration: u32,
    },
    /// Completed or terminated (re-entry uses a strictly new iteration ID).
    Terminal {
        /// Last iteration.
        iteration: u32,
        /// Whether completed successfully.
        succeeded: bool,
    },
}

/// Join rule combining multiple objectives (`13.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectiveJoin {
    /// Every objective must meet its threshold.
    All,
    /// Any single objective meeting its threshold finishes the mission.
    Any,
    /// At least `required` objectives must meet their thresholds.
    Threshold(usize),
}

/// One objective counter inside an active mission (`13.2`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectiveProgress {
    /// Objective ID.
    pub id: String,
    /// Matching fact tag class.
    pub fact_class: u16,
    /// Current count (clamped to `threshold`).
    pub count: u32,
    /// Required target count.
    pub threshold: u32,
}

impl ObjectiveProgress {
    /// Returns `true` when threshold has been reached.
    pub const fn is_complete(&self) -> bool {
        self.count >= self.threshold
    }
}

/// One mission record inside [`CampaignState`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissionRecord {
    /// Stable mission ID.
    pub id: String,
    /// Current state.
    pub state: MissionState,
    /// Prerequisite mission IDs.
    pub prerequisites: Vec<String>,
    /// Objectives in this mission.
    pub objectives: Vec<ObjectiveProgress>,
    /// Join policy.
    pub join: ObjectiveJoin,
    /// Exclusive sibling branches canceled on completion of this merge mission (`13.2`).
    pub cancel_branches_on_complete: Vec<String>,
    /// Reward ID granted on completion.
    pub reward_id: Option<String>,
    /// Whether the reward is repeatable per iteration (default `false` = one-time durable grant!).
    pub reward_repeatable: bool,
}

/// Authoritative campaign state (`docs/logic/13.2`, `13.3`).
#[derive(Debug, Clone)]
pub struct CampaignState {
    /// Durable campaign slot identifier.
    pub slot_id: String,
    /// Current chapter ID.
    pub chapter_id: String,
    /// All missions keyed deterministically.
    pub missions: BTreeMap<String, MissionRecord>,
    /// Durable completed mission IDs.
    pub completed: BTreeSet<String>,
    /// Durable reward grant ledger preventing duplicate rewards across retries/restarts.
    pub reward_ledger: IdempotentOutbox,
    /// Facts already consumed by each mission activation.
    consumed_facts: BTreeSet<(String, u32, EventId)>,
}

impl CampaignState {
    /// Creates a campaign bound to `slot_id` and `chapter_id`.
    pub fn new(slot_id: impl Into<String>, chapter_id: impl Into<String>) -> Self {
        Self {
            slot_id: slot_id.into(),
            chapter_id: chapter_id.into(),
            missions: BTreeMap::new(),
            completed: BTreeSet::new(),
            reward_ledger: IdempotentOutbox::default(),
            consumed_facts: BTreeSet::new(),
        }
    }

    /// Re-evaluates `Unavailable -> Available` transitions against `self.completed`.
    pub fn refresh_availability(&mut self) {
        let completed = self.completed.clone();
        for m in self.missions.values_mut() {
            if m.state == MissionState::Unavailable
                && m.prerequisites.iter().all(|p| completed.contains(p))
            {
                m.state = MissionState::Available;
            }
        }
    }

    /// Starts or retries `mission_id` with a fresh iteration ID while retaining durable one-time grants (`13.2`).
    pub fn start_mission(&mut self, mission_id: &str) -> Option<u32> {
        let m = self.missions.get_mut(mission_id)?;
        let next_iter = match m.state {
            MissionState::Available => 1,
            MissionState::Terminal { iteration, .. } => iteration.saturating_add(1),
            _ => return None,
        };
        for obj in &mut m.objectives {
            obj.count = 0;
        }
        m.state = MissionState::Active {
            iteration: next_iter,
        };
        Some(next_iter)
    }

    /// Processes Phase 5 confirmed facts across active missions (each fact updates an objective
    /// at most once per activation; rewards use durable slot/mission/reward/beneficiary keys).
    /// Resolves exclusive sibling cancellations before committing later completions on the same tick.
    pub fn advance_phase5(&mut self, facts: &[(EventId, u16)], beneficiary: &str) -> Vec<String> {
        let mut newly_completed = Vec::new();
        let mut canceled_this_tick: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        let ids: Vec<String> = self.missions.keys().cloned().collect();

        // Phase A: apply facts to all active missions.
        let mut met_ids = Vec::new();
        for id in &ids {
            let m = self.missions.get_mut(id).unwrap();
            let MissionState::Active { iteration } = m.state else {
                continue;
            };
            for &(event_id, fact_class) in facts {
                if !self
                    .consumed_facts
                    .insert((id.clone(), iteration, event_id))
                {
                    continue;
                }
                for obj in &mut m.objectives {
                    if obj.fact_class == fact_class && obj.count < obj.threshold {
                        obj.count += 1;
                    }
                }
            }
            if m.objectives.is_empty() {
                continue;
            }
            let done_count = m.objectives.iter().filter(|o| o.is_complete()).count();
            let met = match m.join {
                ObjectiveJoin::All => done_count == m.objectives.len(),
                ObjectiveJoin::Any => done_count > 0,
                ObjectiveJoin::Threshold(n) => n > 0 && done_count >= n,
            };
            if met {
                met_ids.push(id.clone());
            }
        }

        // Phase B: commit completions in canonical ID order, canceling mutually-exclusive siblings
        // immediately so no two exclusive branches can both complete & claim rewards in one tick.
        for id in met_ids {
            if canceled_this_tick.contains(&id) {
                continue;
            }
            let (iteration, reward_opt, reward_repeatable, cancels) = {
                let m = self.missions.get_mut(&id).unwrap();
                let MissionState::Active { iteration } = m.state else {
                    continue;
                };
                m.state = MissionState::Terminal {
                    iteration,
                    succeeded: true,
                };
                (
                    iteration,
                    m.reward_id.clone(),
                    m.reward_repeatable,
                    m.cancel_branches_on_complete.clone(),
                )
            };
            self.completed.insert(id.clone());
            self.consumed_facts.retain(|(mid, _, _)| mid != &id);
            newly_completed.push(id.clone());
            for bid in cancels {
                canceled_this_tick.insert(bid);
            }
            if let Some(reward) = reward_opt {
                let grant_iter = if reward_repeatable { iteration } else { 0 };
                let _ = self.reward_ledger.claim_reward(RewardGrantKey {
                    slot_id: self.slot_id.clone(),
                    mission_id: id,
                    reward_id: reward,
                    beneficiary: beneficiary.to_string(),
                    iteration: grant_iter,
                });
            }
        }

        for bid in canceled_this_tick {
            if let Some(b) = self.missions.get_mut(&bid)
                && let MissionState::Active { iteration } = b.state
            {
                b.state = MissionState::Terminal {
                    iteration,
                    succeeded: false,
                };
                self.consumed_facts.retain(|(mid, _, _)| mid != &bid);
            }
        }
        self.refresh_availability();
        newly_completed
    }
}

/// Dialogue option evaluated at presentation and again at commit (`13.3`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogueOption {
    /// Stable response ID (language changes never alter this!).
    pub id: String,
    /// Localized text map.
    pub text: BTreeMap<LocaleId, String>,
    /// Condition currently holding.
    pub condition_met: bool,
}

/// Resolves localized dialogue text with fallback while keeping text if optional voice is absent (`13.3`).
pub fn resolve_dialogue_text(
    opt: &DialogueOption,
    requested: LocaleId,
    fallback: LocaleId,
) -> Option<&str> {
    opt.text
        .get(&requested)
        .or_else(|| opt.text.get(&fallback))
        .map(String::as_str)
}

/// Sequence marker stepped on skip: applies ONLY required intervening facts, never picks an answer (`13.3`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequenceMarker {
    /// Marker ID within the sequence activation.
    pub id: u32,
    /// Tick offset.
    pub tick_offset: u64,
    /// True if this marker stops skip (unresolved decision).
    pub is_decision_point: bool,
    /// Required intervening fact emitted even on skip.
    pub required_fact: Option<String>,
}

/// Walks a sequence forward on skip until the first unresolved decision or end (`13.3`).
/// Deduplicates required facts by `(sequence_activation_id, marker_id)`.
pub fn skip_sequence(
    activation_id: u64,
    markers: &[SequenceMarker],
    already_applied: &mut BTreeSet<(u64, u32)>,
) -> (Vec<String>, Option<u32>) {
    let mut facts = Vec::new();
    let mut ordered: Vec<_> = markers.iter().collect();
    ordered.sort_by_key(|m| m.tick_offset);
    for m in ordered {
        if m.is_decision_point {
            return (facts, Some(m.id));
        }
        if let Some(fact) = &m.required_fact
            && already_applied.insert((activation_id, m.id))
        {
            facts.push(fact.clone());
        }
    }
    (facts, None)
}

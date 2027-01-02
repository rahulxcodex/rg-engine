//! Phase 5 — The people under the hill (M17–M20, S15–S18, R05, B04, B09).
//!
//! Covers chalk country & survey rim (F4–E1–E2), rock cradle & emergency pump (E2–E3–E4),
//! extractor fans & Ana grille reunion (E4–A1–A2), and B04 Rigger + ridge shelter (A2–A3).

use crate::contracts::{BossContractState, BossPhaseCheckpoint, BossResolution, EnemyKind};
use crate::dialogue::{DeliveryChannel, DialogueLine, DialogueTrigger};
use crate::mission::{
    BeatDef, CheckpointDef, FailureRecoveryDef, JoinPolicy, MissionDef, ObjectiveDef,
};
use crate::registry::{
    BossId, CampaignFlags, DecisionBranch, FavorFaction, FragmentId, MissionId, SideOutcome,
    SideStoryId,
};
use crate::systems::travel::Pose;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::sync::OnceLock;

/// Enemies debuting in Phase 5 (`M17` Sleeper, `M19` Clinger).
pub const PHASE5_ENEMY_DEBUTS: [EnemyKind; 2] = [EnemyKind::Sleeper, EnemyKind::Clinger];

/// Reach distance (metres) for field interactions, matching Phase 1.
pub const INTERACT_REACH_M: f64 = 1.85;

/// Optional coordinate override for alternate routes.
#[derive(Clone, Debug, Deserialize)]
pub struct AltLocation {
    /// East coordinate (metres).
    pub x: f64,
    /// North coordinate (metres).
    pub z: f64,
    /// Display label when on alternate route.
    pub label: Option<String>,
}

/// One authored field stop inside `phase5-stops.json`.
#[derive(Clone, Debug, Deserialize)]
pub struct RouteStop {
    /// Stable stop ID.
    pub id: String,
    /// East coordinate (metres).
    pub x: f64,
    /// North coordinate (metres).
    pub z: f64,
    /// Primary action prompt.
    pub label: String,
    /// Optional alternate action prompt.
    pub alt: Option<String>,
    /// Optional alternate location.
    pub other: Option<AltLocation>,
    /// Beat ID (`M17A`..`M20D`).
    pub beat: String,
    /// Owning mission number (`17`..`20`).
    pub mission: u8,
    /// Anchor landmark label (`E1`..`A3`).
    pub anchor: String,
    /// Optional fragment collected at this stop (`"R05"`).
    pub fragment: Option<String>,
    /// Optional boss encountered at this stop (`"B04"`).
    pub boss: Option<String>,
    /// Primary spoken cue text.
    pub line: Option<String>,
    /// Alternate spoken cue text.
    #[serde(rename = "altLine")]
    pub alt_line: Option<String>,
    /// True if this stop ends its beat.
    #[serde(default)]
    pub end: bool,
}

/// One authored side-story task inside `phase5-jobs.json`.
#[derive(Clone, Debug, Deserialize)]
pub struct JobTask {
    /// Stable task ID (e.g. `"S15-0"`).
    pub id: String,
    /// East coordinate (metres).
    pub x: f64,
    /// North coordinate (metres).
    pub z: f64,
    /// Prompt label.
    pub label: String,
    /// Optional offer line shown on first task.
    pub offer: Option<String>,
    /// Optional alternate choice label.
    pub alt: Option<String>,
    /// Optional boss encountered at this task (`"B09"`).
    pub boss: Option<String>,
    /// Optional spoken line.
    pub line: Option<String>,
    /// Optional alternate spoken line.
    #[serde(rename = "altLine")]
    pub alt_line: Option<String>,
    /// True if this task completes the side story.
    #[serde(default)]
    pub end: bool,
}

/// One authored Phase 5 side story (`S15`–`S18`).
#[derive(Clone, Debug, Deserialize)]
pub struct SideJobDef {
    /// Canonical code (`"S15"`..`"S18"`).
    pub id: String,
    /// Numeric side-story ID (`15`..`18`).
    #[serde(rename = "sideId")]
    pub side_id: u8,
    /// Title.
    pub title: String,
    /// Giver name.
    pub giver: String,
    /// Faction granting Favor on completion.
    pub faction: String,
    /// Mission after which this job opens.
    #[serde(rename = "opensAfter")]
    pub opens_after: u8,
    /// Main mission that checks this job's outcome.
    #[serde(rename = "targetMission")]
    pub target_mission: u8,
    /// Ordered field tasks.
    pub tasks: Vec<JobTask>,
}

/// Loads all Phase 5 route stops from `phase5-stops.json`.
pub fn stops() -> &'static [RouteStop] {
    static STOPS: OnceLock<Vec<RouteStop>> = OnceLock::new();
    STOPS.get_or_init(|| {
        serde_json::from_str(include_str!("../../phase5-stops.json")).unwrap_or_default()
    })
}

/// Loads all Phase 5 side jobs (`S15`–`S18`) from `phase5-jobs.json`.
pub fn jobs() -> &'static [SideJobDef] {
    static JOBS: OnceLock<Vec<SideJobDef>> = OnceLock::new();
    JOBS.get_or_init(|| {
        serde_json::from_str(include_str!("../../phase5-jobs.json")).unwrap_or_default()
    })
}

/// Boss tell diagram & environmental answer for `B09` (White Dog).
pub const B09_TELL_DIAGRAM: &str = "B09 White Dog: white handprints on hopper lip → 0.9 s pounce. Trigger empty conveyor or hanging bowl toward unused bin; close grille or break 2 side clasps (80 each).";

/// Boss tell diagram & environmental answer for `B04` (The Rigger).
pub const B04_TELL_DIAGRAM: &str = "B04 Rigger: scattering grit & shadow → 1.4 s drop (sticks 4 s). After 2 clanks jump or duck the shin-high loose chain; pull brake over empty cradle or damage hook pins (180 total).";

/// Persistent runtime field state for Phase 5 (`M17`–`M20`, `S15`–`S18`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Phase5State {
    /// Current stop index inside [`stops`].
    pub step: usize,
    /// Per-job task progress index for `S15`–`S18` (4 jobs).
    pub jobs: [usize; 4],
    /// Alternate route choices taken by stop ID.
    pub choices: Vec<String>,
    /// Collected Phase 5 items/evidence.
    pub inventory: Vec<String>,
    /// True while Lev's radio receiver is left with Kim (`M19A`–`M20D`).
    pub radio_with_kim: bool,
    /// True once both halves of the split brass token are matched at the A2 grille.
    pub token_matched: bool,
    /// Number of workers counted at the A2 dinner grille (24 across 3 tables).
    pub dinner_count: u8,
    /// Number of emergency pump pulses fired at E4 (0..=3).
    pub pump_pulses: u8,
    /// Completed stop IDs.
    pub completed_stops: BTreeSet<String>,
    /// Common boss contract state for `B09` (White Dog, inside S15).
    pub white_dog: Option<BossContractState>,
    /// Common boss contract state for `B04` (The Rigger, inside M20C).
    pub rigger: Option<BossContractState>,
    /// M17: Survey lens usable unlock.
    #[serde(default)]
    pub survey_lens_unlocked: bool,
    /// M17: Route to quarry rim unlocked.
    #[serde(default)]
    pub quarry_rim_route_unlocked: bool,
    /// M17: Retreated up the scree via anchored handrail.
    #[serde(default)]
    pub scree_handrail_retreat: bool,
    /// M17: Rain revealed matching chalk beneath the ledge.
    #[serde(default)]
    pub rain_chalk_revealed: bool,
    /// M18: Lift shortcut unlocked.
    #[serde(default)]
    pub lift_shortcut_unlocked: bool,
    /// M18: Tipped cradle left a usable escape ladder.
    #[serde(default)]
    pub tipped_cradle_escape_ladder: bool,
    /// M18: Ana instructed Lev to bring a hand line and leave his receiver.
    #[serde(default)]
    pub ana_hand_line_instructed: bool,
    /// M19: First secure supply hatch established.
    #[serde(default)]
    pub supply_hatch_secured: bool,
    /// M19: Losing stripes revealed trail of soup tins.
    #[serde(default)]
    pub soup_tin_trail_revealed: bool,
    /// M20: S15 outcome checked before staging M20C/B04.
    #[serde(default)]
    pub s15_check: Option<String>,
    /// M20: Missed lift landed in safety net.
    #[serde(default)]
    pub safety_net_used: bool,
    /// M20: Workers moved to shelter and may appear upstairs in later scenes.
    #[serde(default)]
    pub workers_upstairs_unlocked: bool,
}

impl Phase5State {
    /// Initializes the `B09` White Dog boss contract (supports practice copies).
    pub fn start_white_dog(&mut self, is_practice: bool) -> Option<&mut BossContractState> {
        let id = BossId::new(9)?;
        Some(
            self.white_dog
                .insert(BossContractState::new(id, is_practice)),
        )
    }

    /// Initializes the `B04` Rigger boss contract (supports practice copies).
    pub fn start_rigger(&mut self, is_practice: bool) -> Option<&mut BossContractState> {
        let id = BossId::new(4)?;
        Some(self.rigger.insert(BossContractState::new(id, is_practice)))
    }

    /// Records a checkpoint for `B04` before advancing to `phase`.
    pub fn checkpoint_rigger(
        &mut self,
        phase: u8,
        objective_state: &str,
        kit_stock: u16,
        cache: u16,
        tick: u64,
    ) {
        if let (Some(id), Some(boss)) = (BossId::new(4), self.rigger.as_mut()) {
            boss.checkpoint_phase(BossPhaseCheckpoint {
                boss: id,
                phase,
                objective_state: objective_state.into(),
                kit_stock,
                remaining_cache: cache,
                tick,
            });
        }
    }

    /// Records S15 outcome prior to M20C/B04 staging.
    pub fn check_s15(&mut self, flags: &CampaignFlags) {
        if let Some(s15) = SideStoryId::new(15) {
            self.s15_check = Some(format!("{:?}", flags.side_outcome(s15)));
        }
    }

    /// Advances the active Phase 5 field stop after checking position and prerequisites.
    ///
    /// Returns `Some(beat_ended)` on success.
    pub fn interact(
        &mut self,
        player: Pose,
        id: &str,
        alt: bool,
        boss_resolution: Option<BossResolution>,
    ) -> Option<bool> {
        let stop = stops().get(self.step)?;
        if stop.id != id
            || alt && stop.alt.is_none()
            || !(player.x.is_finite() && player.z.is_finite())
        {
            return None;
        }
        let (tx, tz) = if alt {
            stop.other.as_ref().map_or((stop.x, stop.z), |o| (o.x, o.z))
        } else {
            (stop.x, stop.z)
        };
        if (player.x - tx).hypot(player.z - tz) > INTERACT_REACH_M
            && (player.x - stop.x).hypot(player.z - stop.z) > INTERACT_REACH_M
        {
            return None;
        }
        if alt {
            self.choices.push(id.into());
        }
        self.completed_stops.insert(id.into());
        match id {
            "r05_rim" => self.inventory.push("R05".into()),
            "sleepers_trail" if alt => {
                self.scree_handrail_retreat = true;
                self.inventory.push("Anchored handrail retreat".into());
            }
            "boot_chalk" => {
                self.survey_lens_unlocked = true;
                self.quarry_rim_route_unlocked = true;
                self.rain_chalk_revealed = true;
                self.inventory.push("Survey lens".into());
            }
            "cradle_ride" if alt => {
                self.tipped_cradle_escape_ladder = true;
                self.inventory.push("Tipped cradle escape ladder".into());
            }
            "pump_pulse1" => self.pump_pulses = 1,
            "pump_pulse3" => self.pump_pulses = 3,
            "return_arrows" => {
                self.lift_shortcut_unlocked = true;
                self.ana_hand_line_instructed = true;
                self.inventory.push("Lift shortcut & hand line".into());
            }
            "drop_radio" => self.radio_with_kim = true,
            "service_galleries" if alt => {
                self.soup_tin_trail_revealed = true;
                self.inventory.push("Soup tin trail".into());
            }
            "gallery_grille" => {
                self.token_matched = true;
                self.supply_hatch_secured = true;
                self.dinner_count = 24;
                self.inventory
                    .push("Supply hatch & dinner count (24)".into());
            }
            "miner_niche" => self.inventory.push("Miner tool roll (pencil left)".into()),
            "rigger_boss" => {
                if alt {
                    self.safety_net_used = true;
                    self.inventory.push("Safety net recovery".into());
                }
                let res = boss_resolution.unwrap_or(if alt {
                    BossResolution::Defeated
                } else {
                    BossResolution::Contained
                });
                let b04 = BossId::new(4)?;
                let boss = self
                    .rigger
                    .get_or_insert_with(|| BossContractState::new(b04, false));
                if boss.resolve(res) {
                    self.inventory.push("Freight lift cleared".into());
                }
            }
            "ridge_shelter" => {
                self.radio_with_kim = false;
                self.workers_upstairs_unlocked = true;
                self.inventory
                    .push("Ridge shelter & restored receiver".into());
            }
            _ => {}
        }
        self.step += 1;
        Some(stop.end)
    }

    /// Resolves one field task for Phase 5 side stories (`S15`–`S18`).
    pub fn job_action(
        &mut self,
        flags: &mut CampaignFlags,
        completed_mission: u8,
        player: Pose,
        task_id: &str,
        alt: bool,
        boss_resolution: Option<BossResolution>,
    ) -> bool {
        for (idx, job) in jobs().iter().enumerate() {
            let Some(side) = SideStoryId::new(job.side_id) else {
                continue;
            };
            let Some(step) = self.jobs.get_mut(idx) else {
                continue;
            };
            let Some(task) = job.tasks.get(*step) else {
                continue;
            };
            if task.id != task_id {
                continue;
            }
            if completed_mission < side.opens_after().number()
                || flags.side_outcome(side).is_resolved()
                || !(player.x.is_finite() && player.z.is_finite())
                || (player.x - task.x).hypot(player.z - task.z) > INTERACT_REACH_M
            {
                return false;
            }
            if alt && *step == 0 {
                return flags.record_side_outcome(side, SideOutcome::Deferred);
            }
            if alt && !task.end && task.boss.is_none() {
                return false;
            }
            if task.boss.as_deref() == Some("B09")
                && let Some(b09) = BossId::new(9)
            {
                let res = boss_resolution.unwrap_or(if alt {
                    BossResolution::Defeated
                } else {
                    BossResolution::Contained
                });
                let boss = self
                    .white_dog
                    .get_or_insert_with(|| BossContractState::new(b09, false));
                if boss.resolve(res) {
                    self.inventory.push("Rescue harness".into());
                }
            }
            if task.end {
                let outcome = if completed_mission >= side.target_beat_mission().number() {
                    SideOutcome::LateTurnIn(if alt {
                        DecisionBranch::B
                    } else {
                        DecisionBranch::A
                    })
                } else if alt {
                    SideOutcome::ChoiceB
                } else {
                    SideOutcome::ChoiceA
                };
                if !flags.record_side_outcome(side, outcome) {
                    return false;
                }
                flags.add_favor(FavorFaction::Ridge, 1);
            }
            *step += 1;
            return true;
        }
        false
    }
}

/// Returns all Phase 5 mission definitions (`M17`–`M20`).
pub fn missions() -> Vec<MissionDef> {
    type MissionSpec = (
        u8,
        &'static str,
        &'static [&'static str],
        [u16; 4],
        &'static str,
    );
    let specs: [MissionSpec; 4] = [
        (
            17,
            "Chalk country",
            &["F4", "E1", "E2"],
            [10, 15, 15, 10],
            "survey_lens",
        ),
        (
            18,
            "Everything goes down",
            &["E2", "E3", "E4"],
            [15, 15, 20, 15],
            "lift_shortcut",
        ),
        (
            19,
            "Leave it here",
            &["E4", "A1", "A2"],
            [10, 20, 15, 15],
            "supply_hatch_and_dinner_count",
        ),
        (
            20,
            "The empty harness",
            &["A2", "A3"],
            [10, 15, 25, 15],
            "ridge_shelter_and_lift_access",
        ),
    ];
    let recoveries: [(u8, &str, &str, &str); 4] = [
        (
            17,
            "sleepers_awake",
            "M17C_entry",
            "If the sleepers wake, retreat up the scree using the anchored handrail.",
        ),
        (
            18,
            "tipped_cradle",
            "M18B_entry",
            "A tipped cradle leaves a usable escape ladder.",
        ),
        (
            19,
            "lost_stripes",
            "M19B_entry",
            "Losing the stripes reveals a trail of soup tins.",
        ),
        (
            20,
            "missed_lift",
            "M20C_entry",
            "A missed lift lands in a safety net on a lower ladder.",
        ),
    ];

    specs
        .into_iter()
        .filter_map(|(num, title, route, mins, reward)| {
            let id = MissionId::new(num)?;
            let mut beats = Vec::new();
            let mut checkpoints = Vec::new();
            for (bi, ch) in ['A', 'B', 'C', 'D'].into_iter().enumerate() {
                let beat_id = format!("{}{}", id.code(), ch);
                let matching: Vec<_> = stops().iter().filter(|s| s.beat == beat_id).collect();
                let anchor = matching
                    .first()
                    .map_or(route[0].to_string(), |s| s.anchor.clone());
                let objectives: Vec<_> = matching
                    .iter()
                    .enumerate()
                    .map(|(oi, s)| ObjectiveDef {
                        id: s.id.clone(),
                        fact_class: 100 * u16::from(num) + 10 * bi as u16 + oi as u16,
                        threshold: 1,
                        label: s.label.clone(),
                    })
                    .collect();
                checkpoints.push(CheckpointDef {
                    id: format!("{beat_id}_entry"),
                    beat_id: beat_id.clone(),
                    anchor,
                    preserve_props: true,
                });
                beats.push(BeatDef {
                    id: beat_id,
                    target_minutes: mins[bi],
                    summary: objectives
                        .iter()
                        .map(|o| o.label.as_str())
                        .collect::<Vec<_>>()
                        .join(" · "),
                    objectives,
                    join: JoinPolicy::All,
                });
            }
            let failure_recovery = recoveries
                .iter()
                .filter(|(m, _, _, _)| *m == num)
                .map(|(_, trig, fb, desc)| FailureRecoveryDef {
                    trigger_id: (*trig).into(),
                    fallback_target: (*fb).into(),
                    description: (*desc).into(),
                })
                .collect();

            Some(MissionDef {
                id,
                title: title.into(),
                route: route.iter().map(|s| (*s).into()).collect(),
                target_minutes: mins.iter().sum(),
                beats,
                choices: vec![],
                checkpoints,
                failure_recovery,
                prerequisites: MissionId::new(num - 1).into_iter().collect(),
                reward_id: Some(reward.into()),
            })
        })
        .collect()
}

/// Complete Phase 5 dialogue script with acting notes kept off subtitles.
pub fn dialogue_script() -> Vec<DialogueLine> {
    let line = |id: &str,
                speaker: &str,
                text: &str,
                trigger: DialogueTrigger,
                loc: &str,
                note: Option<&str>| DialogueLine {
        id: id.into(),
        speaker: speaker.into(),
        text: text.into(),
        subtitle: None,
        trigger,
        once_only: true,
        channel: DeliveryChannel::InPerson,
        location: Some(loc.into()),
        acting_note: note.map(String::from),
    };
    let mut out = vec![
        line(
            "M17A_KIM",
            "Kim",
            "Don’t stand on the drawing. It’s the last view I have of that hill.",
            DialogueTrigger::OnBeatStart("M17A".into()),
            "Spoil camp",
            None,
        ),
        line(
            "M17B_KIM",
            "Kim",
            "Deni’s pencil line lands right on the scars. One stone broke above us. Look how far the splinters went.",
            DialogueTrigger::OnBeatStart("M17B".into()),
            "Survey rim",
            None,
        ),
        line(
            "M17C_KIM",
            "Kim",
            "Go round the ones that breathe.",
            DialogueTrigger::OnBeatStart("M17C".into()),
            "Survey rim",
            None,
        ),
        line(
            "M17D_KIM",
            "Kim",
            "That boot walked off a cliff.",
            DialogueTrigger::OnBeatStart("M17D".into()),
            "Survey rim",
            None,
        ),
        line(
            "M17D_LEV",
            "Lev",
            "Or the cliff left after.",
            DialogueTrigger::OnBeatStart("M17D".into()),
            "Survey rim",
            None,
        ),
        line(
            "M18A_YUN",
            "Yun",
            "Put a basket in for every one you take out.",
            DialogueTrigger::OnBeatStart("M18A".into()),
            "Survey rim",
            None,
        ),
        line(
            "M18B_KIM",
            "Kim",
            "There’s a landing halfway if the view gets too good.",
            DialogueTrigger::OnBeatStart("M18B".into()),
            "White pit",
            None,
        ),
        line(
            "M18C_LEV",
            "Lev",
            "Once for the channel. Twice for the nest.",
            DialogueTrigger::OnBeatStart("M18C".into()),
            "Sump shaft",
            None,
        ),
        line(
            "M18C_KIM",
            "Kim",
            "Save the third for the door.",
            DialogueTrigger::OnBeatStart("M18C".into()),
            "Sump shaft",
            None,
        ),
        line(
            "M18D_ANA",
            "Ana, telephone",
            "Draw your arrows pointing out.",
            DialogueTrigger::OnBeatStart("M18D".into()),
            "Sump shaft",
            None,
        ),
        line(
            "M18D_ANA2",
            "Ana, telephone",
            "Bring a hand line. Leave your receiver with Kim. The fans shake the plugs loose.",
            DialogueTrigger::OnBeatStart("M18D".into()),
            "Sump shaft",
            None,
        ),
        line(
            "M19A_KIM",
            "Kim",
            "You’ve been carrying your own aerial.",
            DialogueTrigger::OnBeatStart("M19A".into()),
            "Extractor stairs",
            None,
        ),
        line(
            "M19B_ANA",
            "Ana",
            "Cold air on your left.",
            DialogueTrigger::OnBeatStart("M19B".into()),
            "Extractor stairs",
            Some("through pipe"),
        ),
        line(
            "M19C_LEV",
            "Lev, whisper",
            "Dust coming down.",
            DialogueTrigger::OnBeatStart("M19C".into()),
            "Gallery grille",
            Some("beneath ceiling roost"),
        ),
        line(
            "M19C_ANA",
            "Ana",
            "Walk through it. Don’t look up.",
            DialogueTrigger::OnBeatStart("M19C".into()),
            "Gallery grille",
            Some("through pipe"),
        ),
        line(
            "M19D_ANA",
            "Ana",
            "Token first.",
            DialogueTrigger::OnBeatStart("M19D".into()),
            "Gallery grille",
            None,
        ),
        line(
            "M19D_ANA2",
            "Ana",
            "Hello, little brother.",
            DialogueTrigger::OnBeatStart("M19D".into()),
            "Gallery grille",
            Some("three tables of eight visible; W11 lifts red cap"),
        ),
        line(
            "M20A_ANA",
            "Ana",
            "His roll’s in the niche. Leave his pencil. He lent me that.",
            DialogueTrigger::OnBeatStart("M20A".into()),
            "Gallery grille",
            None,
        ),
        line(
            "M20B_ANA",
            "Ana",
            "Keep looking above it.",
            DialogueTrigger::OnBeatStart("M20B".into()),
            "Ridge shelter",
            None,
        ),
        line(
            "M20D_LEV",
            "Lev",
            "I can get you one place tonight.",
            DialogueTrigger::OnBeatStart("M20D".into()),
            "Ridge shelter",
            None,
        ),
        line(
            "M20D_ANA",
            "Ana",
            "You’ve got me confused with someone who came alone.",
            DialogueTrigger::OnBeatStart("M20D".into()),
            "Ridge shelter",
            None,
        ),
    ];
    if let Some(r05) = FragmentId::new(5) {
        out.insert(
            2,
            line(
                "R05_LEV",
                "Lev",
                "Same mark as the hole in my cuff. I can see the whole fall from here.",
                DialogueTrigger::OnFragment(r05),
                "Survey rim",
                None,
            ),
        );
    }
    if let Some(b09) = BossId::new(9) {
        out.insert(
            6,
            line(
                "B09_P1_KIM",
                "Kim",
                "My dog’s above you. Hear him?",
                DialogueTrigger::OnBossPhase {
                    boss: b09,
                    phase: 1,
                },
                "White pit",
                None,
            ),
        );
    }
    if let Some(b04) = BossId::new(4) {
        out.insert(
            21,
            line(
                "B04_P1_ANA",
                "Ana",
                "Grit on your deck!",
                DialogueTrigger::OnBossPhase {
                    boss: b04,
                    phase: 1,
                },
                "Ridge shelter",
                None,
            ),
        );
    }
    out
}

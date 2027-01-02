//! Phase 6 — Six missing seconds (M21–M24, S19–S22, R06, B05).
//!
//! Covers Ana's listening post & R06 (A3–A4–B1), the soundproofed forest studio
//! & VOICE confession (B1–B3), the high-water mark & infirmary shift (B4–C1–C2),
//! and the drowned hotel + B05 Bathers + SPILL WARNING (C2–C3–C4).

use crate::contracts::{BossContractState, BossPhaseCheckpoint, BossResolution};
use crate::dialogue::{DeliveryChannel, DialogueLine, DialogueTrigger};
use crate::mission::{
    BeatDef, CheckpointDef, ChoiceDef, ChoiceOptionDef, FailureRecoveryDef, JoinPolicy, MissionDef,
    ObjectiveDef,
};
use crate::registry::{
    BossId, CampaignFlags, DecisionBranch, DecisionFlag, FavorFaction, FragmentId, MissionId,
    SideOutcome, SideStoryId, StormStage,
};
use crate::systems::travel::Pose;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::sync::OnceLock;

/// Reach distance (metres) for field interactions, matching Phase 1/4/5.
pub const INTERACT_REACH_M: f64 = 1.85;

/// Canonical pre-cut directive revealed in M22C regardless of VOICE branch.
pub const PRE_CUT_DIRECTIVE: &str = "Clear the square after a second bell from the far end.";

/// Canonical edited PA phrase Lev admits shortening by six seconds.
pub const EDITED_PA_PHRASE: &str = "Clear the square.";

/// Diagram shown on the second failed attempt of B05 (common boss contract).
pub const B05_TELL_DIAGRAM: &str = "Whistle + lit lane number (1.5 s) -> ripple sequence -> turn two valves in either order -> drop lane dividers or break 3 anchor floats (75 dmg each).";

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

/// One authored field stop inside `phase6-stops.json`.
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
    /// Beat ID (`M21A`..`M24D`).
    pub beat: String,
    /// Owning mission number (`21`..`24`).
    pub mission: u8,
    /// Anchor landmark label (`A3`..`C4`).
    pub anchor: String,
    /// Optional fragment collected at this stop (`"R06"`).
    pub fragment: Option<String>,
    /// Optional boss encountered at this stop (`"B05"`).
    pub boss: Option<String>,
    /// Optional decision flag committed at this stop (`"VOICE"`).
    pub decision: Option<String>,
    /// Primary spoken cue text.
    pub line: Option<String>,
    /// Alternate spoken cue text.
    #[serde(rename = "altLine")]
    pub alt_line: Option<String>,
    /// True if this stop ends its beat.
    #[serde(default)]
    pub end: bool,
}

/// One authored side-story task inside `phase6-jobs.json`.
#[derive(Clone, Debug, Deserialize)]
pub struct JobTask {
    /// Stable task ID (e.g. `"S19-0"`).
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
    /// Optional spoken line.
    pub line: Option<String>,
    /// Optional alternate spoken line.
    #[serde(rename = "altLine")]
    pub alt_line: Option<String>,
    /// True if this task completes the side story.
    #[serde(default)]
    pub end: bool,
}

/// One authored Phase 6 side story (`S19`–`S22`).
#[derive(Clone, Debug, Deserialize)]
pub struct SideJobDef {
    /// Canonical code (`"S19"`..`"S22"`).
    pub id: String,
    /// Numeric side-story ID (`19`..`22`).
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

/// Loads all Phase 6 route stops from `phase6-stops.json`.
pub fn stops() -> &'static [RouteStop] {
    static STOPS: OnceLock<Vec<RouteStop>> = OnceLock::new();
    STOPS.get_or_init(|| {
        serde_json::from_str(include_str!("../../phase6-stops.json")).unwrap_or_default()
    })
}

/// Loads all Phase 6 side jobs (`S19`–`S22`) from `phase6-jobs.json`.
pub fn jobs() -> &'static [SideJobDef] {
    static JOBS: OnceLock<Vec<SideJobDef>> = OnceLock::new();
    JOBS.get_or_init(|| {
        serde_json::from_str(include_str!("../../phase6-jobs.json")).unwrap_or_default()
    })
}

/// Persisted Phase 6 field progression state stored inside `CampaignSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Phase6State {
    /// Index of the next stop in [`stops`].
    pub step: usize,
    /// Per-side-story task index (`S19`..`S22`).
    pub jobs: [usize; 4],
    /// Completed stop IDs.
    pub completed_stops: BTreeSet<String>,
    /// Stop IDs resolved via their alternate option (`Q`).
    pub choices: Vec<String>,
    /// Evidence and tools collected during Phase 6.
    pub inventory: Vec<String>,
    /// True once the chair weight exposed the cable-station recorder (`M21C`).
    pub recorder_exposed: bool,
    /// True if a fixed sandbag replaced the dropped box (`M21C`).
    pub sandbag_used: bool,
    /// True once the three cut-tape strips were pulled from the carousel (`M22B`).
    pub tape_reassembled: bool,
    /// True if the double glass broke and the remote editing booth was used (`M22C`).
    pub remote_booth_used: bool,
    /// Full pre-cut route instruction restored after M22 regardless of VOICE branch.
    pub route_instruction: Option<String>,
    /// True if VOICE was admitted publicly (`A`), false if sent privately (`B`).
    pub voice_public: Option<bool>,
    /// True if infirmary cold boxes moved by dumbwaiter instead of lower path (`M23C`).
    pub dumbwaiter_used: bool,
    /// True once flood overlays are applied to the valley map (`M23D`).
    pub flood_overlay_active: bool,
    /// True once the drowned model town revealed the dam cable (`M24D`).
    pub dam_cable_revealed: bool,
    /// True once descent gear has been issued (`M24D`).
    pub descent_gear_issued: bool,
    /// Active/resolved common boss contract state for `B05` (The Bathers).
    pub bathers: Option<BossContractState>,
    /// M21: Master spool obtained.
    #[serde(default)]
    pub master_spool_obtained: bool,
    /// M21: Ana asked why Lev stopped speaking after "clear."
    #[serde(default)]
    pub ana_clear_question_heard: bool,
    /// M22: Sal received a preserved duplicate regardless of VOICE branch.
    #[serde(default)]
    pub sal_duplicate_preserved: bool,
    /// M23: Emergency descent to the shore unlocked.
    #[serde(default)]
    pub emergency_shore_descent_unlocked: bool,
    /// M23: Railway single safe departure window revealed.
    #[serde(default)]
    pub railway_safe_departure_window: bool,
    /// M24: Wall relief duplicate of the drowned model town noted.
    #[serde(default)]
    pub model_wall_relief_seen: bool,
    /// M24: Ana asked for a way out for everybody.
    #[serde(default)]
    pub ana_way_out_asked: bool,
}

impl Phase6State {
    /// Returns true if `stop_id` should use its alternate coordinate.
    pub fn uses_alternate(&self, stop_id: &str) -> bool {
        self.choices.iter().any(|c| c == stop_id)
    }

    /// Creates a practice copy of B05 that yields zero campaign supplies.
    pub fn new_b05_practice() -> Option<BossContractState> {
        let b05 = BossId::new(5)?;
        let mut contract = BossContractState::new(b05, true);
        contract.checkpoint_phase(BossPhaseCheckpoint {
            boss: b05,
            phase: 1,
            objective_state: "lanes_rippling".into(),
            kit_stock: 2,
            remaining_cache: 0,
            tick: 0,
        });
        Some(contract)
    }

    /// Advances the active Phase 6 field stop after checking position and prerequisites.
    ///
    /// Returns `Some(beat_ended)` on success.
    pub fn interact(
        &mut self,
        player: Pose,
        id: &str,
        alt: bool,
        flags: &mut CampaignFlags,
        boss_resolution: Option<BossResolution>,
    ) -> Option<bool> {
        let stop = stops().get(self.step)?;
        if stop.id != id
            || alt && stop.alt.is_none()
            || !(player.x.is_finite() && player.z.is_finite())
        {
            return None;
        }
        let (tx, tz) = if alt || self.uses_alternate(id) {
            if let Some(other) = &stop.other {
                (other.x, other.z)
            } else {
                (stop.x, stop.z)
            }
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
            "meal_tray" => self.inventory.push("Ana’s meal tray".into()),
            "r06_chair" => self.inventory.push("R06".into()),
            "survey_lens_view" => self.inventory.push("Valley sightline note".into()),
            "cable_station_seat" => {
                self.recorder_exposed = true;
                if alt {
                    self.sandbag_used = true;
                    self.inventory.push("Fixed sandbag".into());
                }
            }
            "lead_in_tape" => {
                self.master_spool_obtained = true;
                self.ana_clear_question_heard = true;
                self.inventory.push("Master spool".into());
            }
            "escort_sal" => self.inventory.push("Forest studio access".into()),
            "trash_carousel" => self.inventory.push("Three cut-tape strips".into()),
            "splice_phrase" => {
                self.tape_reassembled = true;
                self.remote_booth_used = alt;
                self.route_instruction = Some(PRE_CUT_DIRECTIVE.into());
            }
            "voice_choice" => {
                self.voice_public = Some(!alt);
                self.sal_duplicate_preserved = true;
                self.route_instruction = Some(PRE_CUT_DIRECTIVE.into());
                flags.set_decision(
                    DecisionFlag::Voice,
                    if alt {
                        DecisionBranch::B
                    } else {
                        DecisionBranch::A
                    },
                );
                self.inventory.push("Preserved tape duplicate".into());
            }
            "firebreak_car" => self.inventory.push("Firebreak crossing mark".into()),
            "gauge_shadows" => self.inventory.push("Flood gauge readings".into()),
            "infirmary_supplies" => {
                self.dumbwaiter_used = alt;
                self.inventory.push("Lakeside cold boxes".into());
            }
            "flood_overlay_map" => {
                self.flood_overlay_active = true;
                self.emergency_shore_descent_unlocked = true;
                self.railway_safe_departure_window = true;
                self.inventory.push("Flood overlays".into());
                self.inventory.push("Emergency shore descent".into());
            }
            "hotel_upper_floor" => self.inventory.push("Third-floor lobby key".into()),
            "broken_balconies" => self.inventory.push("Hotel emergency plans".into()),
            "bathers_boss" => {
                let res = boss_resolution.unwrap_or(if alt {
                    BossResolution::Defeated
                } else {
                    BossResolution::Contained
                });
                let b05 = BossId::new(5)?;
                let boss = self
                    .bathers
                    .get_or_insert_with(|| BossContractState::new(b05, false));
                boss.checkpoint_phase(BossPhaseCheckpoint {
                    boss: b05,
                    phase: 2,
                    objective_state: "two_valves_turned".into(),
                    kit_stock: self.inventory.len() as u16,
                    remaining_cache: 1,
                    tick: 0,
                });
                if boss.resolve(res) {
                    self.inventory.push("Drained pool shore route".into());
                }
            }
            "model_town" => {
                self.dam_cable_revealed = true;
                self.model_wall_relief_seen = true;
                self.ana_way_out_asked = true;
                self.descent_gear_issued = true;
                self.inventory.push("Descent gear".into());
                flags.storm = StormStage::SpillWarning;
            }
            _ => {}
        }
        self.step += 1;
        Some(stop.end)
    }

    /// Resolves one field task for Phase 6 side stories (`S19`–`S22`).
    pub fn job_action(
        &mut self,
        flags: &mut CampaignFlags,
        completed_mission: u8,
        player: Pose,
        task_id: &str,
        alt: bool,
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
            if alt && !task.end {
                return false;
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
                let faction = match job.faction.as_str() {
                    "Clinic" => FavorFaction::Clinic,
                    "Dock" => FavorFaction::Dock,
                    "Ridge" => FavorFaction::Ridge,
                    _ => FavorFaction::Rail,
                };
                flags.add_favor(faction, 1);
            }
            *step += 1;
            return true;
        }
        false
    }
}

/// Returns all Phase 6 mission definitions (`M21`–`M24`).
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
            21,
            "Lunch for a ghost",
            &["A3", "A4", "B1"],
            [10, 10, 20, 10],
            "master_spool",
        ),
        (
            22,
            "Room tone",
            &["B1", "B3"],
            [15, 20, 20, 15],
            "preserved_tape_copy",
        ),
        (
            23,
            "The high-water mark",
            &["B4", "C1", "C2"],
            [10, 15, 20, 10],
            "flood_overlays",
        ),
        (
            24,
            "A town underwater",
            &["C2", "C3", "C4"],
            [10, 15, 25, 15],
            "descent_gear",
        ),
    ];
    let recoveries: [(u8, &str, &str, &str); 4] = [
        (
            21,
            "dropped_box",
            "M21C_entry",
            "A dropped box can be replaced with a fixed sandbag on the chair.",
        ),
        (
            22,
            "broken_glass",
            "M22C_entry",
            "If the double glass breaks, finish splicing at the remote editing booth with captions.",
        ),
        (
            23,
            "lower_path_flooded",
            "M23C_entry",
            "If the lower path floods mid-carry, a dumbwaiter lifts both cold boxes.",
        ),
        (
            24,
            "pool_reset",
            "M24C_entry",
            "Dry gutters around the drained pool give a safe reset during B05.",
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
            let choices = if num == 22 {
                vec![ChoiceDef {
                    id: "VOICE".into(),
                    beat_id: "M22D".into(),
                    flag: Some(DecisionFlag::Voice),
                    prompt: "How does Ana hear what you took out?".into(),
                    options: vec![
                        ChoiceOptionDef {
                            id: "A".into(),
                            label: "Admit the cut publicly".into(),
                            branch: Some(DecisionBranch::A),
                            consequence_preview:
                                "Lose Saye's intro at M30; gain Ana as a live witness.".into(),
                        },
                        ChoiceOptionDef {
                            id: "B".into(),
                            label: "Send a private copy".into(),
                            branch: Some(DecisionBranch::B),
                            consequence_preview:
                                "Bypass the gate with Saye; Ana plays the original after departure."
                                    .into(),
                        },
                    ],
                }]
            } else {
                vec![]
            };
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
                choices,
                checkpoints,
                failure_recovery,
                prerequisites: MissionId::new(num - 1).into_iter().collect(),
                reward_id: Some(reward.into()),
            })
        })
        .collect()
}

fn line(
    id: &str,
    speaker: &str,
    text: &str,
    trigger: DialogueTrigger,
    location: &str,
    acting_note: Option<&str>,
) -> DialogueLine {
    let channel = if speaker.contains("radio")
        || speaker.contains("telephone")
        || speaker.contains("phone")
    {
        DeliveryChannel::Radio
    } else if speaker.contains("PA") || speaker.contains("Tape") {
        DeliveryChannel::Pa
    } else {
        DeliveryChannel::InPerson
    };
    let clean_speaker = speaker.split(',').next().unwrap_or(speaker).trim();
    DialogueLine {
        id: id.into(),
        speaker: clean_speaker.into(),
        channel,
        location: Some(location.into()),
        text: text.into(),
        subtitle: None,
        acting_note: acting_note.map(String::from),
        trigger,
        once_only: true,
    }
}

/// Complete sanitized dialogue script for Phase 6 (`M21`–`M24`, `R06`, `B05`).
pub fn dialogue_script() -> Vec<DialogueLine> {
    let mut out = vec![
        line(
            "M21A_TAVI",
            "Tavi",
            "We still send lunch up. Nobody tells the kitchen anything.",
            DialogueTrigger::OnBeatStart("M21A".into()),
            "Ridge shelter",
            None,
        ),
        line(
            "M21B_LEV",
            "Lev",
            "You could see the clinic from her chair.",
            DialogueTrigger::OnBeatStart("M21B".into()),
            "Listening post",
            None,
        ),
        line(
            "M21B_TAVI",
            "Tavi",
            "She could tell when they’d boiled the kettle.",
            DialogueTrigger::OnBeatStart("M21B".into()),
            "Listening post",
            None,
        ),
        line(
            "M21C_SAL",
            "Sal, phone",
            "Put some weight on the seat. Someone recorded every call that came this way.",
            DialogueTrigger::OnBeatStart("M21C".into()),
            "Chair station",
            None,
        ),
        line(
            "M21D_TAPE",
            "Tape, Lev",
            "Can we lose six seconds?",
            DialogueTrigger::OnBeatStart("M21D".into()),
            "Chair station",
            None,
        ),
        line(
            "M21D_LEV",
            "Lev",
            "Stop it there.",
            DialogueTrigger::OnBeatStart("M21D".into()),
            "Chair station",
            None,
        ),
        line(
            "M21D_SAL",
            "Sal",
            "I’ve been stopping it there for four days.",
            DialogueTrigger::OnBeatStart("M21D".into()),
            "Chair station",
            None,
        ),
        line(
            "M22A_SAL",
            "Sal",
            "Shut both doors. You’ll hear what the room sounded like before us.",
            DialogueTrigger::OnBeatStart("M22A".into()),
            "Radio studio",
            None,
        ),
        line(
            "M22B_LEV",
            "Lev",
            "Blue grease is mine.",
            DialogueTrigger::OnBeatStart("M22B".into()),
            "Radio studio",
            None,
        ),
        line(
            "M22B_SAL",
            "Sal",
            "Put the dates face up. Even the little one.",
            DialogueTrigger::OnBeatStart("M22B".into()),
            "Radio studio",
            None,
        ),
        line(
            "M22C_SUPERVISOR",
            "Tape, supervisor",
            PRE_CUT_DIRECTIVE,
            DialogueTrigger::OnBeatStart("M22C".into()),
            "Radio studio",
            None,
        ),
        line(
            "M22C_CUT",
            "Tape, Lev",
            EDITED_PA_PHRASE,
            DialogueTrigger::OnBeatStart("M22C".into()),
            "Radio studio",
            None,
        ),
        line(
            "M22C_LEV",
            "Lev",
            "Six seconds. I thought the line would hold for the rest.",
            DialogueTrigger::OnBeatStart("M22C".into()),
            "Radio studio",
            None,
        ),
        line(
            "M22D_ANA",
            "Ana",
            "I know what they told you to say. I want to hear what you took out.",
            DialogueTrigger::OnBeatStart("M22D".into()),
            "Radio studio",
            None,
        ),
        line(
            "M22D_VOICE_A",
            "Lev",
            "Leave that red light on, Sal. I cut ‘after a second bell from the far end.’ I sent you into the square before anyone answered.",
            DialogueTrigger::OnChoice("A".into()),
            "Radio studio",
            Some("Lev opens scarred hand over silent spool"),
        ),
        line(
            "M22D_VOICE_B",
            "Lev",
            "Give me the line to the ridge. I took out the second bell. I was afraid the line would go.",
            DialogueTrigger::OnChoice("B".into()),
            "Radio studio",
            Some("Ana rests palm on glass"),
        ),
        line(
            "M23A_RAFI",
            "Rafi, radio",
            "Stay in the shadow of the car. Wind’s thrown two trees across the fire road.",
            DialogueTrigger::OnBeatStart("M23A".into()),
            "Firebreak",
            None,
        ),
        line(
            "M23B_LEV",
            "Lev",
            "That mark’s above the beds.",
            DialogueTrigger::OnBeatStart("M23B".into()),
            "Resort gate",
            None,
        ),
        line(
            "M23B_RAFI",
            "Rafi",
            "Check the one behind the awning.",
            DialogueTrigger::OnBeatStart("M23B".into()),
            "Resort gate",
            None,
        ),
        line(
            "M23C_INEZ",
            "Inez",
            "Leave the metal stands. Two people to a cold box, please.",
            DialogueTrigger::OnBeatStart("M23C".into()),
            "Lake infirmary",
            None,
        ),
        line(
            "M23D_RAFI",
            "Rafi",
            "Put your thumb on that blue line.",
            DialogueTrigger::OnBeatStart("M23D".into()),
            "Lake infirmary",
            None,
        ),
        line(
            "M23D_LEV",
            "Lev",
            "It covers the road.",
            DialogueTrigger::OnBeatStart("M23D".into()),
            "Lake infirmary",
            None,
        ),
        line(
            "M24A_EDA",
            "Eda",
            "Reception is on the third floor now. Mind the chandelier.",
            DialogueTrigger::OnBeatStart("M24A".into()),
            "Drowned hotel",
            None,
        ),
        line(
            "M24B_LEV",
            "Lev",
            "Plan says there’s a town in the pool.",
            DialogueTrigger::OnBeatStart("M24B".into()),
            "Drowned hotel",
            None,
        ),
        line(
            "M24B_EDA",
            "Eda",
            "Used to cost a coin to make it rain.",
            DialogueTrigger::OnBeatStart("M24B".into()),
            "Drowned hotel",
            None,
        ),
        line(
            "M24C_EDA",
            "Eda",
            "Whistle, number, then move. They’re still swimming their lengths.",
            DialogueTrigger::OnBeatStart("M24C".into()),
            "Drowned hotel",
            None,
        ),
        line(
            "M24D_LEV",
            "Lev",
            "The model lights up with the hotel disconnected.",
            DialogueTrigger::OnBeatStart("M24D".into()),
            "Cable landing",
            None,
        ),
        line(
            "M24D_RAFI",
            "Rafi",
            "Follow that wire. I’ll meet you above the dam.",
            DialogueTrigger::OnBeatStart("M24D".into()),
            "Cable landing",
            None,
        ),
        line(
            "M24D_ANA",
            "Ana",
            "If you find a way out, find one for everybody.",
            DialogueTrigger::OnBeatStart("M24D".into()),
            "Cable landing",
            Some("board advances to SPILL WARNING"),
        ),
    ];
    if let Some(r06) = FragmentId::new(6) {
        out.insert(
            1,
            line(
                "R06_LEV",
                "Lev",
                "Three good wheels. The fourth’s been grinding a little piece of sky.",
                DialogueTrigger::OnFragment(r06),
                "Listening post",
                None,
            ),
        );
    }
    if let Some(b05) = BossId::new(5) {
        out.insert(
            26,
            line(
                "B05_P1_EDA",
                "Eda",
                "Whistle, number, then move. Watch the red tile!",
                DialogueTrigger::OnBossPhase {
                    boss: b05,
                    phase: 1,
                },
                "Drowned hotel",
                None,
            ),
        );
    }
    out
}

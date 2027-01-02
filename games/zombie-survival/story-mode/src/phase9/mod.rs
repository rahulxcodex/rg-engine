//! Phase 9 — Three groups of eight (M33–M36, R09, STEWARD, SCOUT).
//!
//! Covers the dark rehearsal & hooded lamp (K4–J2–I2), winter ridge shelter &
//! STEWARD decision (I2–E1–A3), sound check + R09 final meteorite fragment +
//! master switch override discovery (A4–B2–B4), and moving 24 residents in
//! three saved groups of eight + Ana's punched shift token (B4–C1–C3).

use crate::dialogue::{DeliveryChannel, DialogueLine, DialogueTrigger};
use crate::mission::{
    BeatDef, CheckpointDef, ChoiceDef, ChoiceOptionDef, FailureRecoveryDef, JoinPolicy, MissionDef,
    ObjectiveDef,
};
use crate::registry::{
    CampaignFlags, DecisionBranch, DecisionFlag, FragmentId, MissionId, SideOutcome, SideStoryId,
};
use crate::systems::travel::Pose;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::sync::OnceLock;

/// Reach distance (metres) for field interactions, matching Phases 1–8.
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

/// One authored field stop inside `phase9-stops.json`.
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
    /// Beat ID (`M33A`..`M36D`).
    pub beat: String,
    /// Owning mission number (`33`..`36`).
    pub mission: u8,
    /// Anchor landmark label (`K4`..`C3`).
    pub anchor: String,
    /// Optional fragment collected at this stop (`"R09"`).
    pub fragment: Option<String>,
    /// Optional decision flag committed at this stop (`"STEWARD"`, `"SCOUT"`).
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

/// Saved route metadata for one of the three groups of eight in M36.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedGroupRoute {
    /// Group number (`1`, `2`, or `3`).
    pub group_number: u8,
    /// Number of residents in this group (always `8`).
    pub count: u8,
    /// Route taken (`"bed_sheets"`, `"balcony"`, `"sinks"`, or `"service_landing"`).
    pub route: String,
    /// Whether this group arrived safely at C3 cable staging.
    pub arrived: bool,
}

/// Loads all Phase 9 route stops from `phase9-stops.json`.
pub fn stops() -> &'static [RouteStop] {
    static STOPS: OnceLock<Vec<RouteStop>> = OnceLock::new();
    STOPS.get_or_init(|| {
        serde_json::from_str(include_str!("../../phase9-stops.json")).unwrap_or_default()
    })
}

/// Persisted Phase 9 field progression state stored inside `CampaignSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Phase9State {
    /// Index of the next stop in [`stops`].
    pub step: usize,
    /// Completed stop IDs.
    pub completed_stops: BTreeSet<String>,
    /// Stop IDs resolved via their alternate option (`Q`).
    pub choices: Vec<String>,
    /// Evidence, tools, and overlays earned during Phase 9.
    pub inventory: Vec<String>,
    /// Prior POWER/S01/S02 reactions checked in M33.
    pub m33_power_path: Option<String>,
    pub s01_check: Option<String>,
    pub s02_check: Option<String>,
    /// True if only the failed crossing was replayed during M33B.
    pub crossing_replayed: bool,
    /// True once the hooded lamp (`IC33`) and volunteer map overlay are granted (`M33D`).
    pub hooded_lamp_granted: bool,
    pub volunteer_overlay_unlocked: bool,
    /// Number of bypass snags cut during M34A (`3` when complete).
    pub snags_cut: u8,
    /// Prior S16/S18 reactions checked in M34.
    pub s16_check: Option<String>,
    pub s18_check: Option<String>,
    /// True if a second perimeter of noise traps was placed around the exposed shelter (`M34C`).
    pub noise_trap_perimeter: bool,
    /// True once the ridge store is granted (`M34D`).
    pub ridge_store_granted: bool,
    /// Prior S19/S20 reactions checked in M35.
    pub s19_check: Option<String>,
    pub s20_check: Option<String>,
    /// Number of horns aimed at the limestone bowl (`3` when complete).
    pub horns_aimed: u8,
    /// True if a misplaced horn had to be turned from below (`M35C`).
    pub horn_realigned_below: bool,
    /// True once R09 return path via shed ramp is verified intact (`M35C`).
    pub r09_return_path_intact: bool,
    /// True once the coordinated district diversion for M39 is earned (`M35D`).
    pub m39_diversion_earned: bool,
    /// True once the player discovers the master all-clear override (`M35D`).
    pub master_override_discovered: bool,
    /// Prior NAMES/S08/S17/S21 reactions checked in M36.
    pub m36_names_mode: Option<String>,
    pub s08_check: Option<String>,
    pub s17_check: Option<String>,
    pub s21_check: Option<String>,
    /// Saved routes for all three groups of eight (`total = 24`).
    pub group_routes: Vec<SavedGroupRoute>,
    /// True if a cut-off team waited at the service landing for all-clear (`M36C`).
    pub service_landing_fallback: bool,
    /// True once Ana returns her punched mating half of the shift token (`M36D`).
    pub token_punched: bool,
    /// Total residents counted into C3 cable staging (`24` when complete).
    pub residents_counted: u8,
    /// M34: Rear-guard supervisor (`"Ana"` if workers remain, else `"Nara"` or `"Inez"`).
    #[serde(default)]
    pub rear_guard_supervisor: Option<String>,
    /// M35: Safe edge of the limestone bowl marked for the next group.
    #[serde(default)]
    pub bowl_safe_edge_marked: bool,
}

fn check_side(flags: &CampaignFlags, id: u8, a: &str, b: &str, fallback: &str) -> String {
    let Some(side) = SideStoryId::new(id) else {
        return fallback.into();
    };
    match flags.side_outcome(side) {
        SideOutcome::ChoiceA | SideOutcome::LateTurnIn(DecisionBranch::A) => a.into(),
        SideOutcome::ChoiceB | SideOutcome::LateTurnIn(DecisionBranch::B) => b.into(),
        _ => fallback.into(),
    }
}

impl Phase9State {
    /// Returns true if `stop_id` should use its alternate coordinate.
    pub fn uses_alternate(&self, stop_id: &str) -> bool {
        self.choices.iter().any(|c| c == stop_id)
    }

    /// M34: Ana leads the rear guard if workers remain; otherwise Nara (`A`) or Inez (`B`).
    pub fn assign_rear_guard(&mut self, workers_remain: bool, flags: &CampaignFlags) {
        self.rear_guard_supervisor = Some(
            if workers_remain {
                "Ana"
            } else if flags.decision(DecisionFlag::Steward) == Some(DecisionBranch::B) {
                "Inez"
            } else {
                "Nara"
            }
            .into(),
        );
    }

    /// Advances the active Phase 9 field stop after checking position and prerequisites.
    ///
    /// Returns `Some(beat_ended)` on success.
    pub fn interact(
        &mut self,
        player: Pose,
        id: &str,
        alt: bool,
        flags: &mut CampaignFlags,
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
            "return_empty_stretcher" => {
                self.s01_check = Some(check_side(
                    flags,
                    1,
                    "patient_walks_drill_route",
                    "volunteer_pulls_stretcher",
                    "carry_long_way",
                ));
                self.s02_check = Some(check_side(
                    flags,
                    2,
                    "roof_crossing_open",
                    "tenants_clear_garden",
                    "exposed_road",
                ));
                self.inventory.push("Empty stretcher".into());
            }
            "pa_off_lanterns" => {
                self.crossing_replayed = alt;
                self.inventory.push("Lantern mark notes".into());
            }
            "carry_volunteer" => {
                self.inventory.push("Volunteer drill notes".into());
            }
            "spoil_bandages_lamp" => {
                self.m33_power_path = Some(
                    match flags.decision(DecisionFlag::Power) {
                        Some(DecisionBranch::A) => "clinic_lit_shutter_strip",
                        Some(DecisionBranch::B) => "market_cold_door_packet",
                        None => "unpowered_cold_cabinet",
                    }
                    .into(),
                );
                self.hooded_lamp_granted = true;
                self.volunteer_overlay_unlocked = true;
                self.inventory.push("Hooded lamp (IC33)".into());
            }
            "cut_three_snags" => {
                self.snags_cut = 3;
                self.inventory.push("Bypass clearance".into());
            }
            "fill_bed_alcoves" => {
                self.s16_check = Some(check_side(
                    flags,
                    16,
                    "brake_certificate_governor",
                    "all_crates_one_ride",
                    "carry_last_crates_switchback",
                ));
                self.s18_check = Some(check_side(
                    flags,
                    18,
                    "winter_infirmary_ready",
                    "volunteers_tend_flaps",
                    "do_both_repairs",
                ));
                self.inventory.push("Quarry-lift winter crates".into());
            }
            "divert_heat_outlet" => {
                self.noise_trap_perimeter = alt;
                self.inventory.push("Fresh-air flap check".into());
            }
            "steward_choice" => {
                flags.set_decision(
                    DecisionFlag::Steward,
                    if alt {
                        DecisionBranch::B
                    } else {
                        DecisionBranch::A
                    },
                );
                self.ridge_store_granted = true;
                self.assign_rear_guard(false, flags);
                self.inventory.push("Ridge store keys".into());
            }
            "lookout_echo_test" => {
                self.s19_check = Some(check_side(
                    flags,
                    19,
                    "line_certificate_circuit",
                    "lookout_visible_through_fog",
                    "follow_gap_indicators",
                ));
                self.s20_check = Some(check_side(
                    flags,
                    20,
                    "false_horn_marked",
                    "hunters_skip_false_fork",
                    "test_both_sources",
                ));
                self.inventory.push("Lookout echo mark".into());
            }
            "telephone_forest_gap" => {
                self.inventory.push("Quiet wood gap note".into());
            }
            "three_horns_r09" => {
                self.horns_aimed = 3;
                self.horn_realigned_below = alt;
                self.r09_return_path_intact = true;
                self.bowl_safe_edge_marked = true;
                self.inventory.push("R09".into());
                self.inventory.push("Bowl safe edge marked".into());
            }
            "master_switch_override" => {
                self.master_override_discovered = true;
                self.m39_diversion_earned = true;
                self.inventory.push("Bowl diversion plan (M39)".into());
            }
            "scout_choice" => {
                self.m36_names_mode = Some(
                    match flags.decision(DecisionFlag::Names) {
                        Some(DecisionBranch::A) => "public_memorial_escort_crowd",
                        Some(DecisionBranch::B) => "quiet_staging_room",
                        None => "standard_staging_room",
                    }
                    .into(),
                );
                self.s08_check = Some(check_side(
                    flags,
                    8,
                    "witness_certificate_yara",
                    "ferry_workers_guide_one_group",
                    "guide_all_three_groups",
                ));
                self.s17_check = Some(check_side(
                    flags,
                    17,
                    "scouts_shorter_high_route",
                    "injured_walk_no_stretcher",
                    "ordinary_formation",
                ));
                self.s21_check = Some(check_side(
                    flags,
                    21,
                    "dry_staff_passage",
                    "luminous_sheets_marked",
                    "winding_kitchen_route",
                ));
                flags.set_decision(
                    DecisionFlag::Scout,
                    if alt {
                        DecisionBranch::B
                    } else {
                        DecisionBranch::A
                    },
                );
            }
            "bedsheet_line" => {
                self.group_routes.push(SavedGroupRoute {
                    group_number: 1,
                    count: 8,
                    route: "bed_sheets".into(),
                    arrived: true,
                });
            }
            "parallel_walkways" => {
                self.service_landing_fallback = alt;
                self.group_routes.push(SavedGroupRoute {
                    group_number: 2,
                    count: 8,
                    route: if alt { "service_landing" } else { "balcony" }.into(),
                    arrived: true,
                });
                self.group_routes.push(SavedGroupRoute {
                    group_number: 3,
                    count: 8,
                    route: "sinks".into(),
                    arrived: true,
                });
            }
            "count_twenty_four" => {
                self.residents_counted = 24;
                self.token_punched = true;
                self.inventory.push("Ana’s punched shift token".into());
            }
            _ => {}
        }
        self.step += 1;
        Some(stop.end)
    }
}

/// Returns all Phase 9 mission definitions (`M33`–`M36`).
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
            33,
            "The dark rehearsal",
            &["K4", "J2", "I2"],
            [10, 15, 20, 10],
            "hooded_lamp",
        ),
        (
            34,
            "A place for winter",
            &["I2", "E1", "A3"],
            [15, 15, 20, 15],
            "ridge_store",
        ),
        (
            35,
            "A sound check",
            &["A4", "B2", "B4"],
            [10, 20, 20, 10],
            "m39_diversion",
        ),
        (
            36,
            "In single file",
            &["B4", "C1", "C3"],
            [15, 15, 20, 10],
            "punched_shift_token",
        ),
    ];
    let recoveries: [(u8, &str, &str, &str); 4] = [
        (
            33,
            "drill_failed",
            "M33B_entry",
            "If the drill fails, replay only the failed crossing.",
        ),
        (
            34,
            "exposed_shelter",
            "M34C_entry",
            "An exposed shelter gets a second perimeter of noise traps.",
        ),
        (
            35,
            "misplaced_horn",
            "M35C_entry",
            "A misplaced horn can be turned from below; shed ramp keeps R09 return intact.",
        ),
        (
            36,
            "cutoff_team",
            "M36C_entry",
            "A cut-off team uses a service landing and waits for an all-clear.",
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
            let choices = match num {
                34 => vec![ChoiceDef {
                    id: "STEWARD".into(),
                    beat_id: "M34D".into(),
                    flag: Some(DecisionFlag::Steward),
                    prompt: "Who keeps the winter shelter keys if people stay?".into(),
                    options: vec![
                        ChoiceOptionDef {
                            id: "A".into(),
                            label: "Nara".into(),
                            branch: Some(DecisionBranch::A),
                            consequence_preview:
                                "Food line inside winter hall, clinic staff windbreak.".into(),
                        },
                        ChoiceOptionDef {
                            id: "B".into(),
                            label: "Inez".into(),
                            branch: Some(DecisionBranch::B),
                            consequence_preview: "Infirmary by the stove, dinner on the steps."
                                .into(),
                        },
                    ],
                }],
                36 => vec![ChoiceDef {
                    id: "SCOUT".into(),
                    beat_id: "M36A".into(),
                    flag: Some(DecisionFlag::Scout),
                    prompt: "Which worker team scouts and which stays with the injured?".into(),
                    options: vec![
                        ChoiceOptionDef {
                            id: "A".into(),
                            label: "Experienced leads".into(),
                            branch: Some(DecisionBranch::A),
                            consequence_preview:
                                "Experienced leads travel first and open the kitchen.".into(),
                        },
                        ChoiceOptionDef {
                            id: "B".into(),
                            label: "Healthy volunteers".into(),
                            branch: Some(DecisionBranch::B),
                            consequence_preview:
                                "Healthy volunteers hold the rear and bring extra folding screens."
                                    .into(),
                        },
                    ],
                }],
                _ => vec![],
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
    let channel = if speaker.contains("PA") {
        DeliveryChannel::Pa
    } else if speaker.contains("radio") || speaker.contains("phone") {
        DeliveryChannel::Radio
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

/// Complete sanitized dialogue script for Phase 9 (`M33`–`M36`, `R09`).
pub fn dialogue_script() -> Vec<DialogueLine> {
    let mut out = vec![
        line(
            "M33A_INEZ",
            "Inez",
            "Empty stretcher out. Full stretcher back. Try to look cheerful.",
            DialogueTrigger::OnBeatStart("M33A".into()),
            "Dispatch perch",
            None,
        ),
        line(
            "M33B_LEV",
            "Lev",
            "Speakers off.",
            DialogueTrigger::OnBeatStart("M33B".into()),
            "Tin alley",
            None,
        ),
        line(
            "M33B_VOLUNTEER",
            "Volunteer",
            "I can hear somebody sweeping.",
            DialogueTrigger::OnBeatStart("M33B".into()),
            "Tin alley",
            None,
        ),
        line(
            "M33B_INEZ",
            "Inez",
            "That’s a shoe. Stay with the lamps.",
            DialogueTrigger::OnBeatStart("M33B".into()),
            "Tin alley",
            None,
        ),
        line(
            "M33C_VOLUNTEER",
            "Volunteer",
            "Shall I pretend to be lighter?",
            DialogueTrigger::OnBeatStart("M33C".into()),
            "Sector 07 pad",
            None,
        ),
        line(
            "M33C_LEV",
            "Lev",
            "Give it everything you’ve got.",
            DialogueTrigger::OnBeatStart("M33C".into()),
            "Sector 07 pad",
            None,
        ),
        line(
            "M33D_INEZ",
            "Inez",
            "These dressings need the cold cabinet. By winter we’ll be washing strips of sheet. Remember that at the switch.",
            DialogueTrigger::OnBeatStart("M33D".into()),
            "Sector 07 pad",
            Some("volunteer sits up shaking pins and needles out of feet"),
        ),
        line(
            "M34A_KIM",
            "Kim",
            "Three snags. First one’s got my scarf in it.",
            DialogueTrigger::OnBeatStart("M34A".into()),
            "Spoil camp",
            None,
        ),
        line(
            "M34B_TAVI",
            "Tavi",
            "Heavy crates under the beds. Makes them feel like floors.",
            DialogueTrigger::OnBeatStart("M34B".into()),
            "Ridge shelter",
            None,
        ),
        line(
            "M34C_ANA",
            "Ana",
            "They’ve found the warm air. Lead them wide before you check the flaps.",
            DialogueTrigger::OnBeatStart("M34C".into()),
            "Ridge shelter",
            None,
        ),
        line(
            "M34D_ANA",
            "Ana",
            "Who gets the keys if we have to live here?",
            DialogueTrigger::OnBeatStart("M34D".into()),
            "Ridge shelter",
            None,
        ),
        line(
            "M34D_LEV",
            "Lev",
            "Someone who’ll still open the door in February.",
            DialogueTrigger::OnBeatStart("M34D".into()),
            "Ridge shelter",
            None,
        ),
        line(
            "M34D_STEWARD_A",
            "Nara",
            "Clinic gets the windbreak.",
            DialogueTrigger::OnChoice("A".into()),
            "Ridge shelter",
            None,
        ),
        line(
            "M34D_STEWARD_B",
            "Inez",
            "We’ll serve supper on the steps.",
            DialogueTrigger::OnChoice("B".into()),
            "Ridge shelter",
            None,
        ),
        line(
            "M35A_DENI",
            "Deni",
            "Shout once. The hill gives you one back for free.",
            DialogueTrigger::OnBeatStart("M35A".into()),
            "Listening post",
            None,
        ),
        line(
            "M35B_LEV",
            "Lev",
            "Both those horns are selling me the same echo.",
            DialogueTrigger::OnBeatStart("M35B".into()),
            "Lookout",
            None,
        ),
        line(
            "M35B_DENI",
            "Deni",
            "Follow the bit of wood that’s quiet.",
            DialogueTrigger::OnBeatStart("M35B".into()),
            "Lookout",
            None,
        ),
        line(
            "M35C_MIRA",
            "Mira",
            "Near horn. Middle. Far. Look at the tracks empty out.",
            DialogueTrigger::OnBeatStart("M35C".into()),
            "Firebreak",
            None,
        ),
        line(
            "M35D_PA",
            "PA, Lev",
            "Clear the square.",
            DialogueTrigger::OnBeatStart("M35D".into()),
            "Firebreak",
            None,
        ),
        line(
            "M35D_DENI",
            "Deni",
            "My switch is in my pocket. It’s the master, Lev.",
            DialogueTrigger::OnBeatStart("M35D".into()),
            "Firebreak",
            None,
        ),
        line(
            "M36A_ANA",
            "Ana",
            "Eight up front. Who do you want reading the turns?",
            DialogueTrigger::OnBeatStart("M36A".into()),
            "Firebreak",
            None,
        ),
        line(
            "M36A_SCOUT_A",
            "Ana",
            "Follow the orange defenders.",
            DialogueTrigger::OnChoice("A".into()),
            "Firebreak",
            None,
        ),
        line(
            "M36A_SCOUT_B",
            "Ana",
            "One screen per turn.",
            DialogueTrigger::OnChoice("B".into()),
            "Firebreak",
            None,
        ),
        line(
            "M36B_LEV",
            "Lev",
            "Touch each sheet as you pass. Leave it tied for the next eight.",
            DialogueTrigger::OnBeatStart("M36B".into()),
            "Resort gate",
            None,
        ),
        line(
            "M36C_ANA",
            "Ana",
            "Second group on the balcony. Third at the sinks. Which way are you taking them?",
            DialogueTrigger::OnBeatStart("M36C".into()),
            "Drowned hotel",
            None,
        ),
        line(
            "M36C_LEV",
            "Lev",
            "Keep your eyes on the dry door.",
            DialogueTrigger::OnBeatStart("M36C".into()),
            "Drowned hotel",
            None,
        ),
        line(
            "M36D_ANA",
            "Ana",
            "Twenty-four. Here, take my half.",
            DialogueTrigger::OnBeatStart("M36D".into()),
            "Drowned hotel",
            None,
        ),
        line(
            "M36D_LEV",
            "Lev",
            "Both halves?",
            DialogueTrigger::OnBeatStart("M36D".into()),
            "Drowned hotel",
            None,
        ),
        line(
            "M36D_ANA_2",
            "Ana",
            "You’ll need something to do with your hands.",
            DialogueTrigger::OnBeatStart("M36D".into()),
            "Drowned hotel",
            Some("Ana punches the mating half before passing it through Lev's open hand"),
        ),
    ];
    if let Some(r09) = FragmentId::new(9) {
        out.insert(
            18,
            line(
                "R09_LEV",
                "Lev",
                "Cold under all that charcoal. I thought the last one would be warm.",
                DialogueTrigger::OnFragment(r09),
                "Firebreak",
                None,
            ),
        );
    }
    out
}

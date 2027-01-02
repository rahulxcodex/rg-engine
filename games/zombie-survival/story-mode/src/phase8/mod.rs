//! Phase 8 — Two claims on one seat (M29–M32, R08, B07, TAG, CHAIR).
//!
//! Covers Min's supervised call & R08 relay tenement (H1–G4–G3), the municipal
//! baths council hearing & seat-17 resolution (G3–G1–F3), bedding cart evacuation
//! to the 48-bed rail shelter (F3–J4–K3), and Bo's trial run + B07 The Coupled +
//! washed-out second coach reveal (K3–K1–K4).

use crate::contracts::{BossContractState, BossPhaseCheckpoint, BossResolution};
use crate::dialogue::{DeliveryChannel, DialogueLine, DialogueTrigger};
use crate::mission::{
    BeatDef, CheckpointDef, ChoiceDef, ChoiceOptionDef, FailureRecoveryDef, JoinPolicy, MissionDef,
    ObjectiveDef,
};
use crate::registry::{
    BossId, CampaignFlags, DecisionBranch, DecisionFlag, FragmentId, MissionId, SideOutcome,
    SideStoryId,
};
use crate::systems::travel::Pose;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::sync::OnceLock;

/// Reach distance (metres) for field interactions, matching Phases 1–7.
pub const INTERACT_REACH_M: f64 = 1.85;

/// Canonical diagram shown on the second failed attempt of B07 (common boss contract).
pub const B07_TELL_DIAGRAM: &str = "Cable tightening (1.2 s) -> stay on one side of painted centerline -> cross mail car while slack -> work M27 brake (hand: 2 locks / powered: 1 lever) -> hook cable at midpoint or deal 140 dmg per shackle.";

/// Seat resolution produced in M30C regardless of TAG/VOICE branch.
pub const SEAT_RESOLUTION_SUMMARY: &str = "Seat 17 -> Vera; row 25 -> Lena (both within 48 seats).";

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

/// One authored field stop inside `phase8-stops.json`.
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
    /// Beat ID (`M29A`..`M32D`).
    pub beat: String,
    /// Owning mission number (`29`..`32`).
    pub mission: u8,
    /// Anchor landmark label (`H1`..`K4`).
    pub anchor: String,
    /// Optional fragment collected at this stop (`"R08"`).
    pub fragment: Option<String>,
    /// Optional boss encountered at this stop (`"B07"`).
    pub boss: Option<String>,
    /// Optional decision flag committed at this stop (`"TAG"`, `"CHAIR"`).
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

/// Loads all Phase 8 route stops from `phase8-stops.json`.
pub fn stops() -> &'static [RouteStop] {
    static STOPS: OnceLock<Vec<RouteStop>> = OnceLock::new();
    STOPS.get_or_init(|| {
        serde_json::from_str(include_str!("../../phase8-stops.json")).unwrap_or_default()
    })
}

/// Persisted Phase 8 field progression state stored inside `CampaignSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Phase8State {
    /// Index of the next stop in [`stops`].
    pub step: usize,
    /// Completed stop IDs.
    pub completed_stops: BTreeSet<String>,
    /// Stop IDs resolved via their alternate option (`Q`).
    pub choices: Vec<String>,
    /// Evidence, permits, and items collected during Phase 8.
    pub inventory: Vec<String>,
    /// Prior side-story check observed before M29 (`S11`).
    pub s11_check: Option<String>,
    /// True if the cut line left a carbon order in the receiver (`M29C`).
    pub cut_line_carbon_order: bool,
    /// True if TAG was given to Vera (`A`) earning a guide into M30.
    pub tag_guide_earned: bool,
    /// True if TAG was retained as an exhibit (`B`) for Pavel's hearing table.
    pub tag_exhibit_retained: bool,
    /// Prior VOICE branch reaction observed on entering M30.
    pub m30_voice_entry: Option<String>,
    /// Prior side-story checks observed before M30 (`S12`, `S14`).
    pub s12_check: Option<String>,
    pub s14_check: Option<String>,
    /// Seat conflict resolution recorded in M30C.
    pub seat_resolution: Option<String>,
    /// True if silent alarm lamp forced exit through the bath's old delivery hatch (`M30C`).
    pub alarm_hatch_used: bool,
    /// True once both authorities release the coupling permit (`M30D`).
    pub coupling_permit_released: bool,
    /// Prior POWER/S03 reactions checked in M31.
    pub m31_power_bonus: Option<String>,
    pub s03_check: Option<String>,
    /// Chosen bedding-cart route (`"shops"` or `"buses"`).
    pub cart_route: Option<String>,
    /// True if a volunteer turned back and Lev kept the cart moving (`M31C`).
    pub volunteer_turned_back: bool,
    /// Numbered beds prepared at rail shelter (`48` + room for `24` more).
    pub shelter_beds_numbered: u8,
    pub overflow_name_slots: u8,
    /// Prior CREW/S05/S06 reactions checked in M32.
    pub m32_brake_mode: Option<String>,
    pub s05_check: Option<String>,
    pub s06_check: Option<String>,
    /// True if the test wagon was uncoupled to protect the passenger coach (`M32C`).
    pub test_wagon_uncoupled: bool,
    /// True once the final transfer timetable and unrestricted safe-stop travel unlock (`M32D`).
    pub final_timetable_unlocked: bool,
    /// True once the player sights the stranded second coach beyond the washout (`M32D`).
    pub washout_coach_seen: bool,
    /// Active/resolved common boss contract state for `B07` (The Coupled).
    pub coupled: Option<BossContractState>,
    /// M29: Family sends a delegate regardless of TAG branch.
    #[serde(default)]
    pub family_delegate_sent: bool,
    /// M29->M30: Downstream effect of TAG choice recorded upon entering M30.
    #[serde(default)]
    pub m30_tag_effect: Option<String>,
    /// M30: Bath's old delivery hatch stays open to the street.
    #[serde(default)]
    pub delivery_hatch_open: bool,
    /// M31: Residents' muster point established.
    #[serde(default)]
    pub muster_point_set: bool,
    /// M31: Separated groups fall back to the last green flag.
    #[serde(default)]
    pub green_flag_fallback: bool,
    /// M32: Passenger coach remained intact after B07.
    #[serde(default)]
    pub passenger_coach_intact: bool,
    /// M32: Two winter plans and the cable alternative displayed.
    #[serde(default)]
    pub winter_plans_shown: bool,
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

impl Phase8State {
    /// Returns true if `stop_id` should use its alternate coordinate.
    pub fn uses_alternate(&self, stop_id: &str) -> bool {
        self.choices.iter().any(|c| c == stop_id)
    }

    /// Creates a practice copy of B07 that yields zero campaign supplies.
    pub fn new_b07_practice() -> Option<BossContractState> {
        let b07 = BossId::new(7)?;
        let mut contract = BossContractState::new(b07, true);
        contract.checkpoint_phase(BossPhaseCheckpoint {
            boss: b07,
            phase: 1,
            objective_state: "cable_tightening".into(),
            kit_stock: 2,
            remaining_cache: 0,
            tick: 0,
        });
        Some(contract)
    }

    /// Advances the active Phase 8 field stop after checking position and prerequisites.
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
            "supervised_call" => {
                self.s11_check = Some(check_side(
                    flags,
                    11,
                    "party_line_invited_in",
                    "balcony_latch_open",
                    "two_occupied_landings",
                ));
                self.inventory.push("Second-kettle call note".into());
            }
            "r08_balconies" => {
                self.inventory.push("R08".into());
            }
            "play_intercepted_order" => {
                self.cut_line_carbon_order = alt;
                self.inventory.push(
                    if alt {
                        "Carbon seat-17 order"
                    } else {
                        "Intercepted seat-17 recording"
                    }
                    .into(),
                );
            }
            "tag_choice" => {
                self.family_delegate_sent = true;
                if alt {
                    self.tag_exhibit_retained = true;
                    flags.set_decision(DecisionFlag::Tag, DecisionBranch::B);
                    self.inventory.push("Seat-17 original tag exhibit".into());
                } else {
                    self.tag_guide_earned = true;
                    flags.set_decision(DecisionFlag::Tag, DecisionBranch::A);
                    self.inventory.push("Vera family guide token".into());
                }
            }
            "convene_baths" => {
                self.m30_tag_effect = Some(
                    if self.tag_guide_earned {
                        "vera_guide_through_m30"
                    } else if self.tag_exhibit_retained {
                        "original_tag_on_hearing_table"
                    } else {
                        "delegate_present"
                    }
                    .into(),
                );
                self.m30_voice_entry = Some(
                    match flags.decision(DecisionFlag::Voice) {
                        Some(DecisionBranch::A) => "public_confession_ana_witness",
                        Some(DecisionBranch::B) => "private_copy_saye_gate",
                        None => "unrecorded_voice_entry",
                    }
                    .into(),
                );
                self.s12_check = Some(check_side(
                    flags,
                    12,
                    "witness_reads_duplicate_tag",
                    "written_statements_short",
                    "lev_demonstrates_mismatch",
                ));
                self.s14_check = Some(check_side(
                    flags,
                    14,
                    "witness_certificate_declaration",
                    "families_challenge_saye",
                    "clerk_accepts_lev_only",
                ));
            }
            "clear_steam_walls" => {
                self.inventory.push("Dry baths meeting table".into());
            }
            "hearing_testimony" => {
                self.seat_resolution = Some(SEAT_RESOLUTION_SUMMARY.into());
                self.alarm_hatch_used = alt;
            }
            "chair_choice" => {
                flags.set_decision(
                    DecisionFlag::Chair,
                    if alt {
                        DecisionBranch::B
                    } else {
                        DecisionBranch::A
                    },
                );
                self.coupling_permit_released = true;
                self.delivery_hatch_open = true;
                self.inventory.push("Coupling permit".into());
                self.inventory.push("Delivery hatch open to street".into());
            }
            "pair_guides" => {
                self.m31_power_bonus = Some(
                    match flags.decision(DecisionFlag::Power) {
                        Some(DecisionBranch::B) => "market_ration_cache",
                        Some(DecisionBranch::A) => "clinic_feed_active",
                        None => "standard_supplies",
                    }
                    .into(),
                );
                self.s03_check = Some(check_side(
                    flags,
                    3,
                    "residents_clear_arcade",
                    "porters_move_cart",
                    "lev_moves_cart_solo",
                ));
            }
            "cart_route" => {
                self.cart_route = Some(if alt { "buses" } else { "shops" }.into());
            }
            "decoy_crossing" => {
                self.volunteer_turned_back = alt;
                self.green_flag_fallback = true;
                self.inventory.push("Decoy cart clearance".into());
            }
            "number_48_beds" => {
                self.muster_point_set = true;
                self.shelter_beds_numbered = 48;
                self.overflow_name_slots = 24;
            }
            "inspect_coupling" => {
                self.m32_brake_mode = Some(
                    match flags.decision(DecisionFlag::Crew) {
                        Some(DecisionBranch::B) => "powered_switch_runners",
                        Some(DecisionBranch::A) => "hand_brake_silent",
                        None => "manual_unassigned",
                    }
                    .into(),
                );
                self.s05_check = Some(check_side(
                    flags,
                    5,
                    "brake_certificate_cradle",
                    "one_car_sealed",
                    "close_both_manually",
                ));
                self.s06_check = Some(check_side(
                    flags,
                    6,
                    "high_flags_steam_visible",
                    "low_flags_ambush_early",
                    "bo_audible_warning",
                ));
                self.inventory.push("Coupling inspection mark".into());
            }
            "trial_run_sound" => {
                self.inventory.push("Wheel-scrape trial note".into());
            }
            "coupled_boss" => {
                let res = boss_resolution.unwrap_or(if alt {
                    BossResolution::Defeated
                } else {
                    BossResolution::Contained
                });
                let b07 = BossId::new(7)?;
                let boss = self
                    .coupled
                    .get_or_insert_with(|| BossContractState::new(b07, false));
                boss.checkpoint_phase(BossPhaseCheckpoint {
                    boss: b07,
                    phase: 2,
                    objective_state: if self.m32_brake_mode.as_deref()
                        == Some("powered_switch_runners")
                    {
                        "powered_lever_set".into()
                    } else {
                        "hand_locks_set".into()
                    },
                    kit_stock: self.inventory.len() as u16,
                    remaining_cache: 1,
                    tick: 0,
                });
                if alt {
                    self.test_wagon_uncoupled = true;
                }
                self.passenger_coach_intact = true;
                if boss.resolve(res) {
                    self.inventory.push("Test wagon clearance".into());
                }
            }
            "washout_clock" => {
                self.final_timetable_unlocked = true;
                self.washout_coach_seen = true;
                self.winter_plans_shown = true;
                self.inventory.push("Final transfer timetable".into());
                self.inventory
                    .push("Two winter plans & cable alternative".into());
            }
            _ => {}
        }
        self.step += 1;
        Some(stop.end)
    }
}

/// Returns all Phase 8 mission definitions (`M29`–`M32`).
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
            29,
            "Party line",
            &["H1", "G4", "G3"],
            [10, 20, 15, 10],
            "seat_17_tag",
        ),
        (
            30,
            "The long table",
            &["G3", "G1", "F3"],
            [15, 15, 20, 15],
            "coupling_permit",
        ),
        (
            31,
            "What we can carry",
            &["F3", "J4", "K3"],
            [10, 15, 20, 10],
            "rail_shelter_muster",
        ),
        (
            32,
            "Do not lean out",
            &["K3", "K1", "K4"],
            [10, 15, 25, 15],
            "final_timetable",
        ),
    ];
    let recoveries: [(u8, &str, &str, &str); 4] = [
        (
            29,
            "cut_line",
            "M29C_entry",
            "A cut line leaves a carbon order in the receiver.",
        ),
        (
            30,
            "ignored_alarm",
            "M30C_entry",
            "An ignored silent alarm costs the easiest exit; the bath’s old delivery hatch stays open.",
        ),
        (
            31,
            "volunteer_turned_back",
            "M31C_entry",
            "Separated groups fall back to the last green flag; Lev keeps the cart moving.",
        ),
        (
            32,
            "railcar_overrun",
            "M32C_entry",
            "If overrun, uncouple the test wagon leaving the passenger coach intact. Handrail catch allows single-input climb back.",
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
                29 => vec![ChoiceDef {
                    id: "TAG".into(),
                    beat_id: "M29D".into(),
                    flag: Some(DecisionFlag::Tag),
                    prompt: "Give Vera the original tag or retain it as hearing evidence?".into(),
                    options: vec![
                        ChoiceOptionDef {
                            id: "A".into(),
                            label: "Give the tag".into(),
                            branch: Some(DecisionBranch::A),
                            consequence_preview: "Family guide opens the gate through M30.".into(),
                        },
                        ChoiceOptionDef {
                            id: "B".into(),
                            label: "Keep as evidence".into(),
                            branch: Some(DecisionBranch::B),
                            consequence_preview: "Pavel aligns both impressions on the hearing table."
                                .into(),
                        },
                    ],
                }],
                30 => vec![ChoiceDef {
                    id: "CHAIR".into(),
                    beat_id: "M30D".into(),
                    flag: Some(DecisionFlag::Chair),
                    prompt: "Who carries the council seal outside the baths?".into(),
                    options: vec![
                        ChoiceOptionDef {
                            id: "A".into(),
                            label: "Keep Saye under observation".into(),
                            branch: Some(DecisionBranch::A),
                            consequence_preview:
                                "Faster platform check; personal order intrudes in M39 unless S24."
                                    .into(),
                        },
                        ChoiceOptionDef {
                            id: "B".into(),
                            label: "Hand seal to council".into(),
                            branch: Some(DecisionBranch::B),
                            consequence_preview:
                                "Three initials before departure; recorded objection interrupts once."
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
    let channel = if speaker.contains("recording") || speaker.contains("phone") {
        DeliveryChannel::Radio
    } else if speaker.contains("PA") {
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

/// Complete sanitized dialogue script for Phase 8 (`M29`–`M32`, `R08`, `B07`).
pub fn dialogue_script() -> Vec<DialogueLine> {
    let mut out = vec![
        line(
            "M29A_MIN",
            "Min",
            "Stay on my side of the call. Tell me when you hear a second kettle.",
            DialogueTrigger::OnBeatStart("M29A".into()),
            "Convoy gate",
            None,
        ),
        line(
            "M29B_LEV",
            "Lev",
            "Wire’s singing through my wrist. Can’t make out a word.",
            DialogueTrigger::OnBeatStart("M29B".into()),
            "Relay tenement",
            None,
        ),
        line(
            "M29B_MIN",
            "Min",
            "They haven’t invited you in yet.",
            DialogueTrigger::OnBeatStart("M29B".into()),
            "Relay tenement",
            None,
        ),
        line(
            "M29C_FAMILY",
            "Family member",
            "Play the part where he says the seat.",
            DialogueTrigger::OnBeatStart("M29C".into()),
            "Balcony flats",
            None,
        ),
        line(
            "M29C_SAYE",
            "Saye, recording",
            "Seventeen. You have my word.",
            DialogueTrigger::OnBeatStart("M29C".into()),
            "Balcony flats",
            None,
        ),
        line(
            "M29C_NEIGHBOR",
            "Neighbor",
            "I have that in writing.",
            DialogueTrigger::OnBeatStart("M29C".into()),
            "Balcony flats",
            None,
        ),
        line(
            "M29D_FAMILY",
            "Family member",
            "We’ve had a call and a promise. I’d like one thing I can hold.",
            DialogueTrigger::OnBeatStart("M29D".into()),
            "Balcony flats",
            None,
        ),
        line(
            "M29D_TAG_A",
            "Lev",
            "It’s yours. Show us in tomorrow.",
            DialogueTrigger::OnChoice("A".into()),
            "Balcony flats",
            Some("Vera puts the tag on the checked bag"),
        ),
        line(
            "M29D_TAG_B",
            "Lev",
            "Let me put them side by side in the hearing.",
            DialogueTrigger::OnChoice("B".into()),
            "Balcony flats",
            Some("white kettle next to empty tag string"),
        ),
        line(
            "M30A_PAVEL",
            "Pavel",
            "Council meets in the baths. It’s the only room with benches left.",
            DialogueTrigger::OnBeatStart("M30A".into()),
            "Balcony flats",
            None,
        ),
        line(
            "M30B_MIN",
            "Min",
            "Shut the steam. Nobody signs what they can’t see.",
            DialogueTrigger::OnBeatStart("M30B".into()),
            "Exchange lift",
            None,
        ),
        line(
            "M30C_SAYE",
            "Saye",
            "The last time I held a bus for one late family the driver left without us. I wouldn’t risk the coach.",
            DialogueTrigger::OnBeatStart("M30C".into()),
            "Public baths",
            None,
        ),
        line(
            "M30C_LEV",
            "Lev",
            "So you gave two families the same ticket.",
            DialogueTrigger::OnBeatStart("M30C".into()),
            "Public baths",
            None,
        ),
        line(
            "M30C_PAVEL",
            "Pavel",
            "Two women. Two rows. Only one of these numbers ever belonged to this bag.",
            DialogueTrigger::OnBeatStart("M30C".into()),
            "Public baths",
            None,
        ),
        line(
            "M30D_PAVEL",
            "Pavel",
            "Lamp’s lit. Decide who takes the seal outside this room.",
            DialogueTrigger::OnBeatStart("M30D".into()),
            "Public baths",
            None,
        ),
        line(
            "M30D_CHAIR_A",
            "Lev",
            "Keep the seal on this table. Pavel watches every stamp.",
            DialogueTrigger::OnChoice("A".into()),
            "Public baths",
            None,
        ),
        line(
            "M30D_CHAIR_B",
            "Lev",
            "Three initials before that door opens.",
            DialogueTrigger::OnChoice("B".into()),
            "Public baths",
            None,
        ),
        line(
            "M31A_INEZ",
            "Inez",
            "If your partner stops, stop with them. Raise one hand and I’ll come.",
            DialogueTrigger::OnBeatStart("M31A".into()),
            "Public baths",
            None,
        ),
        line(
            "M31B_NARA",
            "Nara",
            "Shop lane’s narrow. Buses have windows. Pick what you want watching you.",
            DialogueTrigger::OnBeatStart("M31B".into()),
            "Transformer row",
            None,
        ),
        line(
            "M31C_LEV",
            "Lev",
            "Wait for my sleeve. Now. Leave the noisy cart in the crossing.",
            DialogueTrigger::OnBeatStart("M31C".into()),
            "Transformer row",
            None,
        ),
        line(
            "M31D_BO",
            "Bo",
            "Bed forty-eight.",
            DialogueTrigger::OnBeatStart("M31D".into()),
            "Baggage room",
            None,
        ),
        line(
            "M31D_LEV",
            "Lev",
            "Leave space for twenty-four more names.",
            DialogueTrigger::OnBeatStart("M31D".into()),
            "Baggage room",
            None,
        ),
        line(
            "M31D_BO_2",
            "Bo",
            "I’ll get a second board.",
            DialogueTrigger::OnBeatStart("M31D".into()),
            "Baggage room",
            None,
        ),
        line(
            "M32A_BO",
            "Bo",
            "Wheels locked. Come see what you went through a furnace for.",
            DialogueTrigger::OnBeatStart("M32A".into()),
            "Baggage room",
            None,
        ),
        line(
            "M32B_LEV",
            "Lev",
            "Two scrapes after every turn.",
            DialogueTrigger::OnBeatStart("M32B".into()),
            "Ticket office",
            None,
        ),
        line(
            "M32B_BO",
            "Bo",
            "Wheels don’t change feet. Look underneath.",
            DialogueTrigger::OnBeatStart("M32B".into()),
            "Ticket office",
            None,
        ),
        line(
            "M32C_BO",
            "Bo",
            "Cable’s lifting. Pick a side!",
            DialogueTrigger::OnBeatStart("M32C".into()),
            "Ticket office",
            None,
        ),
        line(
            "M32C_LEV",
            "Lev",
            "I’ll cross through the post when it sags.",
            DialogueTrigger::OnBeatStart("M32C".into()),
            "Ticket office",
            None,
        ),
        line(
            "M32D_SAYE",
            "Saye",
            "Look past the washout.",
            DialogueTrigger::OnBeatStart("M32D".into()),
            "Dispatch perch",
            None,
        ),
        line(
            "M32D_LEV",
            "Lev",
            "There really is another coach.",
            DialogueTrigger::OnBeatStart("M32D".into()),
            "Dispatch perch",
            None,
        ),
        line(
            "M32D_SAYE_2",
            "Saye",
            "And there really isn’t any track.",
            DialogueTrigger::OnBeatStart("M32D".into()),
            "Dispatch perch",
            Some("Bo chalks two columns and leaves room for a third"),
        ),
    ];
    if let Some(r08) = FragmentId::new(8) {
        out.insert(
            2,
            line(
                "R08_LEV",
                "Lev",
                "I felt the wire move. Their words are still theirs.",
                DialogueTrigger::OnFragment(r08),
                "Relay tenement",
                None,
            ),
        );
    }
    if let Some(b07) = BossId::new(7) {
        out.push(line(
            "B07_P1_BO",
            "Bo",
            "Cable’s lifting. Pick a side!",
            DialogueTrigger::OnBossPhase {
                boss: b07,
                phase: 1,
            },
            "Ticket office",
            None,
        ));
    }
    out
}

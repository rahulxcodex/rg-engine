//! Phase 10 — Wait for an answer (`M37`–`M40`, `B08` The Choir, Certificate Board,
//! protected `M38` return save, all three departures, and the shared 60-second clinic ending).
//!
//! Covers:
//! - `M37 · The other shore` (`C3`–`C4`–`D1`, 50 min): ballast test, manual fallback descent,
//!   and the `LINE`/`BRAKE`/`WITNESS` certificate board with spent-source strike-throughs.
//! - `M38 · Last requests` (`D1`–`D3`–`D4`, 60 min): elected authority (`CHAIR`/`NAMES`),
//!   valve hall public vs service lines, group speaker order, muster plan preview, and the
//!   permanent protected return snapshot before committing `M39`.
//! - `M39 · The voice of Karst` (`D4`–`D2`–`D1`, 75 min): mechanical master loop, bowl-call
//!   interruption (`M35` diversion), `B08` The Choir across three gantries (`S23`/`S24`/`CHAIR`),
//!   and hand disconnection with Ana's two taps (or Mira's semaphore fallback).
//! - `M40 · Count them out` (`D1`–`K2`–`I1`, 55 min): chalkboard readback (`1..=48` + `3×8`),
//!   departure stamping (`TheList`, `TheSwap`, `SecondBell`), personal errands, and the quiet
//!   60-second clinic memorial ending saved separately from the protected `M38` return save.

use crate::contracts::{BossContractState, BossPhaseCheckpoint, BossResolution};
use crate::dialogue::{DeliveryChannel, DialogueLine, DialogueTrigger};
use crate::mission::{
    BeatDef, CheckpointDef, FailureRecoveryDef, JoinPolicy, MissionDef, ObjectiveDef,
};
use crate::registry::{
    BossId, CampaignFlags, Certificate, DecisionBranch, DecisionFlag, FragmentId, MissionId,
    SideOutcome, SideStoryId,
};
use crate::systems::travel::Pose;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::sync::OnceLock;

/// Reach distance (metres) for field interactions, matching Phases 1–9.
pub const INTERACT_REACH_M: f64 = 1.85;

/// Total non-operator residents accounted for in the final manifest (`1..=48`).
pub const TOTAL_RESIDENTS: u8 = 48;

/// Total workers accounted for in the final manifest (`W01..=W24`, `3 × 8`).
pub const TOTAL_WORKERS: u8 = 24;

/// Total people counted on the final departure board (`48 + 24 = 72`, excluding 12 relay operators and Lev).
pub const TOTAL_MANIFEST_PEOPLE: u8 = TOTAL_RESIDENTS + TOTAL_WORKERS;

/// Relay rear-guard operators kept strictly separate from the 72 manifest entries.
pub const RELAY_OPERATORS: u8 = 12;

/// Tell diagram shown from attempt 2 onward in `B08` The Choir (common boss contract).
pub const B08_TELL_DIAGRAM: &str = "B08 The Choir: (1) Watch the vibrating cone and alternating white bars to spot the live horn; \
     cut its local feed when the red needle falls. (2) A warning lamp and chain tension precede each \
     gate reversal by 2 s; send 3 groups of 4 across (M35 diversion or manual striker; S23 marks safe side). \
     (3) Support the bell team through S24/Saye's interruption, carry loose tape past 2 closing shutters, \
     and pull the stop lever during an audible gap. High walkway remains viable without ammo.";

/// One authored field stop inside `phase10-stops.json`.
#[derive(Clone, Debug, Deserialize)]
pub struct RouteStop {
    /// Stable stop ID.
    pub id: String,
    /// East coordinate (metres).
    pub x: f64,
    /// North coordinate (metres).
    pub z: f64,
    /// Primary action prompt (`E`).
    pub label: String,
    /// Optional alternate action prompt (`Q`).
    pub alt: Option<String>,
    /// Beat ID (`M37A`..`M40D`).
    pub beat: String,
    /// Owning mission number (`37`..`40`).
    pub mission: u8,
    /// Anchor landmark ID (`C4`..`I1`).
    pub anchor: String,
    /// Optional boss ID (`"B08"`).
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

/// Loads all Phase 10 route stops from `phase10-stops.json`.
pub fn stops() -> &'static [RouteStop] {
    static STOPS: OnceLock<Vec<RouteStop>> = OnceLock::new();
    STOPS.get_or_init(|| {
        serde_json::from_str(include_str!("../../phase10-stops.json")).unwrap_or_default()
    })
}

/// The three authored campaign departures (no phantom fourth departure exists).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DepartureBranch {
    /// 48 residents on train (K2); Ana + 23 workers up ridge (A3).
    TheList,
    /// Residents 01–24 + W01–24 on train (K2); residents 25–48 to ridge (A3).
    TheSwap,
    /// 48 residents by rail (K2); 3 × 8 workers over cable divide (C4); requires LINE+BRAKE+WITNESS.
    SecondBell,
}

impl DepartureBranch {
    /// All three valid departure branches in board order.
    pub const ALL: [Self; 3] = [Self::TheList, Self::TheSwap, Self::SecondBell];

    /// Stable identifier code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::TheList => "THE_LIST",
            Self::TheSwap => "THE_SWAP",
            Self::SecondBell => "SECOND_BELL",
        }
    }

    /// Display title matching `Second-Bell-Campaign.md`.
    pub const fn title(self) -> &'static str {
        match self {
            Self::TheList => "The List · hot beds",
            Self::TheSwap => "The Swap · the other key",
            Self::SecondBell => "Second Bell · eight at a time",
        }
    }

    /// Parses canonical departure string.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_uppercase().as_str() {
            "THE_LIST" | "THELIST" | "LIST" => Some(Self::TheList),
            "THE_SWAP" | "THESWAP" | "SWAP" => Some(Self::TheSwap),
            "SECOND_BELL" | "SECONDBELL" | "CABLE" => Some(Self::SecondBell),
            _ => None,
        }
    }
}

/// Status of one source pair on the `M37D` certificate board.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CertificateSourceRow {
    /// Certificate code (`"LINE"`, `"BRAKE"`, `"WITNESS"`).
    pub certificate: String,
    /// True once held (via timely or late turn-in of either source).
    pub present: bool,
    /// Primary side-story source (`"S09"`, `"S05"`, `"S08"`).
    pub source_a: String,
    /// Location of source A (`"H2"`, `"K1"`, `"L3"`).
    pub location_a: String,
    /// True if source A was completed as Choice B or skipped (struck through).
    pub source_a_spent: bool,
    /// Secondary side-story source (`"S19"`, `"S16"`, `"S14"`).
    pub source_b: String,
    /// Location of source B (`"B2"`, `"E2"`, `"F3"`).
    pub location_b: String,
    /// True if source B was completed as Choice B or skipped (struck through).
    pub source_b_spent: bool,
    /// True if both sources are spent without awarding this certificate.
    pub both_spent: bool,
    /// Read-aloud status line matching `Second-Bell-Campaign.md`.
    pub dialogue: String,
    /// Consequence prop displayed on the `M38D` muster plan when missing.
    pub missing_prop: String,
}

/// Complete `M37D` certificate board snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CertificateBoard {
    /// Rows for `LINE`, `BRAKE`, and `WITNESS` in canonical order.
    pub rows: Vec<CertificateSourceRow>,
    /// True when all three certificates are held and `SecondBell` is unlocked.
    pub second_bell_unlocked: bool,
    /// Human-readable reasons keeping `SecondBell` locked (empty when unlocked).
    pub locked_reasons: Vec<String>,
    /// Duplicate certificate trade tickets accumulated (`10` each, never doubles capacity).
    pub duplicate_cert_tickets: u32,
}

fn source_spent(flags: &CampaignFlags, side_num: u8) -> bool {
    let Some(id) = SideStoryId::new(side_num) else {
        return false;
    };
    matches!(
        flags.side_outcome(id),
        SideOutcome::ChoiceB | SideOutcome::LateTurnIn(DecisionBranch::B) | SideOutcome::Skipped
    )
}

/// Evaluates the `M37D` certificate board directly from persisted [`CampaignFlags`].
pub fn evaluate_certificate_board(flags: &CampaignFlags) -> CertificateBoard {
    let specs = [
        (
            Certificate::Line,
            9u8,
            "H2",
            19u8,
            "B2",
            "Deni: I’ve heard the other side.",
            "Bela has copper at H2. I can dig another line at B2.",
            "loose plug",
        ),
        (
            Certificate::Brake,
            5u8,
            "K1",
            16u8,
            "E2",
            "Bo: Held under load.",
            "Try the trial slope at K1 or Yun’s poles at E2.",
            "cracked governor",
        ),
        (
            Certificate::Witness,
            8u8,
            "L3",
            14u8,
            "F3",
            "Pavel: There’s a name under the test.",
            "Yara at the ferry or my register in the baths.",
            "pulled-out empty chair",
        ),
    ];

    let mut rows = Vec::with_capacity(3);
    let mut locked_reasons = Vec::new();
    for (cert, s_a, loc_a, s_b, loc_b, present_line, missing_line, missing_prop) in specs {
        let present = flags.certificates.contains(&cert);
        let a_spent = source_spent(flags, s_a);
        let b_spent = source_spent(flags, s_b);
        let both_spent = !present && a_spent && b_spent;
        let dialogue = if present {
            present_line.into()
        } else if both_spent {
            "Rafi: That work went elsewhere. We’ll prepare the ridge.".into()
        } else {
            missing_line.into()
        };
        if !present {
            locked_reasons.push(if both_spent {
                format!("{}: both sources spent", cert.code())
            } else {
                format!("{}: missing ({})", cert.code(), missing_prop)
            });
        }
        rows.push(CertificateSourceRow {
            certificate: cert.code().into(),
            present,
            source_a: format!("S{s_a:02}"),
            location_a: loc_a.into(),
            source_a_spent: a_spent,
            source_b: format!("S{s_b:02}"),
            location_b: loc_b.into(),
            source_b_spent: b_spent,
            both_spent,
            dialogue,
            missing_prop: missing_prop.into(),
        });
    }

    CertificateBoard {
        rows,
        second_bell_unlocked: flags.cable_departure_unlocked(),
        locked_reasons,
        duplicate_cert_tickets: flags.duplicate_cert_tickets,
    }
}

/// Final `M38D` muster plan preview before locking the protected return save.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MusterPlanPreview {
    /// Certificate board evaluation (`LINE`/`BRAKE`/`WITNESS`).
    pub certificates: CertificateBoard,
    /// Unresolved side-story codes (`S01`..`S24`).
    pub unresolved_jobs: Vec<String>,
    /// Late turn-in side-story codes (`S01`..`S24`) signed onto the D1 card board.
    pub late_turn_ins: Vec<String>,
    /// Uncollected meteorite fragment IDs (`R01`..`R09`).
    pub missed_fragments: Vec<String>,
    /// Available departures (always includes `THE_LIST` and `THE_SWAP`; `SECOND_BELL` iff all 3 certs).
    pub available_departures: Vec<String>,
    /// Chair reaction (`"saye_retained"` vs `"council_three_marks"` vs `"council_pending"`).
    pub chair_state: String,
    /// Names reaction (`"published_placards"` vs `"sealed_envelopes"` vs `"unlisted"`).
    pub names_state: String,
    /// True when all three certificates are held (Inez clicks off desk lamp).
    pub all_three_desk_lamp_off: bool,
    /// Confirmation prompt text.
    pub prompt: String,
}

/// Builds the `M38D` muster plan preview from `CampaignFlags` and collected fragments (`1..=9`).
pub fn build_muster_plan(
    flags: &CampaignFlags,
    collected_fragments: &BTreeSet<u8>,
) -> MusterPlanPreview {
    let certificates = evaluate_certificate_board(flags);
    let mut unresolved_jobs = Vec::new();
    let mut late_turn_ins = Vec::new();
    for id in SideStoryId::all() {
        let outcome = flags.side_outcome(id);
        match outcome {
            SideOutcome::LateTurnIn(_) => late_turn_ins.push(id.code()),
            SideOutcome::ChoiceA | SideOutcome::ChoiceB | SideOutcome::Skipped => {}
            SideOutcome::Unstarted | SideOutcome::Deferred => unresolved_jobs.push(id.code()),
        }
    }
    let missed_fragments = (1..=9u8)
        .filter(|i| !collected_fragments.contains(i))
        .map(|i| format!("R{i:02}"))
        .collect();
    let mut available_departures = vec![
        DepartureBranch::TheList.code().into(),
        DepartureBranch::TheSwap.code().into(),
    ];
    if certificates.second_bell_unlocked {
        available_departures.push(DepartureBranch::SecondBell.code().into());
    }
    let chair_state = match flags.decision(DecisionFlag::Chair) {
        Some(DecisionBranch::A) => "saye_retained",
        Some(DecisionBranch::B) => "council_three_marks",
        None => "council_pending",
    }
    .into();
    let names_state = match flags.decision(DecisionFlag::Names) {
        Some(DecisionBranch::A) => "published_placards",
        Some(DecisionBranch::B) => "sealed_envelopes",
        None => "unlisted",
    }
    .into();
    let all_three_desk_lamp_off = certificates.second_bell_unlocked;
    MusterPlanPreview {
        certificates,
        unresolved_jobs,
        late_turn_ins,
        missed_fragments,
        available_departures,
        chair_state,
        names_state,
        all_three_desk_lamp_off,
        prompt: "Keep this return point and go?".into(),
    }
}

/// Exact card-by-card departure manifest enforcing `48 + 24 = 72` unique people.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepartureManifest {
    /// Selected departure branch.
    pub branch: DepartureBranch,
    /// Card IDs routed onto the train (`K2`, always length `48`).
    pub train_ids: Vec<String>,
    /// Card IDs routed up to the ridge shelter (`A3`, length `24` for List/Swap, `0` for Second Bell).
    pub ridge_ids: Vec<String>,
    /// Worker IDs sent across the cable in 3 loads of 8 (`C4`, length `24` for Second Bell, `0` otherwise).
    pub cable_loads: Vec<Vec<String>>,
    /// True when valley clinic power is extinguished (Second Bell only).
    pub clinic_power_off: bool,
    /// Count of rear-guard relay operators explicitly excluded from both manifests (`12`).
    pub excluded_relay_operators: u8,
    /// Lev is explicitly excluded from both manifests.
    pub excluded_lev: bool,
    /// Total unique people counted (`72`).
    pub total_unique_people: u8,
}

/// Builds the exact `M40B` manifest for `branch`, guaranteeing every person appears once.
pub fn build_departure_manifest(branch: DepartureBranch) -> DepartureManifest {
    let residents: Vec<String> = (1..=TOTAL_RESIDENTS)
        .map(|i| format!("RES{i:02}"))
        .collect();
    let workers: Vec<String> = (1..=TOTAL_WORKERS).map(|i| format!("W{i:02}")).collect();
    let (train_ids, ridge_ids, cable_loads, clinic_power_off) = match branch {
        DepartureBranch::TheList => (residents, workers, Vec::new(), false),
        DepartureBranch::TheSwap => {
            let mut train = residents[..24].to_vec();
            train.extend(workers);
            let ridge = residents[24..].to_vec();
            (train, ridge, Vec::new(), false)
        }
        DepartureBranch::SecondBell => {
            let loads = vec![
                workers[0..8].to_vec(),
                workers[8..16].to_vec(),
                workers[16..24].to_vec(),
            ];
            (residents, Vec::new(), loads, true)
        }
    };
    let mut seen = BTreeSet::new();
    for id in train_ids
        .iter()
        .chain(ridge_ids.iter())
        .chain(cable_loads.iter().flat_map(|l| l.iter()))
    {
        seen.insert(id.clone());
    }
    DepartureManifest {
        branch,
        train_ids,
        ridge_ids,
        cable_loads,
        clinic_power_off,
        excluded_relay_operators: RELAY_OPERATORS,
        excluded_lev: true,
        total_unique_people: seen.len() as u8,
    }
}

/// Separate ending album snapshot saved independently from the protected `M38` return save.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndingAlbum {
    /// Departure branch completed.
    pub branch: DepartureBranch,
    /// Exact manifest of all 72 unique people.
    pub manifest: DepartureManifest,
    /// `"tap_twice"` or `"wait_for_inez"` (both yield a human two-tap reply).
    pub two_tap_choice: String,
    /// Always true — the sliver stays quiet and auto-gestures are disabled in the closing cut.
    pub sliver_quiet: bool,
    /// Always true — two uneven contacts answered by two deliberate human replies.
    pub human_two_tap_verified: bool,
    /// Late helper side-story IDs read aloud by Bo in `M40`.
    pub late_helpers_read: Vec<String>,
    /// True if `CHAIR: A` (Saye retained) dictated the closing ledger.
    pub saye_retained_closing: bool,
    /// True if `VOICE: A` (public admission) played at the memorial.
    pub public_confession_memorial: bool,
    /// Clinic power state at closing (`false` only for `SecondBell`).
    pub clinic_power_off: bool,
}

/// Structured `M40B` hinged departure board state (3 leaves, 48 holes, 4 card groups, 3 spring clips).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepartureBoardState {
    pub hinged_leaves: u8,
    pub hole_count: u8,
    pub card_groups: Vec<String>,
    pub spring_clips: [bool; 3],
    pub expanded_group: Option<u8>,
    pub inspected_card_id: Option<String>,
    pub readback_complete: bool,
    pub accessible_single_press: bool,
}

impl Default for DepartureBoardState {
    fn default() -> Self {
        Self {
            hinged_leaves: 3,
            hole_count: 48,
            card_groups: vec![
                "Medical 01-24".into(),
                "Resident 25-48".into(),
                "Worker W01-W12".into(),
                "Worker W13-W24".into(),
            ],
            spring_clips: [false, false, false],
            expanded_group: None,
            inspected_card_id: None,
            readback_complete: false,
            accessible_single_press: true,
        }
    }
}

/// Canonical per-branch errand step IDs for `M40C`.
pub fn errand_steps_for(branch: DepartureBranch) -> &'static [&'static str] {
    match branch {
        DepartureBranch::TheList => &[
            "six_windows",
            "kettle_and_stamp",
            "twenty_four_lamps",
            "accessible_bed_layout",
            "letter",
            "winter_order",
        ],
        DepartureBranch::TheSwap => &[
            "boarding_order_24_24",
            "two_baggage_passes",
            "lena",
            "kettle",
            "steward",
            "names_25_48_ordered",
            "register",
            "schoolroom_confession_dependent",
        ],
        DepartureBranch::SecondBell => &[
            "witness_selected",
            "load_1_clinic_blackout",
            "load_2_return_hesitation",
            "load_3_ana_and_bell",
            "medicine_delivery",
            "radio_count",
        ],
    }
}

/// Deterministic 60 Hz (3,600-tick) closing clinic memorial state (`M40D`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClosingTimelineState {
    pub elapsed_ticks: u32,
    pub total_ticks: u32,
    pub segment: String,
    pub prompts_visible: bool,
    pub credits_ready: bool,
    pub voice_branch: String,
    pub chair_branch: String,
    pub clinic_power_off: bool,
    pub lantern_exposure_only: bool,
    pub plaque_present: bool,
    pub bag_present: bool,
    pub ellipse_25cm_present: bool,
    pub six_rails_present: bool,
    pub hook_present: bool,
    pub retained_furnishings: bool,
    pub sliver_quiet: bool,
    pub post_confirmation_attack: bool,
    pub final_speech: bool,
    pub tap_choice: Option<String>,
    pub tap_count: u8,
    pub living_reply: bool,
    pub silence_after_inez: bool,
}

impl ClosingTimelineState {
    pub const TOTAL_TICKS: u32 = 3600;

    pub fn new(voice_branch: &str, chair_branch: &str, clinic_power_off: bool) -> Self {
        Self {
            elapsed_ticks: 0,
            total_ticks: Self::TOTAL_TICKS,
            segment: "memorial".into(),
            prompts_visible: true,
            credits_ready: false,
            voice_branch: voice_branch.into(),
            chair_branch: chair_branch.into(),
            clinic_power_off,
            lantern_exposure_only: clinic_power_off,
            plaque_present: true,
            bag_present: true,
            ellipse_25cm_present: true,
            six_rails_present: true,
            hook_present: true,
            retained_furnishings: true,
            sliver_quiet: true,
            post_confirmation_attack: false,
            final_speech: false,
            tap_choice: None,
            tap_count: 0,
            living_reply: false,
            silence_after_inez: false,
        }
    }

    /// Advances the closing timeline deterministically by `delta_ticks` at 60 Hz.
    pub fn advance(&mut self, delta_ticks: u32) {
        self.elapsed_ticks = self
            .elapsed_ticks
            .saturating_add(delta_ticks)
            .min(self.total_ticks);
        self.segment = match self.elapsed_ticks {
            0..=899 => "memorial",
            900..=1559 => "ledger",
            1560..=2399 => "cup_hook",
            2400..=3419 => "two_taps",
            _ => "empty_door",
        }
        .into();
        self.prompts_visible = self.elapsed_ticks < 3420;
        self.credits_ready = self.elapsed_ticks >= self.total_ticks;
    }

    /// Records the player's closing choice during the 40–57 s window (`tap_twice`, `wait_for_inez`, or `silence_after_inez`).
    pub fn apply_tap_action(&mut self, action: &str) -> Result<(), String> {
        if !(2400..3420).contains(&self.elapsed_ticks) {
            return Err("Tap interaction allowed only during 40-57 s window".into());
        }
        match action {
            "tap" => {
                self.tap_count = self.tap_count.saturating_add(1).min(2);
                self.tap_choice = Some("tap_twice".into());
                if self.tap_count == 2 {
                    self.living_reply = true;
                }
                Ok(())
            }
            "wait_for_inez" => {
                self.tap_choice = Some("wait_for_inez".into());
                self.living_reply = true;
                self.silence_after_inez = false;
                Ok(())
            }
            "silence_after_inez" => {
                self.tap_choice = Some("wait_for_inez".into());
                self.living_reply = false;
                self.silence_after_inez = true;
                Ok(())
            }
            _ => Err(format!("Unknown closing tap action: {action}")),
        }
    }
}

/// Persisted Phase 10 field progression state stored inside `CampaignSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Phase10State {
    /// Index of the next stop in [`stops`].
    pub step: usize,
    /// Completed stop IDs.
    pub completed_stops: BTreeSet<String>,
    /// Stop IDs resolved via their alternate option (`Q`).
    pub choices: Vec<String>,
    /// Items, certificates, and closing keys earned during Phase 10.
    pub inventory: Vec<String>,
    /// Prior `S22` check recorded during `M37B`.
    pub s22_check: Option<String>,
    /// True if a failed ballast test granted a spare drum and shorter repeat (`M37B`).
    pub ballast_spare_drum_repeat: bool,
    /// Manual fallback descent direction (`"train"` or `"ridge"`).
    pub fallback_descent: Option<String>,
    /// Transfers opened between rail (`K2`), ridge (`A3`), and cable (`C4`) staging points (`M37D`).
    pub staging_transfers_open: bool,
    /// True once `M38` elected authority reaction (`CHAIR`/`NAMES`) is checked.
    pub m38_authority_checked: bool,
    /// True once public (white) and service (repainted white) lines are isolated (`M38B`).
    pub valve_lines_isolated: bool,
    /// True once final answers from Bo, Ana, and Inez have played (`M38C`).
    pub speaker_order_set: bool,
    /// True once the permanent protected `M38` return point is confirmed (`M38D`).
    pub protected_return_saved: bool,
    /// True while player opted to "Keep searching" at `M38D` before committing `M39`.
    pub keep_searching_active: bool,
    /// True once side outcomes were frozen and escorts placed on standby at `M38D`.
    pub side_outcomes_frozen: bool,
    /// True once the coordinated `M35` district diversion was used during `M39B`/`M39C`.
    pub m39_diversion_used: bool,
    /// Prior `S23`, `S24`, and `CHAIR` interruption checks recorded in `M39C`.
    pub s23_check: Option<String>,
    pub s24_check: Option<String>,
    pub chair_interruption: Option<String>,
    /// Active or resolved `B08` The Choir boss contract state.
    pub choir: Option<BossContractState>,
    /// True if the bell line failed and Mira raised two visible semaphore panels (`M39D`).
    pub semaphore_fallback_used: bool,
    /// True once the quiet valley is committed and train signal clears (`M39D`).
    pub quiet_valley_committed: bool,
    /// True once the full departure chalkboard (`1–48` + `3×8`) has been walked (`M40A`).
    pub chalkboard_read: bool,
    /// Departure branch stamped at `M40B` (locked after stamping; cancellable before).
    pub committed_departure: Option<DepartureBranch>,
    /// Structured hinged board state (`3` leaves, `48` holes, `4` groups, `3` spring clips).
    #[serde(default)]
    pub departure_board: DepartureBoardState,
    /// Exact manifest committed at `M40B`.
    pub manifest: Option<DepartureManifest>,
    /// Number of cable loads docked (`0..=3`, only for `SecondBell`).
    pub cable_loads_docked: u8,
    /// True once cable load 1 docked and cut clinic power (`SecondBell`).
    #[serde(default)]
    pub clinic_power_off: bool,
    /// True once load 2 return-handle hesitation occurred (`SecondBell`).
    #[serde(default)]
    pub return_handle_hesitation: bool,
    /// True once load 3 carried Ana last and rang the separate arrival bell (`SecondBell`).
    #[serde(default)]
    pub arrival_bell_rung: bool,
    /// Completed individual errand step IDs persisted per departure branch (`M40C`).
    #[serde(default)]
    pub errand_steps_completed: BTreeSet<String>,
    /// True once the selected departure's personal errand completed (`M40C`).
    pub personal_errand_done: bool,
    /// Active deterministic 60 Hz closing timeline (`M40D`).
    #[serde(default)]
    pub closing_timeline: Option<ClosingTimelineState>,
    /// Separate ending album saved on completion of `M40D` (never overwrites `M38` return).
    pub ending_album: Option<EndingAlbum>,
    /// Separate per-branch ending albums keyed by branch code (`THE_LIST`, `THE_SWAP`, `SECOND_BELL`).
    #[serde(default)]
    pub ending_albums: std::collections::BTreeMap<String, EndingAlbum>,
    /// M37: Empty test car is always safe to retrieve.
    #[serde(default)]
    pub empty_test_car_retrievable: bool,
    /// M38: Minimum field kit issued at commitment.
    #[serde(default)]
    pub minimum_field_kit_issued: bool,
    /// M38: Both escorts placed on standby at commitment.
    #[serde(default)]
    pub escorts_on_standby: bool,
    /// M39: Escorted travel back to the platforms started after disconnecting Lev's voice.
    #[serde(default)]
    pub escorted_return_started: bool,
    /// M40: Doors sealed via accessible hold or single press.
    #[serde(default)]
    pub doors_sealed_accessible: bool,
}

/// Authored world-space gantry waypoints for `B08` The Choir (`D4` → `D2` → `D1`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChoirWaypoint {
    pub id: String,
    pub label: String,
    pub x: f64,
    pub z: f64,
}

/// Returns the canonical `D4` → `D2` → `D1` gantry sequence for `B08` The Choir.
pub fn choir_gantry_waypoints() -> Vec<ChoirWaypoint> {
    vec![
        ChoirWaypoint {
            id: "D4".into(),
            label: "Gantry 1 · Relay mouth (D4)".into(),
            x: 6644.0,
            z: 4662.0,
        },
        ChoirWaypoint {
            id: "D2".into(),
            label: "Gantry 2 · Gate bridge (D2)".into(),
            x: 7152.0,
            z: 5662.0,
        },
        ChoirWaypoint {
            id: "D1".into(),
            label: "Gantry 3 · Bell platform (D1)".into(),
            x: 6352.0,
            z: 5328.0,
        },
    ]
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

impl Phase10State {
    /// Docks one of the three `SecondBell` cable loads (`1`, `2`, or `3`) independently.
    ///
    /// - Load 1 (`W01-W08`): triggers clinic blackout (`clinic_power_off = true`).
    /// - Load 2 (`W09-W16`): records return-handle hesitation (`return_handle_hesitation = true`).
    /// - Load 3 (`W17-W24`): carries Ana last and rings the separate arrival bell (`arrival_bell_rung = true`).
    pub fn dock_cable_load(&mut self, load_id: u8) -> Result<u8, String> {
        if self.committed_departure != Some(DepartureBranch::SecondBell) {
            return Err("Cable loads apply only to Second Bell".into());
        }
        if !matches!(load_id, 1..=3) {
            return Err("Invalid cable load id".into());
        }
        if load_id != self.cable_loads_docked + 1 {
            return Err(format!(
                "Expected load {} next, got {}",
                self.cable_loads_docked + 1,
                load_id
            ));
        }
        self.cable_loads_docked = load_id;
        self.departure_board.spring_clips[(load_id - 1) as usize] = true;
        match load_id {
            1 => {
                self.clinic_power_off = true;
                self.errand_steps_completed
                    .insert("load_1_clinic_blackout".into());
            }
            2 => {
                self.return_handle_hesitation = true;
                self.errand_steps_completed
                    .insert("load_2_return_hesitation".into());
            }
            3 => {
                self.arrival_bell_rung = true;
                self.errand_steps_completed
                    .insert("load_3_ana_and_bell".into());
            }
            _ => {}
        }
        Ok(self.cable_loads_docked)
    }

    /// Expands one of the 4 card groups on the `M40B` hinged departure board (`0..=3`).
    pub fn expand_board_group(&mut self, group_index: u8) -> Result<(), String> {
        if group_index as usize >= self.departure_board.card_groups.len() {
            return Err(format!("Invalid board group index: {group_index}"));
        }
        self.departure_board.expanded_group = Some(group_index);
        Ok(())
    }

    /// Inspects an individual boarding card on the `M40B` board.
    pub fn inspect_board_card(&mut self, card_id: &str) -> Result<(), String> {
        let valid = crate::systems::evacuation::canonical_roll()
            .iter()
            .any(|c| c.id == card_id);
        if !valid {
            return Err(format!("Unknown boarding card id: {card_id}"));
        }
        self.departure_board.inspected_card_id = Some(card_id.into());
        Ok(())
    }

    /// Marks the `M40B` departure board readback complete.
    pub fn confirm_board_readback(&mut self) {
        self.departure_board.readback_complete = true;
    }

    /// Records one individual persisted errand step for the committed departure branch (`M40C`).
    pub fn complete_errand_step(&mut self, step_id: &str) -> Result<usize, String> {
        let branch = self
            .committed_departure
            .ok_or_else(|| "No departure branch committed".to_string())?;
        let allowed = errand_steps_for(branch);
        if !allowed.contains(&step_id) {
            return Err(format!(
                "Step {step_id} does not belong to branch {}",
                branch.code()
            ));
        }
        if branch == DepartureBranch::SecondBell {
            match step_id {
                "load_1_clinic_blackout" if self.cable_loads_docked < 1 => {
                    return Err("Dock cable load 1 before completing load_1_clinic_blackout".into());
                }
                "load_2_return_hesitation" if self.cable_loads_docked < 2 => {
                    return Err("Dock cable load 2 before completing load_2_return_hesitation".into());
                }
                "load_3_ana_and_bell" if self.cable_loads_docked < 3 => {
                    return Err("Dock cable load 3 before completing load_3_ana_and_bell".into());
                }
                _ => {}
            }
        }
        self.errand_steps_completed.insert(step_id.into());
        Ok(self.errand_steps_completed.len())
    }

    /// Returns whether all authored errand steps for the committed branch are complete.
    pub fn all_errand_steps_done(&self) -> bool {
        let Some(branch) = self.committed_departure else {
            return false;
        };
        errand_steps_for(branch)
            .iter()
            .all(|s| self.errand_steps_completed.contains(*s))
    }

    /// Initializes the deterministic 60 Hz closing clinic timeline (`M40D`).
    pub fn start_closing_timeline(&mut self, flags: &CampaignFlags) -> &mut ClosingTimelineState {
        let voice = if flags.decision(DecisionFlag::Voice) == Some(DecisionBranch::B) {
            "B"
        } else {
            "A"
        };
        let chair = if flags.decision(DecisionFlag::Chair) == Some(DecisionBranch::B) {
            "B"
        } else {
            "A"
        };
        let clinic_off = self.committed_departure == Some(DepartureBranch::SecondBell);
        self.closing_timeline
            .get_or_insert_with(|| ClosingTimelineState::new(voice, chair, clinic_off))
    }

    /// Creates a practice copy of `B08` The Choir that yields zero campaign supplies.
    pub fn new_b08_practice() -> Option<BossContractState> {
        let b08 = BossId::new(8)?;
        let mut contract = BossContractState::new(b08, true);
        contract.checkpoint_phase(BossPhaseCheckpoint {
            boss: b08,
            phase: 1,
            objective_state: "live_horn_feed".into(),
            kit_stock: 2,
            remaining_cache: 0,
            tick: 0,
        });
        Some(contract)
    }

    /// Selects or updates the departure branch before `M40B` stamps it.
    ///
    /// Returns `Err` if `SecondBell` is requested without all three certificates (`LINE`, `BRAKE`,
    /// `WITNESS`), or if a departure has already been stamped in `M40B`.
    pub fn select_departure(
        &mut self,
        branch: DepartureBranch,
        flags: &CampaignFlags,
    ) -> Result<(), String> {
        if self.manifest.is_some() {
            return Err("Departure already stamped on the board".into());
        }
        if branch == DepartureBranch::SecondBell && !flags.cable_departure_unlocked() {
            let missing: Vec<_> = flags
                .missing_certificates()
                .into_iter()
                .map(|c| c.code().to_string())
                .collect();
            return Err(format!(
                "Second Bell locked; missing certificates: {}",
                missing.join(", ")
            ));
        }
        self.committed_departure = Some(branch);
        Ok(())
    }

    /// Cancels an unstamped departure selection ("Let me look again") with zero consequence.
    pub fn cancel_departure_before_stamp(&mut self) -> bool {
        if self.manifest.is_some() {
            return false;
        }
        self.committed_departure = None;
        true
    }

    /// Advances the active Phase 10 field stop after checking position, prerequisites, and guards.
    ///
    /// Returns `Some(beat_ended)` on success. Returning `Some(false)` on `M38D` when `alt == true`
    /// ("Keep searching") leaves the campaign open for indefinite free travel without committing.
    pub fn interact(
        &mut self,
        player: Pose,
        id: &str,
        alt: bool,
        flags: &mut CampaignFlags,
        boss_resolution: Option<BossResolution>,
        m35_diversion_earned: bool,
    ) -> Option<bool> {
        let stop = stops().get(self.step)?;
        if stop.id != id
            || (alt && stop.alt.is_none())
            || !(player.x.is_finite() && player.z.is_finite())
        {
            return None;
        }
        if (player.x - stop.x).hypot(player.z - stop.z) > INTERACT_REACH_M {
            return None;
        }
        match id {
            "upper_cable_landing" => {
                self.inventory.push("Upper cable landing survey".into());
            }
            "ballast_test_drums" => {
                self.s22_check = Some(check_side(
                    flags,
                    22,
                    "weighted_cases_steady",
                    "drum_rollers_winch",
                    "handle_slipping_car",
                ));
                self.empty_test_car_retrievable = true;
                self.ballast_spare_drum_repeat = alt;
                self.inventory.push(
                    if alt {
                        "Spare ballast drum"
                    } else {
                        "Ballast test tally"
                    }
                    .into(),
                );
            }
            "manual_fallback_descent" => {
                self.fallback_descent = Some(if alt { "ridge" } else { "train" }.into());
                self.inventory.push("Manual fallback stripe".into());
            }
            "certificate_board_review" => {
                self.staging_transfers_open = true;
                self.inventory.push("Staging transfer pass".into());
            }
            "elected_authority_meet" => {
                self.m38_authority_checked = true;
                self.inventory.push("Authority sign-off sheet".into());
            }
            "valve_hall_isolate" => {
                self.valve_lines_isolated = true;
                self.inventory.push("Valve hall isolation key".into());
            }
            "speaker_order_answers" => {
                self.speaker_order_set = true;
                self.inventory.push("Final speaker order map".into());
            }
            "muster_plan_commit" => {
                if alt {
                    // "Keep searching": leaves everything open for indefinite free travel.
                    self.keep_searching_active = true;
                    return Some(false);
                }
                self.keep_searching_active = false;
                self.protected_return_saved = true;
                self.side_outcomes_frozen = true;
                self.minimum_field_kit_issued = true;
                self.escorts_on_standby = true;
                flags.departure_committed = true;
                self.inventory.push("Protected M38 return seal".into());
                self.inventory.push("Minimum field kit".into());
                self.inventory.push("Both escorts on standby".into());
            }
            "relay_master_loop" => {
                self.inventory.push("Master loop tape notes".into());
            }
            "interrupt_bowl_call" => {
                self.m39_diversion_used = m35_diversion_earned;
                self.inventory.push("Bowl diversion call".into());
            }
            "choir_boss" => {
                self.s23_check = Some(check_side(
                    flags,
                    23,
                    "observers_call_turns",
                    "reflective_retreat_trail",
                    "read_gantry_lights",
                ));
                self.s24_check = Some(check_side(
                    flags,
                    24,
                    "inez_warning_team_waits",
                    "blank_air_masks_objection",
                    "interrupt_saye_manually",
                ));
                self.chair_interruption = Some(
                    match (
                        flags.decision(DecisionFlag::Chair),
                        flags.side_outcome(SideStoryId::new(24)?),
                    ) {
                        (_, SideOutcome::ChoiceB | SideOutcome::LateTurnIn(DecisionBranch::B)) => {
                            "masked_by_blank_air"
                        }
                        (Some(DecisionBranch::A), _) => "saye_live_order_cut",
                        (Some(DecisionBranch::B), _) => "saye_recorded_objection_cut",
                        (None, _) => "manual_channel_cut",
                    }
                    .into(),
                );
                let b08 = BossId::new(8)?;
                let contract = self
                    .choir
                    .get_or_insert_with(|| BossContractState::new(b08, false));
                contract.checkpoint_phase(BossPhaseCheckpoint {
                    boss: b08,
                    phase: 3,
                    objective_state: self
                        .chair_interruption
                        .clone()
                        .unwrap_or_else(|| "bell_platform".into()),
                    kit_stock: self.inventory.len() as u16,
                    remaining_cache: u16::from(self.m39_diversion_used),
                    tick: 0,
                });
                let res = boss_resolution.unwrap_or(if alt {
                    BossResolution::Defeated
                } else {
                    BossResolution::Contained
                });
                let _ = contract.resolve(res);
                self.inventory.push("Loose master tape".into());
            }
            "disconnect_lev_voice" => {
                self.semaphore_fallback_used = alt;
                self.quiet_valley_committed = true;
                self.escorted_return_started = true;
                self.inventory.push("Clear train signal".into());
            }
            "read_chalkboard_escort" => {
                self.chalkboard_read = true;
                self.inventory.push("Departure board chalk tally".into());
            }
            "stamp_departure_board" => {
                let branch = self.committed_departure.unwrap_or(DepartureBranch::TheList);
                if branch == DepartureBranch::SecondBell && !flags.cable_departure_unlocked() {
                    return None;
                }
                self.committed_departure = Some(branch);
                self.departure_board.readback_complete = true;
                self.doors_sealed_accessible = true;
                self.manifest = Some(build_departure_manifest(branch));
                self.inventory.push(format!("Stamped {}", branch.code()));
            }
            "personal_errand" => {
                let branch = self.committed_departure.unwrap_or(DepartureBranch::TheList);
                if branch == DepartureBranch::SecondBell && self.cable_loads_docked < 3 {
                    return None;
                }
                self.personal_errand_done = true;
                self.inventory.push("Last errand completed".into());
            }
            "hook_and_two_taps" => {
                let branch = self.committed_departure.unwrap_or(DepartureBranch::TheList);
                let manifest = self
                    .manifest
                    .clone()
                    .unwrap_or_else(|| build_departure_manifest(branch));
                let late_helpers_read = SideStoryId::all()
                    .filter(|id| matches!(flags.side_outcome(*id), SideOutcome::LateTurnIn(_)))
                    .map(|id| id.code())
                    .collect();
                let album = EndingAlbum {
                    branch,
                    clinic_power_off: manifest.clinic_power_off,
                    manifest,
                    two_tap_choice: if alt { "wait_for_inez" } else { "tap_twice" }.into(),
                    sliver_quiet: true,
                    human_two_tap_verified: true,
                    late_helpers_read,
                    saye_retained_closing: flags.decision(DecisionFlag::Chair)
                        == Some(DecisionBranch::A),
                    public_confession_memorial: flags.decision(DecisionFlag::Voice)
                        == Some(DecisionBranch::A),
                };
                self.ending_albums
                    .insert(branch.code().into(), album.clone());
                self.ending_album = Some(album);
                self.inventory.push("Cup returned to hook".into());
            }
            _ => return None,
        }
        if alt {
            self.choices.push(id.into());
        }
        self.completed_stops.insert(id.into());
        self.step += 1;
        Some(stop.end)
    }
}

/// Complete validated [`MissionDef`] catalog for Phase 10 (`M37`–`M40`).
pub fn missions() -> Vec<MissionDef> {
    type MissionSpec<'a> = (
        u8,
        &'a str,
        &'a [&'a str],
        [u16; 4],
        &'a str,
        [(&'a str, &'a str); 4],
        &'a [(&'a str, &'a str, &'a str)],
    );
    let specs: [MissionSpec<'_>; 4] = [
        (
            37,
            "The other shore",
            &["C3", "C4", "D1"],
            [10, 15, 15, 10],
            "staging_transfer_pass",
            [
                (
                    "upper_cable_landing",
                    "Take Rafi to the upper cable landing",
                ),
                (
                    "ballast_test_drums",
                    "Walk ballast test using water drums and catch test car",
                ),
                (
                    "manual_fallback_descent",
                    "Set manual fallback descent toward train or ridge",
                ),
                (
                    "certificate_board_review",
                    "Review LINE, BRAKE and WITNESS certificates",
                ),
            ],
            &[(
                "ballast_test_slip",
                "M37B_entry",
                "Failed ballast test earns a spare drum and a shorter repeat.",
            )],
        ),
        (
            38,
            "Last requests",
            &["D1", "D3", "D4"],
            [10, 15, 20, 15],
            "protected_m38_return",
            [
                ("elected_authority_meet", "Meet the elected authority"),
                (
                    "valve_hall_isolate",
                    "Isolate public white and repainted service lines",
                ),
                (
                    "speaker_order_answers",
                    "Play final answers and set speaker order",
                ),
                (
                    "muster_plan_commit",
                    "Inspect muster plan and confirm protected return",
                ),
            ],
            &[(
                "keep_searching",
                "M38D_entry",
                "Keep searching leaves the valley open without locking M39.",
            )],
        ),
        (
            39,
            "The voice of Karst",
            &["D4", "D2", "D1"],
            [15, 15, 30, 15],
            "quiet_valley_signal",
            [
                (
                    "relay_master_loop",
                    "Enter relay under crest and locate master loop",
                ),
                (
                    "interrupt_bowl_call",
                    "Interrupt master at pause to draw crowd into bowl",
                ),
                ("choir_boss", "Fight B08 The Choir across three gantries"),
                (
                    "disconnect_lev_voice",
                    "Disconnect Lev’s voice by hand for Ana’s two taps",
                ),
            ],
            &[
                (
                    "choir_missed_timing",
                    "M39C_entry",
                    "Missed timing reopens only the last loop and never resets prior gates.",
                ),
                (
                    "bell_line_lost",
                    "M39D_entry",
                    "If the bell line fails, Mira raises two visible semaphore panels.",
                ),
            ],
        ),
        (
            40,
            "Count them out",
            &["D1", "K2", "I1"],
            [10, 15, 15, 15],
            "ending_album",
            [
                (
                    "read_chalkboard_escort",
                    "Travel with escort and read the chalkboard",
                ),
                (
                    "stamp_departure_board",
                    "Confirm and stamp the chosen departure board",
                ),
                (
                    "personal_errand",
                    "Carry out the departure’s personal errand",
                ),
                (
                    "hook_and_two_taps",
                    "Return cup to hook and share the human two-tap reply",
                ),
            ],
            &[(
                "cancel_before_stamp",
                "M40B_entry",
                "Cancel before stamping with zero consequence; resume from first unplayed transfer after stamp.",
            )],
        ),
    ];

    specs
        .into_iter()
        .filter_map(
            |(num, title, route, mins, reward, beats_spec, recoveries)| {
                let id = MissionId::new(num)?;
                let mut beats = Vec::with_capacity(4);
                let mut checkpoints = Vec::with_capacity(4);
                for (i, (obj_id, label)) in beats_spec.into_iter().enumerate() {
                    let beat_id = format!("M{num:02}{}", ['A', 'B', 'C', 'D'][i]);
                    let anchor = route[(i * (route.len() - 1) + 1) / 3];
                    checkpoints.push(CheckpointDef {
                        id: format!("{beat_id}_entry"),
                        beat_id: beat_id.clone(),
                        anchor: anchor.into(),
                        preserve_props: true,
                    });
                    beats.push(BeatDef {
                        id: beat_id,
                        target_minutes: mins[i],
                        summary: label.into(),
                        objectives: vec![ObjectiveDef {
                            id: obj_id.into(),
                            fact_class: 100 * u16::from(num) + 10 * i as u16,
                            threshold: 1,
                            label: label.into(),
                        }],
                        join: JoinPolicy::All,
                    });
                }
                let failure_recovery = recoveries
                    .iter()
                    .map(|(trig, fb, desc)| FailureRecoveryDef {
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
            },
        )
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

/// Complete sanitized dialogue script for Phase 10 (`M37`–`M40`, `B08`).
pub fn dialogue_script() -> Vec<DialogueLine> {
    vec![
        line(
            "M37A_RAFI",
            "Rafi",
            "Stand here. It’s the last place you can see both landings.",
            DialogueTrigger::OnBeatStart("M37A".into()),
            "Cable landing",
            None,
        ),
        line(
            "M37B_LEV",
            "Lev",
            "Car’s slipping!",
            DialogueTrigger::OnBeatStart("M37B".into()),
            "Cable landing",
            None,
        ),
        line(
            "M37B_RAFI",
            "Rafi",
            "Catch the return. Let the water spill.",
            DialogueTrigger::OnBeatStart("M37B".into()),
            "Cable landing",
            None,
        ),
        line(
            "M37C_ANA",
            "Ana",
            "Even if the car holds, I want a way down.",
            DialogueTrigger::OnBeatStart("M37C".into()),
            "Cable landing",
            None,
        ),
        line(
            "M37D_RAFI",
            "Rafi",
            "The sandbags are satisfied. Let’s see the papers.",
            DialogueTrigger::OnBeatStart("M37D".into()),
            "Crest house",
            None,
        ),
        line(
            "M38A_RAFI",
            "Rafi",
            "I can sign a test sheet for sandbags. People take three signatures.",
            DialogueTrigger::OnBeatStart("M38A".into()),
            "Crest house",
            None,
        ),
        line(
            "M38B_DENI",
            "Deni",
            "Public line’s painted white. Service line’s the one somebody tried to paint white.",
            DialogueTrigger::OnBeatStart("M38B".into()),
            "Penstock stairs",
            None,
        ),
        line(
            "M38C_BO",
            "Bo",
            "Coach ready.",
            DialogueTrigger::OnBeatStart("M38C".into()),
            "Penstock stairs",
            None,
        ),
        line(
            "M38C_ANA",
            "Ana",
            "Three eights standing by.",
            DialogueTrigger::OnBeatStart("M38C".into()),
            "Penstock stairs",
            None,
        ),
        line(
            "M38C_INEZ",
            "Inez",
            "Clinic listening.",
            DialogueTrigger::OnBeatStart("M38C".into()),
            "Penstock stairs",
            None,
        ),
        line(
            "M38D_INEZ",
            "Inez",
            "Read it slowly. We can still walk back out of here.",
            DialogueTrigger::OnBeatStart("M38D".into()),
            "Master relay",
            None,
        ),
        line(
            "M38D_LEV",
            "Lev",
            "Save me a place at this table.",
            DialogueTrigger::OnBeatStart("M38D".into()),
            "Master relay",
            None,
        ),
        line(
            "M39A_PA",
            "PA, Lev",
            "Clear the square. Proceed to the marked doors.",
            DialogueTrigger::OnBeatStart("M39A".into()),
            "Master relay",
            None,
        ),
        line(
            "M39A_LEV",
            "Lev",
            "There’s a breath before ‘clear.’ That’s where I’ll stop it.",
            DialogueTrigger::OnBeatStart("M39A".into()),
            "Master relay",
            None,
        ),
        line(
            "M39B_DENI",
            "Deni",
            "Needle’s falling.",
            DialogueTrigger::OnBeatStart("M39B".into()),
            "Master relay",
            None,
        ),
        line(
            "M39B_LEV",
            "Lev",
            "Send the bowl call. Leave the road quiet.",
            DialogueTrigger::OnBeatStart("M39B".into()),
            "Master relay",
            None,
        ),
        line(
            "M39C_MIRA",
            "Mira",
            "Four across. Hold. Four more. Last four, move!",
            DialogueTrigger::OnBeatStart("M39C".into()),
            "Counterweight hall",
            None,
        ),
        line(
            "M39C_RAFI",
            "Rafi",
            "Shutters coming down. Take the tape with you.",
            DialogueTrigger::OnBeatStart("M39C".into()),
            "Counterweight hall",
            None,
        ),
        line(
            "M39D_LEV",
            "Lev",
            "Ana, can you hear me without the roof?",
            DialogueTrigger::OnBeatStart("M39D".into()),
            "Crest house",
            None,
        ),
        line(
            "M39D_ANA",
            "Ana",
            "I could hear you breathing.",
            DialogueTrigger::OnBeatStart("M39D".into()),
            "Crest house",
            None,
        ),
        line(
            "M39D_ANA_2",
            "Ana",
            "Listen.",
            DialogueTrigger::OnBeatStart("M39D".into()),
            "Crest house",
            Some("Two uneven taps answer from the far end of the gantry"),
        ),
        line(
            "M40A_BO",
            "Bo",
            "Chalk’s dry. Walk the whole board before you touch a card.",
            DialogueTrigger::OnBeatStart("M40A".into()),
            "Crest house",
            None,
        ),
        line(
            "M40B_LEV",
            "Lev",
            "Read back the places. Then I’ll stamp them.",
            DialogueTrigger::OnBeatStart("M40B".into()),
            "Coach shed",
            None,
        ),
        line(
            "M40B_BO",
            "Bo",
            "All the way to forty-eight.",
            DialogueTrigger::OnBeatStart("M40B".into()),
            "Coach shed",
            None,
        ),
        line(
            "M40C_ANA",
            "Ana",
            "Do the last job yourself, Lev. You’ll want to remember what it weighed.",
            DialogueTrigger::OnBeatStart("M40C".into()),
            "Coach shed",
            None,
        ),
        line(
            "M40D_INEZ",
            "Inez",
            "There’s your hook.",
            DialogueTrigger::OnBeatStart("M40D".into()),
            "West Road clinic",
            None,
        ),
        line(
            "M40D_LEV",
            "Lev",
            "I thought you’d thrown that cup away.",
            DialogueTrigger::OnBeatStart("M40D".into()),
            "West Road clinic",
            None,
        ),
        line(
            "M40D_INEZ_2",
            "Inez",
            "I was keeping it for whoever answered.",
            DialogueTrigger::OnBeatStart("M40D".into()),
            "West Road clinic",
            Some("Undamaged rim faces camera; sliver stays quiet with auto-gestures disabled"),
        ),
    ]
}

/// Returns true if `n` belongs to Phase 10 (`M37`..=`M40`).
pub const fn is_phase10_mission(n: u8) -> bool {
    n >= 37 && n <= 40
}

/// Ensures `FragmentId` import is used cleanly for downstream documentation parity.
pub const fn final_fragment_count() -> u8 {
    FragmentId::MAX
}

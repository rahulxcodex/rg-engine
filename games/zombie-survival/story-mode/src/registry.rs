//! Single registry of stable Second Bell campaign IDs, decision flags,
//! certificates, side-story outcomes, and district favor.
//!
//! All campaign phase modules (phase1..phase10) and atlas modules share these
//! identifiers so save files, dialogue lines, objectives, and tests never drift.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Stable mission identifier (`M01`–`M40`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct MissionId(u8);

impl MissionId {
    /// Minimum valid mission number.
    pub const MIN: u8 = 1;
    /// Maximum valid mission number.
    pub const MAX: u8 = 40;

    /// Constructs a validated `MissionId` in `1..=40`.
    pub const fn new(n: u8) -> Option<Self> {
        if n >= Self::MIN && n <= Self::MAX {
            Some(Self(n))
        } else {
            None
        }
    }

    /// Parses `"M01"`..`"M40"` (case-insensitive prefix, 1 or 2 digits).
    pub fn parse(code: &str) -> Option<Self> {
        let rest = code.strip_prefix('M').or_else(|| code.strip_prefix('m'))?;
        let n: u8 = rest.parse().ok()?;
        Self::new(n)
    }

    /// Numeric index `1..=40`.
    pub const fn number(self) -> u8 {
        self.0
    }

    /// Canonical two-digit code (`"M01"`..`"M40"`).
    pub fn code(self) -> String {
        format!("M{:02}", self.0)
    }

    /// Owning development phase (`1..=10`; 4 missions per phase).
    pub const fn phase(self) -> u8 {
        (self.0 - 1) / 4 + 1
    }

    /// Owning original act (`1..=5`; 2 phases / 8 missions per act).
    pub const fn act(self) -> u8 {
        (self.0 - 1) / 8 + 1
    }

    /// Returns true if this mission awards a training mark (even missions M02..=M24).
    pub const fn awards_training_mark(self) -> bool {
        self.0 <= 24 && self.0.is_multiple_of(2)
    }

    /// Iterator over all 40 missions in canonical order.
    pub fn all() -> impl Iterator<Item = Self> {
        (Self::MIN..=Self::MAX).map(Self)
    }

    /// Iterator over the 4 missions belonging to `phase` (`1..=10`).
    pub fn in_phase(phase: u8) -> impl Iterator<Item = Self> {
        let start = if (1..=10).contains(&phase) {
            (phase - 1) * 4 + 1
        } else {
            Self::MAX + 1
        };
        let end = (start + 3).min(Self::MAX);
        (start..=end).map(Self)
    }
}

/// Stable side-story identifier (`S01`–`S24`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SideStoryId(u8);

impl SideStoryId {
    /// Minimum valid side-story number.
    pub const MIN: u8 = 1;
    /// Maximum valid side-story number.
    pub const MAX: u8 = 24;

    /// Constructs a validated `SideStoryId` in `1..=24`.
    pub const fn new(n: u8) -> Option<Self> {
        if n >= Self::MIN && n <= Self::MAX {
            Some(Self(n))
        } else {
            None
        }
    }

    /// Parses `"S01"`..`"S24"`.
    pub fn parse(code: &str) -> Option<Self> {
        let rest = code.strip_prefix('S').or_else(|| code.strip_prefix('s'))?;
        let n: u8 = rest.parse().ok()?;
        Self::new(n)
    }

    /// Numeric index `1..=24`.
    pub const fn number(self) -> u8 {
        self.0
    }

    /// Canonical code (`"S01"`..`"S24"`).
    pub fn code(self) -> String {
        format!("S{:02}", self.0)
    }

    /// Mission after which this side story first opens (per `Side-stories.csv`).
    pub const fn opens_after(self) -> MissionId {
        let m = match self.0 {
            1 => 1,
            2 => 2,
            3 => 3,
            4 => 4,
            5 => 6,
            6 => 7,
            7 => 9,
            8 => 10,
            9 | 10 => 13,
            11 | 12 => 14,
            13 => 15,
            14 => 16,
            15 => 17,
            16 => 18,
            17 | 18 => 20,
            19 => 21,
            20 => 22,
            21 => 23,
            22 => 24,
            23 => 25,
            24 => 26,
            _ => 1,
        };
        MissionId(m)
    }

    /// Main mission beat that checks this side story's outcome (per `Side-stories.csv`).
    pub const fn target_beat_mission(self) -> MissionId {
        let m = match self.0 {
            1 | 2 => 33,
            3 => 31,
            4 => 15,
            5 | 6 => 32,
            7 => 12,
            8 => 36,
            9 => 28,
            10 => 27,
            11 => 29,
            12 => 30,
            13 => 16,
            14 => 30,
            15 => 20,
            16 => 34,
            17 => 36,
            18 => 34,
            19 | 20 => 35,
            21 => 36,
            22 => 37,
            23 | 24 => 39,
            _ => 40,
        };
        MissionId(m)
    }

    /// Development phase (`1..=10`) in which this side story is first offered.
    pub const fn phase(self) -> u8 {
        self.opens_after().phase()
    }

    /// Certificate granted by Choice A of this side story, if any.
    pub const fn certificate_on_choice_a(self) -> Option<Certificate> {
        match self.0 {
            5 | 16 => Some(Certificate::Brake),
            8 | 14 => Some(Certificate::Witness),
            9 | 19 => Some(Certificate::Line),
            _ => None,
        }
    }

    /// Iterator over all 24 side stories.
    pub fn all() -> impl Iterator<Item = Self> {
        (Self::MIN..=Self::MAX).map(Self)
    }
}

/// Stable meteorite fragment identifier (`R01`–`R09`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct FragmentId(u8);

impl FragmentId {
    /// Minimum valid fragment index.
    pub const MIN: u8 = 1;
    /// Maximum valid fragment index.
    pub const MAX: u8 = 9;

    /// Constructs a validated `FragmentId` in `1..=9`.
    pub const fn new(n: u8) -> Option<Self> {
        if n >= Self::MIN && n <= Self::MAX {
            Some(Self(n))
        } else {
            None
        }
    }

    /// Parses `"R01"`..`"R09"`.
    pub fn parse(code: &str) -> Option<Self> {
        let rest = code.strip_prefix('R').or_else(|| code.strip_prefix('r'))?;
        let n: u8 = rest.parse().ok()?;
        Self::new(n)
    }

    /// Numeric index `1..=9` (matches `Progress.sites` IDs in `build.rs`).
    pub const fn index(self) -> u8 {
        self.0
    }

    /// Canonical code (`"R01"`..`"R09"`).
    pub fn code(self) -> String {
        format!("R{:02}", self.0)
    }

    /// First lead mission where this fragment is pointed to (from `systems::fragments`).
    pub fn first_lead_mission(self) -> MissionId {
        let m = crate::systems::fragments::FRAGMENT_SITES
            .get((self.0 - 1) as usize)
            .map_or(1, |s| s.first_lead_mission);
        MissionId::new(m).unwrap_or(MissionId(1))
    }

    /// Iterator over all 9 fragments.
    pub fn all() -> impl Iterator<Item = Self> {
        (Self::MIN..=Self::MAX).map(Self)
    }
}

/// Stable boss encounter identifier (`B01`–`B10`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct BossId(u8);

impl BossId {
    /// Constructs a validated `BossId` in `1..=10`.
    pub const fn new(n: u8) -> Option<Self> {
        if n >= 1 && n <= 10 {
            Some(Self(n))
        } else {
            None
        }
    }

    /// Parses `"B01"`..`"B10"`.
    pub fn parse(code: &str) -> Option<Self> {
        let rest = code.strip_prefix('B').or_else(|| code.strip_prefix('b'))?;
        let n: u8 = rest.parse().ok()?;
        Self::new(n)
    }

    /// Numeric index `1..=10`.
    pub const fn number(self) -> u8 {
        self.0
    }

    /// Canonical code (`"B01"`..`"B10"`).
    pub fn code(self) -> String {
        format!("B{:02}", self.0)
    }

    /// Main mission hosting this boss, if it is a critical-path boss.
    pub const fn main_mission(self) -> Option<MissionId> {
        match self.0 {
            1 => MissionId::new(8),
            2 => MissionId::new(12),
            3 => MissionId::new(16),
            4 => MissionId::new(20),
            5 => MissionId::new(24),
            6 => MissionId::new(28),
            7 => MissionId::new(32),
            8 => MissionId::new(39),
            _ => None,
        }
    }

    /// Side story hosting this boss, if it is an optional boss (`B09`/`S15`, `B10`/`S08`).
    pub const fn side_story(self) -> Option<SideStoryId> {
        match self.0 {
            9 => SideStoryId::new(15),
            10 => SideStoryId::new(8),
            _ => None,
        }
    }

    /// Phase (`1..=10`) containing this boss.
    pub const fn phase(self) -> u8 {
        if let Some(m) = self.main_mission() {
            m.phase()
        } else if let Some(s) = self.side_story() {
            s.phase()
        } else {
            1
        }
    }

    /// Iterator over all 10 bosses.
    pub fn all() -> impl Iterator<Item = Self> {
        (1..=10).map(Self)
    }
}

/// Persistent critical-path decision flags kept across the valley.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum DecisionFlag {
    /// M04: A = Clinic lights, B = Market refrigeration.
    Power,
    /// M16: A = Publish names, B = Seal names.
    Names,
    /// M22: A = Admit the cut publicly, B = Private copy with Saye.
    Voice,
    /// M27: A = Hand brake, B = Powered switch.
    Crew,
    /// M29: A = Give the tag, B = Keep as evidence.
    Tag,
    /// M30: A = Keep Saye under observation, B = Hand seal to council.
    Chair,
    /// M34: A = Nara steward, B = Inez steward.
    Steward,
    /// M36: A = Experienced scouts lead, B = Healthy volunteers rear.
    Scout,
}

impl DecisionFlag {
    /// All 8 persistent decision flags in campaign order.
    pub const ALL: [Self; 8] = [
        Self::Power,
        Self::Names,
        Self::Voice,
        Self::Crew,
        Self::Tag,
        Self::Chair,
        Self::Steward,
        Self::Scout,
    ];

    /// Canonical flag name matching `Second-Bell-Campaign.md`.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Power => "POWER",
            Self::Names => "NAMES",
            Self::Voice => "VOICE",
            Self::Crew => "CREW",
            Self::Tag => "TAG",
            Self::Chair => "CHAIR",
            Self::Steward => "STEWARD",
            Self::Scout => "SCOUT",
        }
    }

    /// Mission where this decision is recorded.
    pub const fn mission(self) -> MissionId {
        match self {
            Self::Power => MissionId(4),
            Self::Names => MissionId(16),
            Self::Voice => MissionId(22),
            Self::Crew => MissionId(27),
            Self::Tag => MissionId(29),
            Self::Chair => MissionId(30),
            Self::Steward => MissionId(34),
            Self::Scout => MissionId(36),
        }
    }

    /// Parses canonical flag string.
    pub fn parse(code: &str) -> Option<Self> {
        match code.to_ascii_uppercase().as_str() {
            "POWER" => Some(Self::Power),
            "NAMES" => Some(Self::Names),
            "VOICE" => Some(Self::Voice),
            "CREW" => Some(Self::Crew),
            "TAG" => Some(Self::Tag),
            "CHAIR" => Some(Self::Chair),
            "STEWARD" => Some(Self::Steward),
            "SCOUT" => Some(Self::Scout),
            _ => None,
        }
    }
}

/// Choice branch selected for a [`DecisionFlag`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DecisionBranch {
    /// Branch A (first option in `Second-Bell-Campaign.md`).
    A,
    /// Branch B (second option in `Second-Bell-Campaign.md`).
    B,
}

/// Independent cable-departure certificates (`LINE`, `BRAKE`, `WITNESS`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Certificate {
    /// Earned from `S09` (A) or `S19` (A).
    Line,
    /// Earned from `S05` (A) or `S16` (A).
    Brake,
    /// Earned from `S08` (A) or `S14` (A).
    Witness,
}

impl Certificate {
    /// All three certificates required for the cable departure.
    pub const ALL: [Self; 3] = [Self::Line, Self::Brake, Self::Witness];

    /// Canonical flag code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Line => "LINE",
            Self::Brake => "BRAKE",
            Self::Witness => "WITNESS",
        }
    }
}

/// Persistent resolution status of a side story (`S01`–`S24`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SideOutcome {
    /// Not yet offered or started.
    #[default]
    Unstarted,
    /// Player deferred via common defer lines; remains resumable.
    Deferred,
    /// Completed with Choice A before its target main beat.
    ChoiceA,
    /// Completed with Choice B before its target main beat.
    ChoiceB,
    /// Target main beat passed without completing the side story.
    Skipped,
    /// Completed after its target main beat (late turn-in: certificate + kit at M38).
    LateTurnIn(DecisionBranch),
}

impl SideOutcome {
    /// True if the side story was resolved with Choice A (timely or late).
    pub const fn is_choice_a(self) -> bool {
        matches!(self, Self::ChoiceA | Self::LateTurnIn(DecisionBranch::A))
    }

    /// True if the side story has reached a final resolved state.
    pub const fn is_resolved(self) -> bool {
        matches!(
            self,
            Self::ChoiceA | Self::ChoiceB | Self::Skipped | Self::LateTurnIn(_)
        )
    }
}

/// Valley faction/district Favor groups from `Second-Bell-Campaign.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum FavorFaction {
    /// Clinic (cares about steady power and patient care).
    Clinic,
    /// Rail crews (care about order and safety).
    Rail,
    /// Ridge workers (care about recognition).
    Ridge,
    /// Dock (cares about independent control).
    Dock,
}

/// Storm board progression driven solely by story commitments.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StormStage {
    /// Initial state (Act 1).
    #[default]
    Dry,
    /// After M08.
    Rising,
    /// After M24.
    SpillWarning,
}

/// Complete serializable campaign flag & outcome ledger.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CampaignFlags {
    /// Persistent critical-path decisions (`POWER`, `NAMES`, ...).
    pub decisions: BTreeMap<DecisionFlag, DecisionBranch>,
    /// Persistent side-story outcomes (`S01`–`S24`).
    pub side_outcomes: BTreeMap<SideStoryId, SideOutcome>,
    /// Earned independent cable certificates (`LINE`, `BRAKE`, `WITNESS`).
    pub certificates: BTreeSet<Certificate>,
    /// Trade tickets awarded by duplicate certificate turns (10 each, never double capacity).
    pub duplicate_cert_tickets: u32,
    /// Favor count per faction.
    pub favor: BTreeMap<FavorFaction, u8>,
    /// Private items currently taken without permission (freezes district perk until returned/repaid).
    pub private_item_holds: BTreeSet<String>,
    /// Current storm board state.
    pub storm: StormStage,
    /// Set once M38 departure commitment locks the branch.
    pub departure_committed: bool,
}

impl CampaignFlags {
    /// Trade tickets awarded for a duplicate certificate choice.
    pub const DUPLICATE_CERT_TICKETS: u32 = 10;

    /// Records a critical-path decision branch.
    pub fn set_decision(&mut self, flag: DecisionFlag, branch: DecisionBranch) {
        self.decisions.insert(flag, branch);
    }

    /// Reads a recorded critical-path decision branch.
    pub fn decision(&self, flag: DecisionFlag) -> Option<DecisionBranch> {
        self.decisions.get(&flag).copied()
    }

    /// Records a side-story outcome.
    ///
    /// If the outcome grants a certificate (`LINE`, `BRAKE`, or `WITNESS`) and that
    /// certificate is already held, awards [`Self::DUPLICATE_CERT_TICKETS`] instead of
    /// doubling capacity. Never overwrites an already-resolved side story.
    pub fn record_side_outcome(&mut self, id: SideStoryId, outcome: SideOutcome) -> bool {
        if self.departure_committed
            || self
                .side_outcomes
                .get(&id)
                .is_some_and(|existing| existing.is_resolved())
        {
            return false;
        }
        self.side_outcomes.insert(id, outcome);
        if outcome.is_choice_a()
            && let Some(cert) = id.certificate_on_choice_a()
            && !self.certificates.insert(cert)
        {
            self.duplicate_cert_tickets = self
                .duplicate_cert_tickets
                .saturating_add(Self::DUPLICATE_CERT_TICKETS);
        }
        true
    }

    /// Returns the stored outcome for `id`, defaulting to [`SideOutcome::Unstarted`].
    pub fn side_outcome(&self, id: SideStoryId) -> SideOutcome {
        self.side_outcomes.get(&id).copied().unwrap_or_default()
    }

    /// True when all three independent certificates (`LINE`, `BRAKE`, `WITNESS`) are held.
    pub fn cable_departure_unlocked(&self) -> bool {
        Certificate::ALL
            .iter()
            .all(|cert| self.certificates.contains(cert))
    }

    /// Returns whichever cable certificates have not yet been earned.
    pub fn missing_certificates(&self) -> Vec<Certificate> {
        Certificate::ALL
            .iter()
            .copied()
            .filter(|cert| !self.certificates.contains(cert))
            .collect()
    }

    /// Adds Favor points to `faction` (saturating).
    pub fn add_favor(&mut self, faction: FavorFaction, amount: u8) {
        let entry = self.favor.entry(faction).or_insert(0);
        *entry = entry.saturating_add(amount);
    }

    /// Returns current Favor level for `faction`.
    pub fn favor_of(&self, faction: FavorFaction) -> u8 {
        self.favor.get(&faction).copied().unwrap_or(0)
    }

    /// True if taking a marked private item is currently freezing district perks.
    pub fn has_private_item_hold(&self) -> bool {
        !self.private_item_holds.is_empty()
    }

    /// Records a taken private item.
    pub fn hold_private_item(&mut self, item_id: impl Into<String>) {
        self.private_item_holds.insert(item_id.into());
    }

    /// Clears a private item hold after return or repayment.
    pub fn resolve_private_item(&mut self, item_id: &str) -> bool {
        self.private_item_holds.remove(item_id)
    }
}

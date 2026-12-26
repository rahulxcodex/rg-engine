//! Deterministic campaign test fixtures starting after any prior phase (`0..=9`).
//!
//! Phase agents use [`fixture_after_phase`] to test their missions in isolation
//! without replaying earlier phases.

use crate::registry::{
    CampaignFlags, DecisionBranch, DecisionFlag, FavorFaction, FragmentId, MissionId, SideOutcome,
    SideStoryId, StormStage,
};
use crate::save::{CampaignSaveData, SAVE_SCHEMA_V2};
use crate::systems::ValleyWorldState;
use crate::{Id, Room};

/// Options controlling how a prior-phase fixture is populated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixtureOptions {
    /// If true, complete all side stories opened in phases `<= after_phase` using Choice A.
    pub include_side_stories: bool,
    /// If true, discover all meteorite fragments whose first lead mission is in phases `<= after_phase`.
    pub include_fragments: bool,
    /// Branch used for critical-path decisions recorded in prior phases.
    pub default_branch: DecisionBranch,
}

impl Default for FixtureOptions {
    fn default() -> Self {
        Self {
            include_side_stories: false,
            include_fragments: true,
            default_branch: DecisionBranch::A,
        }
    }
}

/// Complete deterministic snapshot representing the state immediately after completing `after_phase`.
pub struct CampaignFixture {
    /// Highest completed phase (`0` = fresh campaign, `1..=9` = phases 1..=N completed).
    pub after_phase: u8,
    /// Ready `Room` with matching missions, fragments, and training marks.
    pub room: Room,
    /// Campaign flags matching `after_phase`.
    pub flags: CampaignFlags,
    /// Serialized valley world state (Phase 2/3 atlas).
    pub valley: ValleyWorldState,
}

/// Builds a deterministic campaign fixture with all missions in phases `1..=after_phase`
/// completed. Supports any `after_phase` in `0..=9`.
pub fn fixture_after_phase(slot: Id, after_phase: u8, opts: FixtureOptions) -> CampaignFixture {
    let clamped = after_phase.min(9);
    let mut room = Room::new(slot);
    let mut flags = CampaignFlags::default();
    let valley = ValleyWorldState::new();

    if clamped == 0 {
        return CampaignFixture {
            after_phase: 0,
            room,
            flags,
            valley,
        };
    }

    // Complete all critical-path missions through `clamped`.
    let max_mission = clamped * 4;
    for m in 1..=max_mission {
        room.complete(m.into());
    }

    // Discover fragments whose lead mission falls within completed phases.
    if opts.include_fragments {
        // R01 is always discovered by M01 completion above.
        for frag in FragmentId::all() {
            if frag.first_lead_mission().number() <= max_mission {
                room.discover(frag.index().into());
            }
        }
    }

    // Record persistent decisions made in completed phases.
    for flag in DecisionFlag::ALL {
        if flag.mission().number() <= max_mission {
            flags.set_decision(flag, opts.default_branch);
        }
    }

    // Update storm board milestones.
    if max_mission >= 24 {
        flags.storm = StormStage::SpillWarning;
    } else if max_mission >= 8 {
        flags.storm = StormStage::Rising;
    }

    // Side stories opened in completed phases.
    if opts.include_side_stories {
        for side in SideStoryId::all() {
            if side.opens_after().number() <= max_mission {
                flags.record_side_outcome(side, SideOutcome::ChoiceA);
            }
        }
        if clamped >= 1 {
            flags.add_favor(FavorFaction::Clinic, 1);
        }
        if clamped >= 2 {
            flags.add_favor(FavorFaction::Rail, 1);
        }
        if clamped >= 3 {
            flags.add_favor(FavorFaction::Dock, 1);
        }
        if clamped >= 5 {
            flags.add_favor(FavorFaction::Ridge, 1);
        }
    }

    CampaignFixture {
        after_phase: clamped,
        room,
        flags,
        valley,
    }
}

impl CampaignFixture {
    /// Returns the first mission belonging to the next phase (`after_phase + 1`).
    pub const fn next_mission(&self) -> MissionId {
        let next = self.after_phase * 4 + 1;
        match MissionId::new(next) {
            Some(m) => m,
            None => match MissionId::new(40) {
                Some(m) => m,
                None => unreachable!(),
            },
        }
    }

    /// Exports this fixture as valid [`SAVE_SCHEMA_V2`] bytes.
    pub fn to_save_v2_bytes(&mut self) -> Result<Vec<u8>, crate::Failure> {
        let _ = SAVE_SCHEMA_V2;
        let data = CampaignSaveData {
            flags: self.flags.clone(),
            valley_schema: Some(self.valley.schema),
            ..CampaignSaveData::default()
        };
        self.room
            .checkpoint_v2(false, data, Some(self.valley.clone()))
    }
}

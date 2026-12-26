//! Five wildlife actors (no hunting requirement; never steal interaction prompts or spawn in active cues).

use crate::valley::{AnchorId, DistrictId::*};
use serde::{Deserialize, Serialize};

/// Specification for one of the five valley wildlife actors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WildlifeSpec {
    pub actor_id: &'static str,
    pub placement: &'static str,
    pub anchor: AnchorId,
    pub behavior: &'static str,
    pub special_rule: &'static str,
    pub can_steal_prompt: bool,
    pub can_spawn_in_active_cue: bool,
}

/// All five wildlife actors in Phase 3.
pub const WILDLIFE: [WildlifeSpec; 5] = [
    WildlifeSpec {
        actor_id: "RescueDog_E1",
        placement: "Empty harness at E1, distant bark above E3, live dog on upper return trail",
        anchor: AnchorId::new(E, 1),
        behavior: "Head tilt and sit beside Kim after S15",
        special_rule: "Independent from infected B09",
        can_steal_prompt: false,
        can_spawn_in_active_cue: false,
    },
    WildlifeSpec {
        actor_id: "ValleyDeer_B04",
        placement: "Pair on B4 tree line",
        anchor: AnchorId::new(B, 4),
        behavior: "One looks up, both break uphill on horn; hind animal has pale ear tip",
        special_rule: "Clear route before M35",
        can_steal_prompt: false,
        can_spawn_in_active_cue: false,
    },
    WildlifeSpec {
        actor_id: "CarrionCrow",
        placement: "Three perches on K2 coach, H1 lamp, and F4 cornice",
        anchor: AnchorId::new(K, 2),
        behavior: "Lift away from noise in staggered order",
        special_rule: "Never answer the cup rhythm",
        can_steal_prompt: false,
        can_spawn_in_active_cue: false,
    },
    WildlifeSpec {
        actor_id: "RiverEel_L4",
        placement: "Exposed rack at L4 lock wall",
        anchor: AnchorId::new(L, 4),
        behavior: "Thread exposed rack at high water, dart under shelf as tide falls",
        special_rule: "Hide in deep pool at low stage",
        can_steal_prompt: false,
        can_spawn_in_active_cue: false,
    },
    WildlifeSpec {
        actor_id: "RiverTrout",
        placement: "Three staggered loops at C1",
        anchor: AnchorId::new(C, 1),
        behavior: "Face inlet and dart away from skiff",
        special_rule: "Cull near dry edge; no fish in drained pool",
        can_steal_prompt: false,
        can_spawn_in_active_cue: false,
    },
];

/// Dynamic wildlife state tracking story-coupled conditions.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WildlifeState {
    pub s15_completed: bool,
    pub m35_started: bool,
    pub c3_pool_drained: bool,
}

impl WildlifeState {
    /// True if spawning a wildlife actor is permitted right now.
    pub fn may_spawn(&self, active_cue: bool) -> bool {
        !active_cue
    }

    /// True if fish should be visible in C3 hotel pool (never when drained).
    pub fn trout_in_pool(&self) -> bool {
        !self.c3_pool_drained
    }

    /// True if `RescueDog_E1` sits beside Kim.
    pub fn dog_with_kim(&self) -> bool {
        self.s15_completed
    }

    /// True if `ValleyDeer_B04` should clear the B4 route.
    pub fn deer_cleared_route(&self) -> bool {
        self.m35_started
    }
}

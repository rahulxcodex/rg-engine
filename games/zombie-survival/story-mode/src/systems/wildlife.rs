//! Five wildlife actors (no hunting requirement; never steal interaction prompts or spawn in active cues).

use crate::systems::water_weather::WaterWeatherState;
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

/// Three authored perches for `CarrionCrow`.
pub const CROW_PERCHES: [AnchorId; 3] = [
    AnchorId::new(K, 2),
    AnchorId::new(H, 1),
    AnchorId::new(F, 4),
];

/// Narrative presence stage for `RescueDog_E1` (independent from infected B09).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RescueDogStage {
    EmptyHarnessAtE1,
    DistantBarkAboveE3,
    LiveDogWithKim,
}

/// Tide-coupled visibility stage for `RiverEel_L4`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EelStage {
    ThreadingExposedRack,
    HiddenInDeepPool,
}

/// Dynamic wildlife state tracking story-coupled and world-coupled conditions.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WildlifeState {
    pub s15_completed: bool,
    pub m35_started: bool,
    pub c3_pool_drained: bool,
    #[serde(default)]
    pub l_tide_low: bool,
    #[serde(default)]
    pub deer_spooked_uphill: bool,
    /// Number of crows currently airborne after non-cup noise (0..=3, staggered).
    #[serde(default)]
    pub crows_airborne: u8,
    #[serde(default)]
    pub trout_darting: bool,
    #[serde(default)]
    pub dog_heard_at_e3: bool,
}

impl WildlifeState {
    /// Synchronizes wildlife state with live water/tide state.
    pub fn sync_water(&mut self, water: &WaterWeatherState) {
        self.c3_pool_drained = water.c3_pool_drained;
        self.l_tide_low = water.l_tide_low_m11;
    }

    /// True if spawning a wildlife actor is permitted right now.
    pub fn may_spawn(&self, active_cue: bool) -> bool {
        !active_cue
    }

    /// True if fish should be visible in C3 hotel pool (never when drained).
    pub fn trout_in_pool(&self) -> bool {
        !self.c3_pool_drained
    }

    /// Active staggered trout loops at C1 (3 when filled, 0 in a drained pool).
    pub fn trout_active_loops(&self) -> u8 {
        if self.c3_pool_drained { 0 } else { 3 }
    }

    /// True if `RescueDog_E1` sits beside Kim.
    pub fn dog_with_kim(&self) -> bool {
        self.s15_completed
    }

    /// Current `RescueDog_E1` stage.
    pub fn rescue_dog_stage(&self) -> RescueDogStage {
        if self.s15_completed {
            RescueDogStage::LiveDogWithKim
        } else if self.dog_heard_at_e3 {
            RescueDogStage::DistantBarkAboveE3
        } else {
            RescueDogStage::EmptyHarnessAtE1
        }
    }

    /// Current `RiverEel_L4` stage coupled to L4 tide level.
    pub fn eel_stage(&self) -> EelStage {
        if self.l_tide_low {
            EelStage::HiddenInDeepPool
        } else {
            EelStage::ThreadingExposedRack
        }
    }

    /// True if `ValleyDeer_B04` should clear the B4 route.
    pub fn deer_cleared_route(&self) -> bool {
        self.m35_started || self.deer_spooked_uphill
    }

    /// Sounding a horn spooks the B4 deer pair uphill.
    pub fn react_to_horn(&mut self) {
        self.deer_spooked_uphill = true;
    }

    /// Noise lifts crows in staggered order (1 -> 2 -> 3).
    /// Crows **never** answer the cup rhythm (`is_cup_rhythm == true`).
    pub fn react_to_noise(&mut self, is_cup_rhythm: bool) -> u8 {
        if is_cup_rhythm {
            return self.crows_airborne;
        }
        if self.crows_airborne < 3 {
            self.crows_airborne += 1;
        }
        self.crows_airborne
    }

    /// Resettles crows onto their K2/H1/F4 perches.
    pub fn settle_crows(&mut self) {
        self.crows_airborne = 0;
    }

    /// Approaching C1 in a skiff causes trout to dart away.
    pub fn react_to_skiff(&mut self, near_c1: bool) {
        self.trout_darting = near_c1 && !self.c3_pool_drained;
    }
}

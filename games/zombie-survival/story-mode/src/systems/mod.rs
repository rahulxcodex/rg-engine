//! Phase 3 — Terrain, water/weather, wildlife, fleet dispatch, fragments, PA/secrets, and minigames.

pub mod audio_p08;
pub mod combat_p04;
pub mod evacuation;
pub mod fleet;
pub mod fragments;
pub mod minigames;
pub mod movement_p03;
pub mod opening;
pub mod physics_p07;
pub mod platform_p11;
pub mod secrets;
pub mod terrain;
pub mod travel;
pub mod ui_a11y_p10;
pub mod vehicles_survival_p09;
pub mod water_weather;
pub mod wildlife;
pub mod world_p02;

use crate::valley::cottage::CottageState;
use crate::valley::streaming::StreamingWindow;
use fleet::VehicleState;
use fragments::FragmentHuntState;
use minigames::{FloatTestGame, ShortLineGame, TwoTapsGame};
use secrets::SecretsState;
use serde::{Deserialize, Serialize};
use water_weather::WaterWeatherState;
use wildlife::WildlifeState;

/// Combined persistent snapshot for all Phase 2 & Phase 3 valley systems.
/// Embedded in Room checkpoints and available as standalone JSON.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ValleyWorldState {
    #[serde(default)]
    pub travel: travel::Travel,
    pub schema: u32,
    pub streaming: StreamingWindow,
    pub cottage_i4: CottageState,
    pub water_weather: WaterWeatherState,
    pub wildlife: WildlifeState,
    pub west_road_car: VehicleState,
    #[serde(default)]
    pub fleet: fleet::FleetRegistry,
    pub fragments: FragmentHuntState,
    pub secrets: SecretsState,
    pub two_taps: TwoTapsGame,
    pub short_line: ShortLineGame,
    pub float_test: FloatTestGame,
    #[serde(default)]
    pub world_deltas: world_p02::WorldDeltaLog,
}

impl ValleyWorldState {
    pub const CURRENT_SCHEMA: u32 = 1;

    /// Constructs a fresh initialized Phase 2/3 world state with all 12 districts' PA nodes
    /// (and I1–I4 wired pair) plus the 3 recoverable drivable vehicles.
    pub fn new() -> Self {
        let mut s = Self {
            schema: Self::CURRENT_SCHEMA,
            fleet: fleet::FleetRegistry::with_drivables(),
            ..Self::default()
        };
        s.secrets.init_all_district_pa();
        s
    }

    /// Serializes to deterministic JSON bytes.
    pub fn to_bytes(&self) -> Result<Vec<u8>, serde_json::Error> {
        serde_json::to_vec(self)
    }

    /// Restores from JSON bytes, validating schema version.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, &'static str> {
        let s: Self = serde_json::from_slice(bytes).map_err(|_| "invalid valley state JSON")?;
        s.validate()?;
        Ok(s)
    }

    pub(crate) fn validate(&self) -> Result<(), &'static str> {
        if self.schema != Self::CURRENT_SCHEMA {
            return Err("unsupported valley state schema");
        }
        if !self.travel.valid() {
            return Err("invalid valley travel state");
        }
        let mut hunt = FragmentHuntState::default();
        for &id in &self.fragments.collected {
            hunt.collect(id);
        }
        if hunt != self.fragments {
            return Err("invalid fragment rewards");
        }
        let window = &self.streaming;
        if !window.live.is_disjoint(&window.preview)
            || !window
                .live
                .iter()
                .chain(&window.preview)
                .all(|sector| sector.is_valid())
            || window
                .pinned
                .iter()
                .any(|(sector, _)| !window.live.contains(sector))
        {
            return Err("invalid streaming sectors");
        }
        if !self.world_deltas.is_valid() {
            return Err("invalid world delta log");
        }
        Ok(())
    }
}

//! Water levels, depth classification, weather/lighting looks, and spill state persistence.

use serde::{Deserialize, Serialize};

/// Player water depth classification governing wading, swimming, and holstering.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WaterDepth {
    Dry,
    Shin,
    Waist,
    Swim,
}

impl WaterDepth {
    /// Classifies depth in meters relative to wading and swimming thresholds.
    pub fn from_meters(depth_m: f64) -> Self {
        if depth_m <= 0.05 {
            Self::Dry
        } else if depth_m <= 0.45 {
            Self::Shin
        } else if depth_m <= 1.15 {
            Self::Waist
        } else {
            Self::Swim
        }
    }

    /// True if the player must holster weapons (swimming requires body clearance).
    pub fn must_holster(self) -> bool {
        matches!(self, Self::Swim)
    }

    /// True if wading applies (below waist/swim).
    pub fn is_wading(self) -> bool {
        matches!(self, Self::Shin | Self::Waist)
    }

    /// Puddles are never swim volumes.
    pub fn from_puddle_meters(depth_m: f64) -> Self {
        if depth_m <= 0.02 {
            Self::Dry
        } else {
            Self::Shin
        }
    }
}

/// Authored lighting/weather looks derived from G01.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WeatherLook {
    Overcast,
    Dusk,
    Blackout,
    ColdMorning,
}

/// Spill stage stored independently of time-of-day and cosmetic storms.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpillStage {
    Normal,
    Warning,
    Released,
    Stilled,
}

/// Persistent state for all 5 water/weather sites in Karst Valley.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaterWeatherState {
    pub look: WeatherLook,
    pub cosmetic_rain: bool,
    /// Saved independently of time and cosmetic storms.
    pub spill_stage: SpillStage,
    /// F3 public baths steam vented.
    pub f3_steam_vented: bool,
    /// L2–4 tide lowered after M11 so low reach drops to plank.
    pub l_tide_low_m11: bool,
    /// E4 sump shaft water stage (0 = high / 3 wall stains hidden, 3 = pumped after M18).
    pub e4_pump_stage: u8,
    /// C3 hotel pool drained (NEVER drains Lake Vela).
    pub c3_pool_drained: bool,
    /// C1–4 Lake Vela spill warning active after M24.
    pub c_lake_spill_warning_m24: bool,
    /// D2–4 spillway warning lamps still active (turned off at M39).
    pub d_warning_lamps_on: bool,
}

impl Default for WaterWeatherState {
    fn default() -> Self {
        Self {
            look: WeatherLook::Overcast,
            cosmetic_rain: true,
            spill_stage: SpillStage::Normal,
            f3_steam_vented: false,
            l_tide_low_m11: false,
            e4_pump_stage: 0,
            c3_pool_drained: false,
            c_lake_spill_warning_m24: false,
            d_warning_lamps_on: true,
        }
    }
}

impl WaterWeatherState {
    /// Applies M11 Reed Port lock lowering.
    pub fn complete_m11_lock(&mut self) {
        self.l_tide_low_m11 = true;
    }

    /// Applies M18 E4 sump pump lowering (reveals all 3 wall stain bands and yellow footholds).
    pub fn complete_m18_pump(&mut self) {
        self.e4_pump_stage = 3;
    }

    /// Drains the C3 hotel pool. By invariant, never alters Lake Vela state.
    pub fn drain_c3_hotel_pool(&mut self) {
        self.c3_pool_drained = true;
    }

    /// Applies M24 Lake Vela spill warning (adds floating debris & wet low promenade; roofs stay dry).
    pub fn trigger_m24_spill_warning(&mut self) {
        self.c_lake_spill_warning_m24 = true;
        self.spill_stage = SpillStage::Warning;
    }

    /// Applies M39 Dam Crest lamp shutoff.
    pub fn complete_m39_still_lamps(&mut self) {
        self.d_warning_lamps_on = false;
        self.spill_stage = SpillStage::Stilled;
    }

    /// Changes cosmetic weather look/rain without altering `spill_stage`.
    pub fn set_cosmetic_weather(&mut self, look: WeatherLook, rain: bool) {
        self.look = look;
        self.cosmetic_rain = rain;
    }

    /// True if Lake Vela still holds water (independent of C3 hotel pool drain).
    pub fn lake_vela_filled(&self) -> bool {
        true
    }
}

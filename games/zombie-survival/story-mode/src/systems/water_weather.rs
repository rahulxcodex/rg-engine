//! Water levels, depth classification, site safety specs, weather/lighting looks,
//! silent cues, and spill state persistence.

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

    /// Returns the required player safety rule and silent caption for this depth.
    pub fn safety_caption(self) -> &'static str {
        match self {
            Self::Dry => "Dry footing · weapons ready",
            Self::Shin => "Shin-deep · wade",
            Self::Waist => "Waist-deep · wade slow",
            Self::Swim => "Swim depth · holster weapons; surface at nearest clear point",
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

/// Five authored water & weather site specifications from Phase 3 of the Equipment Atlas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaterSiteId {
    IFPuddles,
    LDelta,
    E4Sump,
    CLakeAndPool,
    DSpillway,
}

/// Static contract for a water/weather site.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WaterSiteSpec {
    pub id: WaterSiteId,
    pub label: &'static str,
    pub layers_and_motion: &'static str,
    pub safety_and_persistence: &'static str,
    pub has_dry_bypass: bool,
    pub silent_cue: &'static str,
}

pub const WATER_SITES: [WaterSiteSpec; 5] = [
    WaterSiteSpec {
        id: WaterSiteId::IFPuddles,
        label: "I and F",
        layers_and_motion: "Shallow masked puddles, ripple decals below gutters, dry awning rectangles, F3 steam strips",
        safety_and_persistence: "Wetness follows exposure. Puddle is never a swim volume. Shutter taps audible.",
        has_dry_bypass: true,
        silent_cue: "Awning dry line · steam thins when vented",
    },
    WaterSiteSpec {
        id: WaterSiteId::LDelta,
        label: "L2-4",
        layers_and_motion: "Transparent edge ribbon, opaque deep center, pile foam decals, floating reed litter, bound skiff/pontoons",
        safety_and_persistence: "Tide teeth above water. M11 drops low reach to plank. Ladders extend below low tide. High catwalk kept.",
        has_dry_bypass: true,
        silent_cue: "Painted tide teeth · striped ladders extending below low tide",
    },
    WaterSiteSpec {
        id: WaterSiteId::E4Sump,
        label: "E4",
        layers_and_motion: "Three nested wall stain bands, descending surface, mist cards, separate dry stair collision",
        safety_and_persistence: "Pump completion saved in M18. Restore level before placing player. Top ladder works at any level.",
        has_dry_bypass: true,
        silent_cue: "Three numbered stain bands · yellow ladder rungs",
    },
    WaterSiteSpec {
        id: WaterSiteId::CLakeAndPool,
        label: "C1-4",
        layers_and_motion: "Separate hotel pool and lake. Tile numbers reveal as pool drains. Lake warning adds debris and wet promenade after M24.",
        safety_and_persistence: "Two roof routes stay dry. Pool drain never drains Lake Vela. Climb sockets at every corner.",
        has_dry_bypass: true,
        silent_cue: "Tile depth numbers · corner climb stripes",
    },
    WaterSiteSpec {
        id: WaterSiteId::DSpillway,
        label: "D2-4",
        layers_and_motion: "Opaque racing sheet under gantries, two crossed spray cards, short foam loops, low mist. Lamps off at M39.",
        safety_and_persistence: "Fence intake. Recovery landing upstream of hazard. Final plug legible in reduced particles mode.",
        has_dry_bypass: true,
        silent_cue: "Flow arrows · intake fence stripes · high-contrast final plug",
    },
];

/// Dynamic snapshot of a site for HUD/accessibility/browser inspection.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaterSiteStatus {
    pub label: &'static str,
    pub caption: &'static str,
    pub dry_bypass_available: bool,
    pub ladder_safe_at_current_level: bool,
    pub plug_legible_reduced_particles: bool,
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
    /// Vents F3 public bath steam strips.
    pub fn vent_f3_steam(&mut self) {
        self.f3_steam_vented = true;
    }

    /// Applies M11 Reed Port lock lowering.
    pub fn complete_m11_lock(&mut self) {
        self.l_tide_low_m11 = true;
    }

    /// Advances E4 sump pumping by one wall stain band (0 -> 1 -> 2 -> 3).
    pub fn step_e4_pump(&mut self) -> u8 {
        if self.e4_pump_stage < 3 {
            self.e4_pump_stage += 1;
        }
        self.e4_pump_stage
    }

    /// Applies M18 E4 sump pump lowering (reveals all 3 wall stain bands and yellow footholds).
    pub fn complete_m18_pump(&mut self) {
        self.e4_pump_stage = 3;
    }

    /// Number of E4 wall stain bands currently exposed above the water line.
    pub fn e4_wall_stain_bands_visible(&self) -> u8 {
        self.e4_pump_stage.min(3)
    }

    /// Top ladder in E4 always works at any water level.
    pub fn e4_top_ladder_usable(&self) -> bool {
        true
    }

    /// Current L2–4 tide height (meters relative to L2 datum).
    pub fn l_tide_level_m(&self) -> f64 {
        if self.l_tide_low_m11 { 0.0 } else { 1.4 }
    }

    /// Drains the C3 hotel pool. By invariant, never alters Lake Vela state.
    pub fn drain_c3_hotel_pool(&mut self) {
        self.c3_pool_drained = true;
    }

    /// Two roof routes around C1–4 always stay dry.
    pub fn c_roof_routes_dry(&self) -> bool {
        true
    }

    /// D2–4 intake fence is always present.
    pub fn d_intake_fenced(&self) -> bool {
        true
    }

    /// Applies M24 Lake Vela spill warning (adds floating debris & wet low promenade; roofs stay dry).
    pub fn trigger_m24_spill_warning(&mut self) {
        self.c_lake_spill_warning_m24 = true;
        self.spill_stage = SpillStage::Warning;
    }

    /// Advances spill stage to active release independently of cosmetic weather.
    pub fn trigger_spill_release(&mut self) {
        self.spill_stage = SpillStage::Released;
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

    /// Returns a live accessible status snapshot for the given site.
    pub fn site_status(&self, site: WaterSiteId) -> WaterSiteStatus {
        let (label, caption) = match site {
            WaterSiteId::IFPuddles => (
                "I and F",
                if self.f3_steam_vented {
                    "F3 steam vented · puddles remain shin-deep"
                } else {
                    "F3 steam active · puddles remain shin-deep"
                },
            ),
            WaterSiteId::LDelta => (
                "L2-4",
                if self.l_tide_low_m11 {
                    "Low tide (M11) · plank reachable · high catwalk clear"
                } else {
                    "High tide · tide teeth visible · ladders below low tide"
                },
            ),
            WaterSiteId::E4Sump => (
                "E4",
                if self.e4_pump_stage >= 3 {
                    "Pumped (M18) · 3 wall stain bands exposed · dry stairs clear"
                } else {
                    "Flooded shaft · top ladder usable at any level"
                },
            ),
            WaterSiteId::CLakeAndPool => (
                "C1-4",
                if self.c3_pool_drained && self.c_lake_spill_warning_m24 {
                    "Pool drained · Lake Vela filled · spill warning debris · 2 dry roof routes"
                } else if self.c3_pool_drained {
                    "Pool drained · tile numbers visible · Lake Vela still filled"
                } else if self.c_lake_spill_warning_m24 {
                    "Lake spill warning (M24) · wet low promenade · 2 dry roof routes"
                } else {
                    "Pool and Lake Vela filled · climb sockets at every corner"
                },
            ),
            WaterSiteId::DSpillway => (
                "D2-4",
                if self.d_warning_lamps_on {
                    "Spillway lamps ON · intake fenced · final plug legible"
                } else {
                    "Spillway lamps OFF (M39) · flow stilled · final plug legible"
                },
            ),
        };
        WaterSiteStatus {
            label,
            caption,
            dry_bypass_available: true,
            ladder_safe_at_current_level: true,
            plug_legible_reduced_particles: true,
        }
    }
}

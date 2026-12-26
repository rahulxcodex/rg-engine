//! Phase 1 Resonance ceramic reader fittings, contact weapons/tools, weapon fittings, and wearables.

use crate::weapons::WeaponInstance;
use serde::{Deserialize, Serialize};

/// Shared physical specification for the optional Resonance ceramic reader (mm).
pub const READER_DIMS_MM: [f32; 3] = [55.0, 32.0, 8.0];
/// Duration of Rainline / Knock mark and Kiln Bell / Recoil recovery window in ticks (3 s at 60 Hz).
pub const READER_WINDOW_TICKS: u64 = 180;
/// Workshop rank required to fit the Resonance reader or handling part at a camp.
pub const WORKSHOP_CAMP_FIT_RANK: u8 = 3;

/// Optional Resonance reader enhancements mounted on the camera side in place of a handling part.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ResonanceReaderKind {
    /// Rainline R18 + Knock: copper pointer remembers last eligible metal surface for 3 s.
    RainlineKnock,
    /// Snowglass S3 + Hush: felt leaf halves walking aim bob while Hush holds.
    SnowglassHush,
    /// Kiln Bell K4 + Recoil: after stagger, first aimed recovery delay 20% shorter for 3 s.
    KilnBellRecoil,
}

impl ResonanceReaderKind {
    /// Returns the weapon ID this reader belongs to.
    pub fn weapon_id(self) -> &'static str {
        match self {
            Self::RainlineKnock => "rainline_r18",
            Self::SnowglassHush => "snowglass_s3",
            Self::KilnBellRecoil => "kiln_bell_k4",
        }
    }
}

/// Checks whether a Resonance reader can be fitted on `weapon` at the current location.
/// Requires Workshop rank 3 at camp, or a rested bench otherwise.
pub fn can_fit_resonance_reader(
    weapon: &WeaponInstance,
    kind: ResonanceReaderKind,
    at_rested_bench: bool,
    at_camp: bool,
    workshop_rank: u8,
) -> bool {
    let def = weapon.def();
    if !def.accepts_resonance_reader || def.id != kind.weapon_id() {
        return false;
    }
    at_rested_bench || (at_camp && workshop_rank >= WORKSHOP_CAMP_FIT_RANK)
}

/// Fits a Resonance reader on `weapon` (occupies the handling slot), returning any displaced
/// handling fitting ID so it can be returned to inventory instead of silently discarded.
pub fn fit_resonance_reader(
    weapon: &mut WeaponInstance,
    kind: ResonanceReaderKind,
    at_rested_bench: bool,
    at_camp: bool,
    workshop_rank: u8,
) -> Result<Option<String>, &'static str> {
    if !can_fit_resonance_reader(weapon, kind, at_rested_bench, at_camp, workshop_rank) {
        return Err("cannot fit resonance reader here or on this weapon");
    }
    let displaced = weapon.handling_fitting.take();
    weapon.resonance_reader_fitted = true;
    Ok(displaced)
}

/// Removes the Resonance reader, returning the weapon to ordinary behavior.
pub fn remove_resonance_reader(weapon: &mut WeaponInstance) {
    weapon.resonance_reader_fitted = false;
}

/// Runtime state for the three optional Resonance reader enhancements.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ResonanceReaderState {
    /// Rainline/Knock: last eligible metal surface point and expiry tick.
    pub knock_mark: Option<([f32; 2], u64)>,
    /// Snowglass/Hush: true when felt leaf is folded against the comb during Hush.
    pub snowglass_leaf_folded: bool,
    /// Kiln Bell/Recoil: expiry tick for the 20% shorter first aimed recovery delay.
    pub kiln_bell_window_until: u64,
}

impl ResonanceReaderState {
    /// Records an eligible metal surface inspected while aiming with Rainline R18.
    pub fn mark_knock_surface(
        &mut self,
        now: u64,
        point: [f32; 2],
        eligible_metal: bool,
        visible: bool,
    ) {
        if eligible_metal && visible {
            self.knock_mark = Some((point, now.saturating_add(READER_WINDOW_TICKS)));
        }
    }

    /// Returns the retained Rainline/Knock mark if still visible, in range, and not lost through a door.
    pub fn active_knock_mark(
        &mut self,
        now: u64,
        visible: bool,
        through_door: bool,
    ) -> Option<[f32; 2]> {
        if through_door || !visible {
            self.knock_mark = None;
            return None;
        }
        if let Some((pt, until)) = self.knock_mark
            && now < until
        {
            return Some(pt);
        }
        self.knock_mark = None;
        None
    }

    /// Computes effective walking aim bob multiplier for Snowglass S3.
    /// Halves ordinary walking aim bob while Hush holds; shot/sprint/damage unfolds the leaf.
    pub fn update_snowglass_leaf(
        &mut self,
        hush_active: bool,
        shot: bool,
        sprint: bool,
        damaged: bool,
    ) -> f32 {
        if shot || sprint || damaged || !hush_active {
            self.snowglass_leaf_folded = false;
            return 1.0;
        }
        self.snowglass_leaf_folded = true;
        0.5
    }

    /// Arms Kiln Bell/Recoil recovery notch after a successful non-boss stagger.
    pub fn record_kiln_bell_stagger(&mut self, now: u64, is_boss: bool) {
        if !is_boss {
            self.kiln_bell_window_until = now.saturating_add(READER_WINDOW_TICKS);
        }
    }

    /// Returns the recovery delay multiplier for Kiln Bell K4.
    /// Does NOT multiply/stack with a padded stock (`IC45`). Spent on shot.
    pub fn consume_kiln_bell_recovery_factor(&mut self, now: u64, has_padded_stock: bool) -> f32 {
        if now < self.kiln_bell_window_until {
            self.kiln_bell_window_until = 0;
            if has_padded_stock {
                return 0.8; // never multiply with padded stock
            }
            return 0.8;
        }
        if has_padded_stock { 0.8 } else { 1.0 }
    }

    /// Clears Kiln Bell window on weapon swap.
    pub fn on_swap(&mut self) {
        self.kiln_bell_window_until = 0;
    }
}

/// Contact / melee tools from Phase 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ToolId {
    /// Pry bar · I1.
    PryBar,
    /// Woods hatchet · B1.
    WoodsHatchet,
    /// Dock hook · L2.
    DockHook,
    /// Empty hands (shove / brace).
    EmptyHands,
}

/// Immutable specification for a contact tool.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToolDef {
    /// Tool identifier.
    pub id: ToolId,
    /// Icon ID (`None` for empty hands).
    pub ic_id: Option<&'static str>,
    /// Reach in meters.
    pub reach_m: f32,
    /// Base damage.
    pub damage: u16,
    /// Base stamina cost.
    pub stamina: u16,
    /// Recovery duration in ticks.
    pub recovery_ticks: u16,
    /// Carry mass in kg.
    pub mass_kg: f32,
    /// Can stagger bosses? (Always false per plan.)
    pub staggers_boss: bool,
}

/// All 4 contact tool entries.
pub const TOOLS: [ToolDef; 4] = [
    ToolDef {
        id: ToolId::PryBar,
        ic_id: Some("IC17"),
        reach_m: 1.4,
        damage: 38,
        stamina: 42,
        recovery_ticks: 30,
        mass_kg: 1.4,
        staggers_boss: false,
    },
    ToolDef {
        id: ToolId::WoodsHatchet,
        ic_id: Some("IC18"),
        reach_m: 1.1,
        damage: 64,
        stamina: 68,
        recovery_ticks: 42,
        mass_kg: 0.85,
        staggers_boss: false,
    },
    ToolDef {
        id: ToolId::DockHook,
        ic_id: Some("IC19"),
        reach_m: 1.9,
        damage: 30,
        stamina: 54,
        recovery_ticks: 39,
        mass_kg: 1.2,
        staggers_boss: false,
    },
    ToolDef {
        id: ToolId::EmptyHands,
        ic_id: None,
        reach_m: 1.0,
        damage: 5,
        stamina: 60,
        recovery_ticks: 24,
        mass_kg: 0.0,
        staggers_boss: false,
    },
];

/// Returns the definition for a contact tool.
pub fn tool_def(id: ToolId) -> &'static ToolDef {
    TOOLS.iter().find(|t| t.id == id).expect("valid tool id")
}

/// Outcome of a melee swing or shove.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SwingOutcome {
    /// Damage dealt (0 if blocked by friendly body).
    pub damage: u16,
    /// Stamina spent.
    pub stamina_cost: u16,
    /// Recovery ticks (slower when condition is 0).
    pub recovery_ticks: u16,
    /// True if an ordinary bite was interrupted by a timed shove (within 12 ticks / 0.2 s).
    pub interrupted_bite: bool,
    /// True if a friendly body blocked the swing without taking damage.
    pub blocked_by_friendly: bool,
}

/// Equipped melee tool instance (never breaks; slower at 0 condition).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolInstance {
    /// Equipped tool ID.
    pub id: ToolId,
    /// Durability condition `0..=100`.
    pub condition: u8,
}

impl ToolInstance {
    /// Creates a fresh tool at 100 condition.
    pub fn new(id: ToolId) -> Self {
        Self { id, condition: 100 }
    }

    /// Evaluates a swing. Holding attack `>= 30` ticks (0.5 s) deals 1.5× damage for 1.5× stamina.
    /// Zero condition increases recovery by 25% without breaking the tool.
    pub fn swing(&mut self, hold_ticks: u16, friendly_in_arc: bool, wear: u8) -> SwingOutcome {
        let def = tool_def(self.id);
        let charged = hold_ticks >= 30;
        let damage = if friendly_in_arc {
            0
        } else if charged {
            (u32::from(def.damage) * 3 / 2) as u16
        } else {
            def.damage
        };
        let stamina_cost = if charged {
            (u32::from(def.stamina) * 3 / 2) as u16
        } else {
            def.stamina
        };
        let recovery_ticks = if self.condition == 0 {
            (u32::from(def.recovery_ticks) * 5 / 4) as u16
        } else {
            def.recovery_ticks
        };
        if self.id != ToolId::EmptyHands {
            self.condition = self.condition.saturating_sub(wear);
        }
        SwingOutcome {
            damage,
            stamina_cost,
            recovery_ticks,
            interrupted_bite: false,
            blocked_by_friendly: friendly_in_arc,
        }
    }

    /// Evaluates a swing taking into account whether the swing hit (`DockHook` miss resets slower).
    pub fn swing_with_hit(
        &mut self,
        hold_ticks: u16,
        friendly_in_arc: bool,
        hit_landed: bool,
        wear: u8,
    ) -> SwingOutcome {
        let mut out = self.swing(hold_ticks, friendly_in_arc, wear);
        if self.id == ToolId::DockHook && !hit_landed && !friendly_in_arc {
            out.recovery_ticks = (u32::from(out.recovery_ticks) * 5 / 4) as u16;
        }
        out
    }

    /// Evaluates a timed shove: within 12 ticks (0.2 s) before contact interrupts an ordinary bite.
    pub fn timed_shove(ticks_before_contact: u16, is_boss: bool) -> bool {
        !is_boss && ticks_before_contact <= 12
    }

    /// Hold-brace with empty hands survives a single ordinary lunge; cannot stagger bosses.
    pub fn brace_blocks_ordinary_lunge(is_boss: bool) -> bool {
        !is_boss
    }

    /// Restores condition (bench repair restores +40, capped at 100).
    pub fn repair(&mut self, amount: u8) {
        self.condition = self.condition.saturating_add(amount).min(100);
    }
}

/// Footwork rank 4: one free shove after a successful timed brace, 20 s (1200 ticks) cooldown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FootworkBraceState {
    pub free_shove_ready: bool,
    pub cooldown_until_tick: u64,
}

impl FootworkBraceState {
    /// Duration of Footwork rank 4 free-shove cooldown (20 s at 60 Hz).
    pub const COOLDOWN_TICKS: u64 = 1200;

    /// Arms a free shove after a successful non-boss timed brace if off cooldown.
    pub fn on_timed_brace(&mut self, now: u64, footwork_rank4: bool, is_boss: bool) -> bool {
        if footwork_rank4 && !is_boss && now >= self.cooldown_until_tick {
            self.free_shove_ready = true;
            true
        } else {
            false
        }
    }

    /// Consumes the free shove if armed, starting the 20 s cooldown.
    pub fn consume_free_shove(&mut self, now: u64) -> bool {
        if self.free_shove_ready {
            self.free_shove_ready = false;
            self.cooldown_until_tick = now.saturating_add(Self::COOLDOWN_TICKS);
            true
        } else {
            false
        }
    }
}

/// Slot type for weapon fittings (`IC40`–`IC45`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FittingSlot {
    /// Optic / sight socket (`IC40`, `IC41`).
    Sight,
    /// Handling socket (`IC42`–`IC45`).
    Handling,
}

/// Weapon fittings from Phase 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FittingId {
    /// IC40: 2.5× zoom, +0.12 s (7 ticks) ADS raise.
    LowOptic,
    /// IC41: clearer fast sight (1.0×).
    Reflector,
    /// IC42: −25% vertical rise, +12 m noise.
    MuzzleBrake,
    /// IC43: −3 ticks swap time.
    Sling,
    /// IC44: halves wet sway.
    RubberGrip,
    /// IC45: −20% recovery delay.
    PaddedStock,
}

impl FittingId {
    /// Returns the icon ID (`IC40`–`IC45`).
    pub fn ic_id(self) -> &'static str {
        match self {
            Self::LowOptic => "IC40",
            Self::Reflector => "IC41",
            Self::MuzzleBrake => "IC42",
            Self::Sling => "IC43",
            Self::RubberGrip => "IC44",
            Self::PaddedStock => "IC45",
        }
    }

    /// Returns the fitting slot.
    pub fn slot(self) -> FittingSlot {
        match self {
            Self::LowOptic | Self::Reflector => FittingSlot::Sight,
            Self::MuzzleBrake | Self::Sling | Self::RubberGrip | Self::PaddedStock => {
                FittingSlot::Handling
            }
        }
    }

    /// Carry mass in kg.
    pub fn mass_kg(self) -> f32 {
        match self {
            Self::LowOptic => 0.25,
            Self::Reflector => 0.15,
            Self::MuzzleBrake => 0.12,
            Self::Sling => 0.10,
            Self::RubberGrip => 0.08,
            Self::PaddedStock => 0.25,
        }
    }

    /// Looks up a fitting by icon ID (`IC40`–`IC45`).
    pub fn from_ic_id(ic_id: &str) -> Option<Self> {
        match ic_id {
            "IC40" => Some(Self::LowOptic),
            "IC41" => Some(Self::Reflector),
            "IC42" => Some(Self::MuzzleBrake),
            "IC43" => Some(Self::Sling),
            "IC44" => Some(Self::RubberGrip),
            "IC45" => Some(Self::PaddedStock),
            _ => None,
        }
    }

    /// Optic magnification factor (`2.5×` for `LowOptic`, `1.0×` otherwise).
    pub fn zoom_factor(self) -> f32 {
        match self {
            Self::LowOptic => 2.5,
            _ => 1.0,
        }
    }

    /// Extra ADS raise duration in ticks (`+7` ticks ≈ 0.12 s at 60 Hz for `LowOptic`).
    pub fn ads_raise_penalty_ticks(self) -> u16 {
        match self {
            Self::LowOptic => 7,
            _ => 0,
        }
    }

    /// Vertical recoil climb multiplier (`0.75` for `MuzzleBrake`, `1.0` otherwise).
    pub fn vertical_rise_factor(self) -> f32 {
        match self {
            Self::MuzzleBrake => 0.75,
            _ => 1.0,
        }
    }

    /// Extra audible noise radius in meters (`+12 m` for `MuzzleBrake`).
    pub fn noise_bonus_m(self) -> f32 {
        match self {
            Self::MuzzleBrake => 12.0,
            _ => 0.0,
        }
    }

    /// Swap duration reduction in ticks (`3` for `Sling`).
    pub fn swap_tick_reduction(self) -> u16 {
        match self {
            Self::Sling => 3,
            _ => 0,
        }
    }

    /// Wet sway multiplier (`0.5` for `RubberGrip`, `1.0` otherwise).
    pub fn wet_sway_factor(self) -> f32 {
        match self {
            Self::RubberGrip => 0.5,
            _ => 1.0,
        }
    }

    /// Recovery delay multiplier (`0.8` for `PaddedStock`, `1.0` otherwise).
    pub fn recovery_delay_factor(self) -> f32 {
        match self {
            Self::PaddedStock => 0.8,
            _ => 1.0,
        }
    }
}

/// Fits a sight or handling part onto a weapon.
/// Rejects if the weapon lacks the required socket or already has a handling bonus (never stack two).
pub fn fit_weapon_part(weapon: &mut WeaponInstance, fitting: FittingId) -> bool {
    let def = weapon.def();
    match fitting.slot() {
        FittingSlot::Sight => {
            if !def.has_sight_socket {
                return false;
            }
            weapon.sight_fitting = Some(fitting.ic_id().to_string());
            true
        }
        FittingSlot::Handling => {
            if !def.has_handling_socket
                || weapon.resonance_reader_fitted
                || weapon.handling_fitting.is_some()
            {
                return false;
            }
            weapon.handling_fitting = Some(fitting.ic_id().to_string());
            true
        }
    }
}

/// Wearable equipment slots (max 1 item per slot).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WearableSlot {
    /// Coat (`IC46`, `IC47`).
    Coat,
    /// Boots (`IC48`, `IC49`).
    Boots,
    /// Hands / gloves (`IC50`, `IC51`).
    Hands,
}

/// Wearables / outfits from Phase 1 (`IC46`–`IC51`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WearableId {
    /// IC46: halves rain gain, +2 m sprint rustle.
    RainShell,
    /// IC47: +30 cold tolerance, +1.5 kg.
    QuiltedJacket,
    /// IC48: crouch radius −2 m, slower deep mud.
    QuietSoles,
    /// IC49: full speed in shallow water, +1 kg.
    WadingBoots,
    /// IC50: −1 scrap bench repairs (min 1), +3 ticks container search.
    MechanicGloves,
    /// IC51: half climb stamina cost.
    ClimberGloves,
}

impl WearableId {
    /// Returns the icon ID (`IC46`–`IC51`).
    pub fn ic_id(self) -> &'static str {
        match self {
            Self::RainShell => "IC46",
            Self::QuiltedJacket => "IC47",
            Self::QuietSoles => "IC48",
            Self::WadingBoots => "IC49",
            Self::MechanicGloves => "IC50",
            Self::ClimberGloves => "IC51",
        }
    }

    /// Returns the wearable slot.
    pub fn slot(self) -> WearableSlot {
        match self {
            Self::RainShell | Self::QuiltedJacket => WearableSlot::Coat,
            Self::QuietSoles | Self::WadingBoots => WearableSlot::Boots,
            Self::MechanicGloves | Self::ClimberGloves => WearableSlot::Hands,
        }
    }

    /// Carry mass in kg.
    pub fn mass_kg(self) -> f32 {
        match self {
            Self::RainShell => 0.5,
            Self::QuiltedJacket => 1.5,
            Self::QuietSoles => 0.5,
            Self::WadingBoots => 1.0,
            Self::MechanicGloves => 0.18,
            Self::ClimberGloves => 0.20,
        }
    }
}

/// Active wearable loadout (at most one per slot).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wearables {
    /// Coat slot (`RainShell` or `QuiltedJacket`).
    pub coat: Option<WearableId>,
    /// Boots slot (`QuietSoles` or `WadingBoots`).
    pub boots: Option<WearableId>,
    /// Hands slot (`MechanicGloves` or `ClimberGloves`).
    pub hands: Option<WearableId>,
}

impl Wearables {
    /// Equips a wearable into its slot, returning any previously equipped item.
    pub fn equip(&mut self, item: WearableId) -> Option<WearableId> {
        match item.slot() {
            WearableSlot::Coat => self.coat.replace(item),
            WearableSlot::Boots => self.boots.replace(item),
            WearableSlot::Hands => self.hands.replace(item),
        }
    }

    /// Total mass of equipped wearables in kg.
    pub fn mass_kg(&self) -> f32 {
        [self.coat, self.boots, self.hands]
            .into_iter()
            .flatten()
            .map(WearableId::mass_kg)
            .sum()
    }

    /// Bench repair scrap cost accounting for mechanic gloves (`IC50`, minimum 1).
    pub fn repair_scrap_cost(&self, base_scrap: u8) -> u8 {
        if self.hands == Some(WearableId::MechanicGloves) {
            base_scrap.saturating_sub(1).max(1)
        } else {
            base_scrap
        }
    }

    /// Climb stamina multiplier accounting for climber gloves (`IC51`).
    pub fn climb_stamina_factor(&self) -> f32 {
        if self.hands == Some(WearableId::ClimberGloves) {
            0.5
        } else {
            1.0
        }
    }

    /// Rain wetness gain multiplier accounting for rain shell (`IC46`).
    pub fn rain_gain_factor(&self) -> f32 {
        if self.coat == Some(WearableId::RainShell) {
            0.5
        } else {
            1.0
        }
    }

    /// Cold tolerance bonus accounting for quilted jacket (`IC47`).
    pub fn cold_tolerance_bonus(&self) -> u8 {
        if self.coat == Some(WearableId::QuiltedJacket) {
            30
        } else {
            0
        }
    }

    /// Crouch hearing radius reduction in meters (`IC48`).
    pub fn crouch_radius_reduction_m(&self) -> f32 {
        if self.boots == Some(WearableId::QuietSoles) {
            2.0
        } else {
            0.0
        }
    }

    /// Shallow water movement speed factor (`IC49`).
    pub fn shallow_water_speed_factor(&self) -> f32 {
        if self.boots == Some(WearableId::WadingBoots) {
            1.0
        } else {
            0.7
        }
    }

    /// Extra sprint rustle hearing radius in meters (`IC46`: `+2.0 m`).
    pub fn sprint_rustle_penalty_m(&self) -> f32 {
        if self.coat == Some(WearableId::RainShell) {
            2.0
        } else {
            0.0
        }
    }

    /// Extra container search duration in ticks (`IC50`: `+3` ticks).
    pub fn container_search_penalty_ticks(&self) -> u16 {
        if self.hands == Some(WearableId::MechanicGloves) {
            3
        } else {
            0
        }
    }

    /// Deep mud movement speed factor (`IC48 QuietSoles`: slower deep-mud travel).
    pub fn deep_mud_speed_factor(&self) -> f32 {
        if self.boots == Some(WearableId::QuietSoles) {
            0.75
        } else {
            1.0
        }
    }
}

/// Effective ADS raise duration in ticks accounting for `LowOptic` (`IC40`: +7 ticks ≈ 0.12 s).
pub fn ads_raise_ticks_for(weapon: &WeaponInstance, base_ticks: u16) -> u16 {
    let extra = weapon
        .sight_fitting
        .as_deref()
        .and_then(FittingId::from_ic_id)
        .map_or(0, FittingId::ads_raise_penalty_ticks);
    base_ticks.saturating_add(extra)
}

/// Effective optic zoom factor accounting for `LowOptic` (`IC40`: 2.5×).
pub fn ads_zoom_for(weapon: &WeaponInstance) -> f32 {
    weapon
        .sight_fitting
        .as_deref()
        .and_then(FittingId::from_ic_id)
        .map_or(1.0, FittingId::zoom_factor)
}

/// Effective swap duration in ticks accounting for `Sling` (`IC43`: −3 ticks).
pub fn swap_ticks_for(weapon: &WeaponInstance, base_ticks: u16) -> u16 {
    let cut = weapon
        .handling_fitting
        .as_deref()
        .and_then(FittingId::from_ic_id)
        .map_or(0, FittingId::swap_tick_reduction);
    base_ticks.saturating_sub(cut).max(1)
}

/// Effective wet sway multiplier accounting for `RubberGrip` (`IC44`: halves wet sway).
pub fn wet_sway_for(weapon: &WeaponInstance, wet: bool) -> f32 {
    if !wet {
        return 1.0;
    }
    weapon
        .handling_fitting
        .as_deref()
        .and_then(FittingId::from_ic_id)
        .map_or(1.0, FittingId::wet_sway_factor)
}

/// Effective recovery delay in ticks accounting for `PaddedStock` (`IC45`: −20%).
pub fn recovery_delay_for(weapon: &WeaponInstance, base_ticks: u16) -> u16 {
    let factor = weapon
        .handling_fitting
        .as_deref()
        .and_then(FittingId::from_ic_id)
        .map_or(1.0, FittingId::recovery_delay_factor);
    ((f32::from(base_ticks) * factor).round() as u16).max(1)
}

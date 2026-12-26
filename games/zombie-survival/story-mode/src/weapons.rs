//! Phase 1 ranged weapon catalog (7 G02 + 5 IC61–IC65) and reload/fire state machine.
//!
//! Kept isolated inside `second-bell` so five-wave and endless balance in `rg-equipment`
//! is never altered. All cycle/reload/seat values are simulation ticks at 60 Hz.

use serde::{Deserialize, Serialize};

/// Tactical weapon family shown in the Second Bell inventory.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeaponFamily {
    /// Automatic and paired-burst patrol rifles/carbines.
    Patrol,
    /// Close-range scatterguns.
    Close,
    /// Sidearms (permanent P15 and auxiliary Tram Clerk T6).
    Sidearm,
    /// Precision rifles and rescue bow.
    Precision,
    /// Illumination / crowd-diversion signal launchers.
    Signal,
}

/// Mechanical fire pattern for ranged weapons.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FirePattern {
    /// Continuous fire while held.
    Automatic,
    /// One shot per pump cycle.
    Pump,
    /// One shot per trigger press.
    SemiAuto,
    /// Manually cycled bolt/action after each shot.
    ManualCycle,
    /// Fixed mechanical burst (e.g. Coil carbine 3-shot burst with 16-tick pause).
    Burst {
        /// Rounds fired per trigger press.
        count: u8,
        /// Inter-burst pause in ticks.
        pause_ticks: u16,
    },
    /// Paired fire (e.g. Rainline R18: 2 shots 7 ticks apart, 20 ticks between pair starts; final single legal).
    PairedBurst {
        /// Ticks between shot 1 and shot 2 of a pair.
        pair_gap_ticks: u16,
        /// Ticks between consecutive pair starts.
        cycle_pause_ticks: u16,
    },
    /// Draw and release bow; partial draw reduces range.
    DrawRelease,
    /// Single-chamber flare launcher.
    FlareSingle,
}

/// Shared ammunition pool consumed by a weapon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AmmoPool {
    /// Shared reserve rounds (AR-30, S8, Service rifle, Coil carbine, IC61–IC64).
    SharedReserve,
    /// Permanent P15 unlimited reserve.
    UnlimitedP15,
    /// Recoverable rescue bow bolts (IC37).
    Bolts,
    /// Signal flare refills (IC38).
    Flares,
}

/// Required socket names per the shared Blender weapon brief.
pub const REQUIRED_WEAPON_SOCKETS: [&str; 6] = [
    "GripSocket",
    "SupportSocket",
    "ADSAnchor",
    "Muzzle",
    "Eject",
    "MagazineSocket",
];

/// Immutable specification for a Second Bell ranged weapon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeaponDef {
    /// Stable save ID (never renamed across workshop passes).
    pub id: &'static str,
    /// Pickup register icon ID (`IC10`–`IC16`, `IC61`–`IC65`).
    pub ic_id: &'static str,
    /// Fictional workshop marking shown on the weapon.
    pub workshop_mark: &'static str,
    /// Exact G02 source object name or `"New"` for IC61–IC65.
    pub source_key: &'static str,
    /// Family classification.
    pub family: WeaponFamily,
    /// Damage per pellet/shot.
    pub damage: u16,
    /// Number of pellets/projectiles per accepted shot.
    pub pellets: u8,
    /// Magazine or chamber capacity.
    pub mag_capacity: u8,
    /// Cycle time between shots in ticks.
    pub cycle_ticks: u16,
    /// Total reload duration in ticks.
    pub reload_ticks: u16,
    /// Reload commit tick (cancel before restores old count; cancel after preserves committed count).
    pub seat_tick: u16,
    /// Useful effective range in meters.
    pub useful_range_m: f32,
    /// Audible hearing radius in meters.
    pub noise_m: f32,
    /// Carry mass in kilograms.
    pub mass_kg: f32,
    /// Overall dimensions `(length, width, height)` in centimeters.
    pub dims_cm: [f32; 3],
    /// Ammo pool used when reloading.
    pub ammo_pool: AmmoPool,
    /// Mechanical fire pattern.
    pub fire_pattern: FirePattern,
    /// True if weapon occupies one of the two long slots.
    pub occupies_long_slot: bool,
    /// True if weapon has a sight fitting socket.
    pub has_sight_socket: bool,
    /// True if weapon has a handling fitting socket.
    pub has_handling_socket: bool,
    /// True if weapon accepts the optional Resonance ceramic reader.
    pub accepts_resonance_reader: bool,
    /// Illumination duration in seconds for signal flare weapons.
    pub flare_light_secs: u16,
    /// Mission after which new fictional weapons unlock (`None` for base G02).
    pub unlocks_after_mission: Option<u8>,
    /// World location key for new weapons.
    pub unlock_location: Option<&'static str>,
}

/// All 12 ranged weapons in Phase 1 (7 existing G02 + 5 new fictional IC61–IC65).
pub const WEAPONS: [WeaponDef; 12] = [
    // --- Existing G02 weapons (7) ---
    WeaponDef {
        id: "ar30",
        ic_id: "IC10",
        workshop_mark: "Switchback",
        source_key: "ART02_AR30_Rifle",
        family: WeaponFamily::Patrol,
        damage: 35,
        pellets: 1,
        mag_capacity: 30,
        cycle_ticks: 6,
        reload_ticks: 87,
        seat_tick: 60,
        useful_range_m: 45.0,
        noise_m: 95.0,
        mass_kg: 3.3,
        dims_cm: [96.5, 7.0, 24.0],
        ammo_pool: AmmoPool::SharedReserve,
        fire_pattern: FirePattern::Automatic,
        occupies_long_slot: true,
        has_sight_socket: true,
        has_handling_socket: true,
        accepts_resonance_reader: false,
        flare_light_secs: 0,
        unlocks_after_mission: None,
        unlock_location: None,
    },
    WeaponDef {
        id: "s8_breacher",
        ic_id: "IC11",
        workshop_mark: "Door Eight",
        source_key: "ART03_S8_Breacher",
        family: WeaponFamily::Close,
        damage: 20,
        pellets: 9, // center pellet + 8 spread
        mag_capacity: 8,
        cycle_ticks: 44,
        reload_ticks: 114,
        seat_tick: 80,
        useful_range_m: 12.0,
        noise_m: 115.0,
        mass_kg: 3.7,
        dims_cm: [96.5, 8.0, 22.0],
        ammo_pool: AmmoPool::SharedReserve,
        fire_pattern: FirePattern::Pump,
        occupies_long_slot: true,
        has_sight_socket: true,
        has_handling_socket: true,
        accepts_resonance_reader: false,
        flare_light_secs: 0,
        unlocks_after_mission: None,
        unlock_location: None,
    },
    WeaponDef {
        id: "p15",
        ic_id: "IC12",
        workshop_mark: "Clerk",
        source_key: "ART04_P15_Sidearm",
        family: WeaponFamily::Sidearm,
        damage: 28,
        pellets: 1,
        mag_capacity: 15,
        cycle_ticks: 13,
        reload_ticks: 65,
        seat_tick: 44,
        useful_range_m: 24.0,
        noise_m: 55.0,
        mass_kg: 0.9,
        dims_cm: [23.3, 4.0, 14.0],
        ammo_pool: AmmoPool::UnlimitedP15,
        fire_pattern: FirePattern::SemiAuto,
        occupies_long_slot: false,
        has_sight_socket: false,
        has_handling_socket: true,
        accepts_resonance_reader: false,
        flare_light_secs: 0,
        unlocks_after_mission: None,
        unlock_location: None,
    },
    WeaponDef {
        id: "service_rifle",
        ic_id: "IC13",
        workshop_mark: "Milepost",
        source_key: "ART17_Service_Rifle",
        family: WeaponFamily::Precision,
        damage: 92,
        pellets: 1,
        mag_capacity: 5,
        cycle_ticks: 56,
        reload_ticks: 108,
        seat_tick: 76,
        useful_range_m: 85.0,
        noise_m: 120.0,
        mass_kg: 4.1,
        dims_cm: [122.1, 7.0, 21.0],
        ammo_pool: AmmoPool::SharedReserve,
        fire_pattern: FirePattern::ManualCycle,
        occupies_long_slot: true,
        has_sight_socket: true,
        has_handling_socket: true,
        accepts_resonance_reader: false,
        flare_light_secs: 0,
        unlocks_after_mission: None,
        unlock_location: None,
    },
    WeaponDef {
        id: "coil_carbine",
        ic_id: "IC14",
        workshop_mark: "Bobbin",
        source_key: "ART17_Coil_Carbine",
        family: WeaponFamily::Patrol,
        damage: 27,
        pellets: 1,
        mag_capacity: 24,
        cycle_ticks: 5,
        reload_ticks: 96,
        seat_tick: 67,
        useful_range_m: 30.0,
        noise_m: 70.0,
        mass_kg: 2.8,
        dims_cm: [80.5, 7.0, 22.0],
        ammo_pool: AmmoPool::SharedReserve,
        fire_pattern: FirePattern::Burst {
            count: 3,
            pause_ticks: 16,
        },
        occupies_long_slot: true,
        has_sight_socket: true,
        has_handling_socket: true,
        accepts_resonance_reader: false,
        flare_light_secs: 0,
        unlocks_after_mission: None,
        unlock_location: None,
    },
    WeaponDef {
        id: "rescue_bow",
        ic_id: "IC15",
        workshop_mark: "Lifeline",
        source_key: "ART17_Rescue_Bow",
        family: WeaponFamily::Precision,
        damage: 78,
        pellets: 1,
        mag_capacity: 1,
        cycle_ticks: 45,
        reload_ticks: 48,
        seat_tick: 34,
        useful_range_m: 35.0,
        noise_m: 9.0,
        mass_kg: 1.8,
        dims_cm: [28.0, 8.0, 149.3],
        ammo_pool: AmmoPool::Bolts,
        fire_pattern: FirePattern::DrawRelease,
        occupies_long_slot: true,
        has_sight_socket: false,
        has_handling_socket: false,
        accepts_resonance_reader: false,
        flare_light_secs: 0,
        unlocks_after_mission: None,
        unlock_location: None,
    },
    WeaponDef {
        id: "flare_pistol",
        ic_id: "IC16",
        workshop_mark: "Harbor",
        source_key: "ART17_Flare_Pistol",
        family: WeaponFamily::Signal,
        damage: 12,
        pellets: 1,
        mag_capacity: 1,
        cycle_ticks: 45,
        reload_ticks: 80,
        seat_tick: 56,
        useful_range_m: 28.0,
        noise_m: 65.0,
        mass_kg: 0.7,
        dims_cm: [25.6, 5.5, 16.0],
        ammo_pool: AmmoPool::Flares,
        fire_pattern: FirePattern::FlareSingle,
        occupies_long_slot: true,
        has_sight_socket: false,
        has_handling_socket: false,
        accepts_resonance_reader: false,
        flare_light_secs: 15,
        unlocks_after_mission: None,
        unlock_location: None,
    },
    // --- New fictional weapons (5: IC61–IC65) ---
    WeaponDef {
        id: "tram_clerk_t6",
        ic_id: "IC61",
        workshop_mark: "Tram Clerk T6",
        source_key: "New",
        family: WeaponFamily::Sidearm,
        damage: 48,
        pellets: 1,
        mag_capacity: 6,
        cycle_ticks: 23,
        reload_ticks: 91,
        seat_tick: 68,
        useful_range_m: 32.0,
        noise_m: 68.0,
        mass_kg: 1.25,
        dims_cm: [29.0, 6.0, 17.0],
        ammo_pool: AmmoPool::SharedReserve,
        fire_pattern: FirePattern::SemiAuto,
        occupies_long_slot: true,
        has_sight_socket: true,
        has_handling_socket: true,
        accepts_resonance_reader: false,
        flare_light_secs: 0,
        unlocks_after_mission: Some(7),
        unlock_location: Some("K3 lost-property drawer"),
    },
    WeaponDef {
        id: "rainline_r18",
        ic_id: "IC62",
        workshop_mark: "Rainline R18",
        source_key: "New",
        family: WeaponFamily::Patrol,
        damage: 32,
        pellets: 1,
        mag_capacity: 18,
        cycle_ticks: 7,
        reload_ticks: 84,
        seat_tick: 61,
        useful_range_m: 38.0,
        noise_m: 82.0,
        mass_kg: 2.65,
        dims_cm: [71.0, 8.0, 24.0],
        ammo_pool: AmmoPool::SharedReserve,
        fire_pattern: FirePattern::PairedBurst {
            pair_gap_ticks: 7,
            cycle_pause_ticks: 20,
        },
        occupies_long_slot: true,
        has_sight_socket: true,
        has_handling_socket: true,
        accepts_resonance_reader: true,
        flare_light_secs: 0,
        unlocks_after_mission: Some(14),
        unlock_location: Some("G1 lift cage"),
    },
    WeaponDef {
        id: "kiln_bell_k4",
        ic_id: "IC63",
        workshop_mark: "Kiln Bell K4",
        source_key: "New",
        family: WeaponFamily::Close,
        damage: 19,
        pellets: 7,
        mag_capacity: 4,
        cycle_ticks: 39,
        reload_ticks: 102,
        seat_tick: 79,
        useful_range_m: 10.0,
        noise_m: 103.0,
        mass_kg: 3.35,
        dims_cm: [82.0, 12.0, 27.0],
        ammo_pool: AmmoPool::SharedReserve,
        fire_pattern: FirePattern::SemiAuto,
        occupies_long_slot: true,
        has_sight_socket: true,
        has_handling_socket: true,
        accepts_resonance_reader: true,
        flare_light_secs: 0,
        unlocks_after_mission: Some(28),
        unlock_location: Some("H3 cooled bay"),
    },
    WeaponDef {
        id: "snowglass_s3",
        ic_id: "IC64",
        workshop_mark: "Snowglass S3",
        source_key: "New",
        family: WeaponFamily::Precision,
        damage: 109,
        pellets: 1,
        mag_capacity: 3,
        cycle_ticks: 69,
        reload_ticks: 121,
        seat_tick: 94,
        useful_range_m: 98.0,
        noise_m: 128.0,
        mass_kg: 4.35,
        dims_cm: [112.0, 7.0, 23.0],
        ammo_pool: AmmoPool::SharedReserve,
        fire_pattern: FirePattern::ManualCycle,
        occupies_long_slot: true,
        has_sight_socket: true,
        has_handling_socket: true,
        accepts_resonance_reader: true,
        flare_light_secs: 0,
        unlocks_after_mission: Some(21),
        unlock_location: Some("B2 fire stairs"),
    },
    WeaponDef {
        id: "ferryman_f2",
        ic_id: "IC65",
        workshop_mark: "Ferryman F2",
        source_key: "New",
        family: WeaponFamily::Signal,
        damage: 8,
        pellets: 1,
        mag_capacity: 2,
        cycle_ticks: 55,
        reload_ticks: 110,
        seat_tick: 88,
        useful_range_m: 22.0,
        noise_m: 52.0,
        mass_kg: 1.6,
        dims_cm: [48.0, 10.0, 19.0],
        ammo_pool: AmmoPool::Flares,
        fire_pattern: FirePattern::FlareSingle,
        occupies_long_slot: true,
        has_sight_socket: false,
        has_handling_socket: false,
        accepts_resonance_reader: false,
        flare_light_secs: 9,
        unlocks_after_mission: Some(12),
        unlock_location: Some("L4 dry locker"),
    },
];

/// Lookup a weapon definition by its stable ID.
pub fn find_weapon(id: &str) -> Option<&'static WeaponDef> {
    WEAPONS.iter().find(|w| w.id == id)
}

/// Reload state tracking seat-commit semantics.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReloadState {
    /// Not reloading.
    Idle,
    /// Reload in progress.
    InProgress {
        /// Tick reload started.
        start_tick: u64,
        /// Tick when rounds commit to the magazine.
        seat_tick: u64,
        /// Tick when weapon returns ready.
        end_tick: u64,
        /// Magazine count prior to reload (restored if canceled before seat).
        previous_mag: u8,
        /// Whether rounds have already been committed at seat.
        committed: bool,
    },
}

/// Result of attempting to fire a weapon instance.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShotOutcome {
    /// Rounds fired on this trigger action (1 normally, up to pair/burst).
    pub rounds_fired: u8,
    /// Damage per shot/pellet.
    pub damage: u16,
    /// Pellet count.
    pub pellets: u8,
    /// Effective range in meters (scaled for partial bow draw).
    pub effective_range_m: f32,
    /// Audible hearing radius in meters.
    pub noise_m: f32,
    /// True if this shot ended a paired burst or fired a legal final single.
    pub final_single: bool,
    /// Tick when weapon can fire again.
    pub next_ready_tick: u64,
}

/// Live equipped or stored weapon instance.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeaponInstance {
    /// Stable weapon ID matching `WEAPONS`.
    pub def_id: String,
    /// Loaded rounds currently in magazine/chambers.
    pub mag: u8,
    /// Next tick at which the weapon can fire.
    pub ready_at_tick: u64,
    /// Active reload state.
    pub reload: ReloadState,
    /// Optional sight fitting ID (`IC40`, `IC41`).
    pub sight_fitting: Option<String>,
    /// Optional handling fitting ID (`IC42`–`IC45`) or Resonance reader.
    pub handling_fitting: Option<String>,
    /// True if optional Resonance ceramic reader is fitted in place of a handling part.
    pub resonance_reader_fitted: bool,
}

impl WeaponInstance {
    /// Creates a new weapon instance loaded to full capacity.
    pub fn loaded(def_id: &str) -> Option<Self> {
        let def = find_weapon(def_id)?;
        Some(Self {
            def_id: def.id.to_string(),
            mag: def.mag_capacity,
            ready_at_tick: 0,
            reload: ReloadState::Idle,
            sight_fitting: None,
            handling_fitting: None,
            resonance_reader_fitted: false,
        })
    }

    /// Returns the immutable definition for this instance.
    pub fn def(&self) -> &'static WeaponDef {
        find_weapon(&self.def_id).expect("valid weapon def id")
    }

    /// Begins a reload if magazine is below capacity and reserve has ammo.
    pub fn begin_reload(&mut self, now: u64, reserve: u32) -> bool {
        let def = self.def();
        if self.reload != ReloadState::Idle || self.mag >= def.mag_capacity {
            return false;
        }
        let available = match def.ammo_pool {
            AmmoPool::UnlimitedP15 => u32::from(def.mag_capacity),
            _ => reserve,
        };
        if available == 0 {
            return false;
        }
        self.reload = ReloadState::InProgress {
            start_tick: now,
            seat_tick: now.saturating_add(u64::from(def.seat_tick)),
            end_tick: now.saturating_add(u64::from(def.reload_ticks)),
            previous_mag: self.mag,
            committed: false,
        };
        true
    }

    /// Advances reload milestones. At `seat_tick`, rounds transfer from `reserve` into `mag`.
    /// For IC65 Ferryman partial reload, the occupied chamber is preserved (only missing slots fill).
    pub fn tick_reload(&mut self, now: u64, reserve: &mut u32) -> bool {
        let def = self.def();
        let ReloadState::InProgress {
            start_tick,
            seat_tick,
            end_tick,
            previous_mag,
            mut committed,
        } = self.reload
        else {
            return false;
        };

        let mut just_committed = false;
        if !committed && now >= seat_tick {
            let needed = u32::from(def.mag_capacity.saturating_sub(self.mag));
            let moved = match def.ammo_pool {
                AmmoPool::UnlimitedP15 => needed,
                _ => {
                    let take = needed.min(*reserve);
                    *reserve -= take;
                    take
                }
            };
            self.mag = self.mag.saturating_add(moved as u8);
            committed = true;
            just_committed = true;
        }

        if now >= end_tick {
            self.reload = ReloadState::Idle;
            self.ready_at_tick = self.ready_at_tick.max(end_tick);
        } else {
            self.reload = ReloadState::InProgress {
                start_tick,
                seat_tick,
                end_tick,
                previous_mag,
                committed,
            };
        }
        just_committed
    }

    /// Cancels an active reload. Before `seat_tick`, restores `previous_mag`.
    /// After `seat_tick`, preserves the committed magazine count.
    pub fn cancel_reload(&mut self) -> bool {
        let ReloadState::InProgress {
            previous_mag,
            committed,
            ..
        } = self.reload
        else {
            return false;
        };
        if !committed {
            self.mag = previous_mag;
        }
        self.reload = ReloadState::Idle;
        true
    }

    /// Fires a shot if ready and loaded. `draw_fraction` (0.0..=1.0) scales bow range on partial draw.
    pub fn fire(&mut self, now: u64, draw_fraction: f32) -> Option<ShotOutcome> {
        let def = self.def();
        if self.reload != ReloadState::Idle || now < self.ready_at_tick || self.mag == 0 {
            return None;
        }
        let noise_bonus = if self.handling_fitting.as_deref() == Some("IC42") {
            12.0
        } else {
            0.0
        };
        let (rounds_fired, next_ready_tick, final_single) = match def.fire_pattern {
            FirePattern::PairedBurst {
                pair_gap_ticks,
                cycle_pause_ticks,
            } => {
                if self.mag >= 2 {
                    self.mag -= 2;
                    (
                        2,
                        now.saturating_add(u64::from(pair_gap_ticks.max(cycle_pause_ticks))),
                        false,
                    )
                } else {
                    self.mag -= 1;
                    (
                        1,
                        now.saturating_add(u64::from(cycle_pause_ticks)),
                        true, // final single is legal on Rainline R18
                    )
                }
            }
            FirePattern::Burst { count, pause_ticks } => {
                let take = self.mag.min(count);
                self.mag -= take;
                let ticks = u64::from(def.cycle_ticks)
                    .saturating_mul(u64::from(take.saturating_sub(1)))
                    .saturating_add(u64::from(pause_ticks));
                (take, now.saturating_add(ticks), take < count)
            }
            _ => {
                self.mag -= 1;
                (1, now.saturating_add(u64::from(def.cycle_ticks)), false)
            }
        };
        self.ready_at_tick = next_ready_tick;
        let range_scale = match def.fire_pattern {
            FirePattern::DrawRelease => draw_fraction.clamp(0.25, 1.0),
            _ => 1.0,
        };
        Some(ShotOutcome {
            rounds_fired,
            damage: def.damage,
            pellets: def.pellets,
            effective_range_m: def.useful_range_m * range_scale,
            noise_m: def.noise_m + noise_bonus,
            final_single,
            next_ready_tick,
        })
    }

    /// Computes vertical recoil climb factor for the shot (`AR-30` climbs after 3 rounds).
    /// Applies `MuzzleBrake` (`IC42`: −25% vertical rise) when fitted.
    pub fn vertical_climb_factor(&self, consecutive_shots: u8) -> f32 {
        let base = if self.def_id == "ar30" && consecutive_shots >= 3 {
            1.0 + 0.15 * f32::from(consecutive_shots - 2).min(6.0)
        } else {
            1.0
        };
        if self.handling_fitting.as_deref() == Some("IC42") {
            base * 0.75
        } else {
            base
        }
    }

    /// Returns true if a shot at `distance_m` pushes an unarmored attacker (`S8 Breacher` at close range).
    pub fn pushes_unarmored(&self, distance_m: f32, target_armored: bool) -> bool {
        self.def_id == "s8_breacher" && !target_armored && distance_m <= 6.0
    }

    /// Lets down a drawn bow without spending a bolt.
    pub fn let_down_bow(&mut self) -> bool {
        if self.def().fire_pattern == FirePattern::DrawRelease {
            self.ready_at_tick = 0;
            true
        } else {
            false
        }
    }

    /// Returns true if a clean hit with this weapon leaves a recoverable marked bolt.
    pub fn bolt_recoverable(&self, clean_hit: bool) -> bool {
        clean_hit && self.def().ammo_pool == AmmoPool::Bolts
    }
}

/// Active signal flare illumination & crowd diversion state ("only the newest diverts").
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FlareDiversionState {
    /// Active flare positions, expiry ticks, and diversion IDs.
    pub active_flares: Vec<ActiveFlare>,
    /// Monotonic counter so only the newest active flare diverts unengaged dead.
    pub next_id: u64,
}

/// One burning illumination flare in the world.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActiveFlare {
    /// Unique sequence ID (highest active ID wins diversion).
    pub id: u64,
    /// Destination position `(east_m, north_m)`.
    pub position: [f32; 2],
    /// Tick when illumination expires (15 s = 900 ticks for `flare_pistol`, 9 s = 540 for `ferryman_f2`).
    pub expires_at_tick: u64,
    /// Weapon ID that launched this flare.
    pub source_weapon: String,
}

impl FlareDiversionState {
    /// Launches a flare with duration derived from `weapon_def.flare_light_secs` at 60 Hz.
    pub fn launch(&mut self, now: u64, position: [f32; 2], weapon_id: &str) -> Option<u64> {
        let def = find_weapon(weapon_id)?;
        if def.flare_light_secs == 0 {
            return None;
        }
        let id = self.next_id + 1;
        self.next_id = id;
        self.active_flares.push(ActiveFlare {
            id,
            position,
            expires_at_tick: now.saturating_add(u64::from(def.flare_light_secs) * 60),
            source_weapon: def.id.to_string(),
        });
        Some(id)
    }

    /// Removes expired flares and returns the newest still-burning flare that diverts unengaged dead.
    pub fn current_diversion(&mut self, now: u64) -> Option<&ActiveFlare> {
        self.active_flares.retain(|f| now < f.expires_at_tick);
        self.active_flares.iter().max_by_key(|f| f.id)
    }
}

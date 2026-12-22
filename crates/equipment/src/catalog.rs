//! Immutable equipment definitions, attachment revalidation, and the full 24-firearm
//! reference coverage matrix plus melee and throwables (`docs/logic/14.1`, `14.5`).

use crate::EquipmentError;
use std::collections::BTreeSet;

/// Weapon family tag (metadata only; runtime actions never branch on family name — `14.5`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WeaponFamily {
    /// Pistols (`P1–P4`).
    Pistol,
    /// Assault rifles (`A1–A5`).
    AssaultRifle,
    /// Submachine guns (`S1–S4`).
    Smg,
    /// Light machine guns (`L1–L3`).
    Lmg,
    /// Precision rifles (`R1–R4`).
    PrecisionRifle,
    /// Shotguns (`H1–H4`).
    Shotgun,
    /// Melee (`Punch`, `Knife`).
    Melee,
    /// Throwables (`Frag`, `Smoke`, `Flash`).
    Throwable,
}

/// Supported fire mode primitive (`docs/logic/14.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FireMode {
    /// One round per fresh trigger press.
    SemiAuto,
    /// Continuous fire while held.
    Automatic,
    /// Bounded burst per press with mandatory inter-burst recovery.
    Burst {
        /// Rounds per burst.
        count: u8,
        /// Inter-burst reset ticks.
        reset_ticks: u16,
    },
    /// Charge on hold, fire on deliberate release (canceled input never fires!).
    Charge {
        /// Minimum ticks held before full charge.
        max_ticks: u16,
    },
    /// Melee swing window.
    MeleeSwing {
        /// Active sweep start offset.
        windup_ticks: u16,
        /// Active sweep duration.
        active_ticks: u16,
    },
    /// Throwable fuse projectile.
    Throw {
        /// Fuse duration in ticks.
        fuse_ticks: u16,
    },
}

/// Reload transfer semantics (`docs/logic/14.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReloadMode {
    /// Single magazine/belt transfer at `commit_tick`.
    Magazine {
        /// Total reload duration in ticks.
        duration_ticks: u16,
        /// Transfer milestone tick offset.
        commit_tick: u16,
    },
    /// Per-shell reload transferring 1 round per milestone tick.
    PerShell {
        /// Ticks per individual shell transfer.
        ticks_per_shell: u16,
    },
    /// No reload (melee/throwables).
    None,
}

/// Piecewise-linear damage falloff knot `(distance_m, damage_whole_units)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RangeKnot {
    /// Distance in meters (strictly increasing).
    pub distance_m: f32,
    /// Whole-unit damage at this distance.
    pub damage: f32,
}

/// Immutable equipment record (`docs/logic/14.1`).
#[derive(Debug, Clone, PartialEq)]
pub struct EquipmentDef {
    /// Stable unique record ID (e.g. `"P1"`, `"A1"`, `"custom_25"`).
    pub id: String,
    /// Descriptive family tag.
    pub family: WeaponFamily,
    /// Allowed inventory slot index.
    pub slot: u8,
    /// Inventory budget cost (`>= 0`).
    pub cost: i32,
    /// Allowed fire modes (selectable if len > 1).
    pub fire_modes: Vec<FireMode>,
    /// Magazine or chamber capacity.
    pub mag_capacity: u32,
    /// Max reserve ammunition.
    pub max_reserve: u32,
    /// Fire rate in rounds per minute (`> 0`).
    pub rpm: u32,
    /// Draw duration in ticks before firing is legal.
    pub draw_ticks: u16,
    /// Recovery / bolt / pump cycle ticks after shot.
    pub cycle_ticks: u16,
    /// Pellets/rays per accepted shot (`>= 1`).
    pub pellets: u16,
    /// Half-angle spread cone tangent when hip-firing.
    pub hip_spread_tan: f32,
    /// Half-angle spread cone tangent when aimed.
    pub aim_spread_tan: f32,
    /// Ordered piecewise-linear range falloff knots.
    pub range_curve: Vec<RangeKnot>,
    /// Supported zoom magnification steps (`>= 1.0`).
    pub zoom_steps: Vec<f32>,
    /// Whether this weapon has a valid muzzle socket.
    pub has_muzzle_socket: bool,
    /// Hearing stimulus range in meters (decoupled from audio mix — `14.5` P4/S4!).
    pub hearing_range_m: f32,
    /// Reload behavior.
    pub reload: ReloadMode,
    /// Heat added per shot (`0.0` disables heat).
    pub heat_per_shot: f32,
    /// Heat cooled per simulation tick (applies even while stowed).
    pub heat_cool_per_tick: f32,
    /// Lockout threshold (`heat >= lock`).
    pub heat_lock: f32,
    /// Unlock threshold (`heat < unlock`, strictly `< heat_lock`).
    pub heat_unlock: f32,
}

impl EquipmentDef {
    /// Validates every invariant from `docs/logic/14.1` and `14.2`.
    pub fn validate(&self, max_events_per_tick: u32, tick_hz: u32) -> Result<(), EquipmentError> {
        if self.id.is_empty() || self.cost < 0 || self.fire_modes.is_empty() {
            return Err(EquipmentError::Invalid(format!(
                "{}: missing id/modes or negative cost",
                self.id
            )));
        }
        if !self.has_muzzle_socket {
            return Err(EquipmentError::Incompatible(format!(
                "{}: missing muzzle socket",
                self.id
            )));
        }
        let max_rpm = max_events_per_tick
            .saturating_mul(tick_hz)
            .saturating_mul(60);
        if self.rpm == 0 || self.rpm > max_rpm || self.pellets == 0 {
            return Err(EquipmentError::Invalid(format!(
                "{}: invalid rpm/pellets",
                self.id
            )));
        }
        if self.zoom_steps.is_empty()
            || self
                .zoom_steps
                .iter()
                .any(|&z| !z.is_finite() || !(1.0..=128.0).contains(&z))
        {
            return Err(EquipmentError::Invalid(format!(
                "{}: invalid zoom steps",
                self.id
            )));
        }
        if !self.heat_per_shot.is_finite()
            || self.heat_per_shot < 0.0
            || self.heat_per_shot > 0.0
                && (!self.heat_cool_per_tick.is_finite()
                    || self.heat_cool_per_tick <= 0.0
                    || !self.heat_unlock.is_finite()
                    || !self.heat_lock.is_finite()
                    || self.heat_unlock <= 0.0
                    || self.heat_unlock >= self.heat_lock)
        {
            return Err(EquipmentError::Invalid(format!(
                "{}: invalid heat hysteresis or cooling",
                self.id
            )));
        }
        if self.range_curve.iter().any(|knot| {
            !knot.distance_m.is_finite()
                || knot.distance_m < 0.0
                || !knot.damage.is_finite()
                || knot.damage < 0.0
        }) || self
            .range_curve
            .windows(2)
            .any(|w| w[1].distance_m <= w[0].distance_m)
        {
            return Err(EquipmentError::Invalid(format!(
                "{}: invalid range curve",
                self.id
            )));
        }
        if [
            self.hip_spread_tan,
            self.aim_spread_tan,
            self.hearing_range_m,
        ]
        .iter()
        .any(|x| !x.is_finite() || *x < 0.0)
            || self.fire_modes.iter().any(|mode| {
                matches!(
                    mode,
                    FireMode::Burst { count: 0, .. }
                        | FireMode::Charge { max_ticks: 0 }
                        | FireMode::MeleeSwing {
                            active_ticks: 0,
                            ..
                        }
                        | FireMode::Throw { fuse_ticks: 0 }
                )
            })
        {
            return Err(EquipmentError::Invalid(format!(
                "{}: invalid spread, hearing range, or fire mode",
                self.id
            )));
        }
        match self.reload {
            ReloadMode::Magazine {
                duration_ticks,
                commit_tick,
            } if duration_ticks == 0 || commit_tick > duration_ticks => {
                return Err(EquipmentError::Invalid(format!(
                    "{}: invalid magazine reload timing",
                    self.id
                )));
            }
            ReloadMode::PerShell { ticks_per_shell: 0 } => {
                return Err(EquipmentError::Invalid(format!(
                    "{}: invalid shell reload timing",
                    self.id
                )));
            }
            _ => {}
        }
        Ok(())
    }

    /// Evaluates piecewise-linear range curve clamped at endpoints (`docs/logic/14.3`).
    pub fn damage_at_distance(&self, distance_m: f32) -> f32 {
        if self.range_curve.is_empty() || !distance_m.is_finite() {
            return 0.0;
        }
        if distance_m <= self.range_curve[0].distance_m {
            return self.range_curve[0].damage.max(0.0);
        }
        for w in self.range_curve.windows(2) {
            if distance_m <= w[1].distance_m {
                let t =
                    (distance_m - w[0].distance_m) / (w[1].distance_m - w[0].distance_m).max(1e-6);
                return (w[0].damage + (w[1].damage - w[0].damage) * t).max(0.0);
            }
        }
        self.range_curve.last().unwrap().damage.max(0.0)
    }
}

/// Validates uniqueness across a full catalog with zero hard-coded ceiling (`14.5`).
pub fn validate_catalog(
    defs: &[EquipmentDef],
    max_events_per_tick: u32,
    tick_hz: u32,
) -> Result<(), EquipmentError> {
    let mut seen = BTreeSet::new();
    for d in defs {
        if !seen.insert(d.id.as_str()) {
            return Err(EquipmentError::Invalid(format!(
                "duplicate equipment ID '{}'",
                d.id
            )));
        }
        d.validate(max_events_per_tick, tick_hz)?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn base_gun(
    id: &str,
    family: WeaponFamily,
    slot: u8,
    mode: FireMode,
    mag: u32,
    res: u32,
    rpm: u32,
    dmg: f32,
) -> EquipmentDef {
    EquipmentDef {
        id: id.into(),
        family,
        slot,
        cost: 100,
        fire_modes: vec![mode],
        mag_capacity: mag,
        max_reserve: res,
        rpm,
        draw_ticks: 10,
        cycle_ticks: 0,
        pellets: 1,
        hip_spread_tan: 0.02,
        aim_spread_tan: 0.005,
        range_curve: vec![
            RangeKnot {
                distance_m: 10.0,
                damage: dmg,
            },
            RangeKnot {
                distance_m: 60.0,
                damage: dmg * 0.5,
            },
        ],
        zoom_steps: vec![1.0, 1.5],
        has_muzzle_socket: true,
        hearing_range_m: 45.0,
        reload: ReloadMode::Magazine {
            duration_ticks: 90,
            commit_tick: 60,
        },
        heat_per_shot: 0.0,
        heat_cool_per_tick: 0.0,
        heat_lock: 1.0,
        heat_unlock: 0.3,
    }
}

/// Returns all 24 reference firearm records (`P1–P4`, `A1–A5`, `S1–S4`, `L1–L3`, `R1–R4`, `H1–H4`)
/// plus `Punch`, `Knife`, and `Frag`/`Smoke`/`Flash` throwables (`docs/logic/14.5`).
pub fn reference_catalog() -> Vec<EquipmentDef> {
    let mut list = vec![
        // Pistols (P1–P4)
        base_gun(
            "P1",
            WeaponFamily::Pistol,
            1,
            FireMode::SemiAuto,
            15,
            60,
            420,
            22.0,
        ),
        {
            let mut d = base_gun(
                "P2",
                WeaponFamily::Pistol,
                1,
                FireMode::SemiAuto,
                7,
                35,
                180,
                48.0,
            );
            d.cycle_ticks = 18;
            d
        },
        base_gun(
            "P3",
            WeaponFamily::Pistol,
            1,
            FireMode::Burst {
                count: 3,
                reset_ticks: 12,
            },
            18,
            72,
            900,
            18.0,
        ),
        {
            let mut d = base_gun(
                "P4",
                WeaponFamily::Pistol,
                1,
                FireMode::SemiAuto,
                12,
                48,
                360,
                20.0,
            );
            d.hearing_range_m = 14.0;
            d
        },
        // Assault rifles (A1–A5)
        base_gun(
            "A1",
            WeaponFamily::AssaultRifle,
            0,
            FireMode::Automatic,
            30,
            120,
            660,
            26.0,
        ),
        base_gun(
            "A2",
            WeaponFamily::AssaultRifle,
            0,
            FireMode::Burst {
                count: 3,
                reset_ticks: 16,
            },
            30,
            120,
            800,
            28.0,
        ),
        {
            let mut d = base_gun(
                "A3",
                WeaponFamily::AssaultRifle,
                0,
                FireMode::Automatic,
                20,
                80,
                450,
                38.0,
            );
            d.cycle_ticks = 4;
            d
        },
        base_gun(
            "A4",
            WeaponFamily::AssaultRifle,
            0,
            FireMode::Automatic,
            30,
            120,
            800,
            21.0,
        ),
        {
            let mut d = base_gun(
                "A5",
                WeaponFamily::AssaultRifle,
                0,
                FireMode::Automatic,
                30,
                120,
                720,
                25.0,
            );
            d.fire_modes.push(FireMode::Burst {
                count: 2,
                reset_ticks: 10,
            });
            d.fire_modes.push(FireMode::SemiAuto);
            d
        },
        // SMGs (S1–S4)
        {
            let mut d = base_gun(
                "S1",
                WeaponFamily::Smg,
                0,
                FireMode::Automatic,
                25,
                100,
                780,
                19.0,
            );
            d.draw_ticks = 4;
            d
        },
        base_gun(
            "S2",
            WeaponFamily::Smg,
            0,
            FireMode::Automatic,
            30,
            150,
            1000,
            16.0,
        ),
        base_gun(
            "S3",
            WeaponFamily::Smg,
            0,
            FireMode::Automatic,
            50,
            150,
            750,
            17.0,
        ),
        {
            let mut d = base_gun(
                "S4",
                WeaponFamily::Smg,
                0,
                FireMode::Automatic,
                28,
                112,
                820,
                18.0,
            );
            d.hearing_range_m = 18.0;
            d
        },
        // LMGs (L1–L3)
        {
            let mut d = base_gun(
                "L1",
                WeaponFamily::Lmg,
                0,
                FireMode::Automatic,
                100,
                200,
                580,
                28.0,
            );
            d.reload = ReloadMode::Magazine {
                duration_ticks: 240,
                commit_tick: 190,
            };
            d
        },
        base_gun(
            "L2",
            WeaponFamily::Lmg,
            0,
            FireMode::Automatic,
            60,
            180,
            620,
            26.0,
        ),
        {
            let mut d = base_gun(
                "L3",
                WeaponFamily::Lmg,
                0,
                FireMode::Automatic,
                200,
                200,
                750,
                24.0,
            );
            d.heat_per_shot = 0.08;
            d.heat_cool_per_tick = 0.015;
            d.heat_lock = 1.0;
            d.heat_unlock = 0.3;
            d
        },
        // Precision rifles (R1–R4)
        {
            let mut d = base_gun(
                "R1",
                WeaponFamily::PrecisionRifle,
                0,
                FireMode::SemiAuto,
                5,
                25,
                50,
                100.0,
            );
            d.cycle_ticks = 45;
            d.zoom_steps = vec![1.0, 4.0];
            d
        },
        {
            let mut d = base_gun(
                "R2",
                WeaponFamily::PrecisionRifle,
                0,
                FireMode::SemiAuto,
                10,
                40,
                240,
                55.0,
            );
            d.cycle_ticks = 10;
            d.zoom_steps = vec![1.0, 2.0];
            d
        },
        {
            let mut d = base_gun(
                "R3",
                WeaponFamily::PrecisionRifle,
                0,
                FireMode::SemiAuto,
                5,
                20,
                45,
                110.0,
            );
            d.zoom_steps = vec![6.0];
            d
        },
        {
            let mut d = base_gun(
                "R4",
                WeaponFamily::PrecisionRifle,
                0,
                FireMode::SemiAuto,
                5,
                20,
                45,
                115.0,
            );
            d.zoom_steps = vec![1.0, 2.0, 4.0, 8.0];
            d
        },
        // Shotguns (H1–H4)
        {
            let mut d = base_gun(
                "H1",
                WeaponFamily::Shotgun,
                0,
                FireMode::SemiAuto,
                5,
                25,
                75,
                14.0,
            );
            d.pellets = 8;
            d.cycle_ticks = 30;
            d.reload = ReloadMode::PerShell {
                ticks_per_shell: 24,
            };
            d
        },
        {
            let mut d = base_gun(
                "H2",
                WeaponFamily::Shotgun,
                0,
                FireMode::SemiAuto,
                6,
                30,
                180,
                12.0,
            );
            d.pellets = 8;
            d
        },
        {
            let mut d = base_gun(
                "H3",
                WeaponFamily::Shotgun,
                0,
                FireMode::SemiAuto,
                2,
                24,
                150,
                16.0,
            );
            d.pellets = 10;
            d.reload = ReloadMode::PerShell {
                ticks_per_shell: 28,
            };
            d
        },
        {
            let mut d = base_gun(
                "H4",
                WeaponFamily::Shotgun,
                0,
                FireMode::SemiAuto,
                8,
                32,
                200,
                11.0,
            );
            d.pellets = 7;
            d
        },
        // Melee & Throwables
        {
            let mut d = base_gun(
                "Punch",
                WeaponFamily::Melee,
                2,
                FireMode::MeleeSwing {
                    windup_ticks: 4,
                    active_ticks: 6,
                },
                0,
                0,
                120,
                25.0,
            );
            d.reload = ReloadMode::None;
            d.hearing_range_m = 6.0;
            d
        },
        {
            let mut d = base_gun(
                "Knife",
                WeaponFamily::Melee,
                2,
                FireMode::MeleeSwing {
                    windup_ticks: 3,
                    active_ticks: 5,
                },
                0,
                0,
                140,
                50.0,
            );
            d.reload = ReloadMode::None;
            d.hearing_range_m = 5.0;
            d
        },
        {
            let mut d = base_gun(
                "Frag",
                WeaponFamily::Throwable,
                3,
                FireMode::Throw { fuse_ticks: 150 },
                1,
                2,
                60,
                100.0,
            );
            d.reload = ReloadMode::None;
            d
        },
        {
            let mut d = base_gun(
                "Smoke",
                WeaponFamily::Throwable,
                3,
                FireMode::Throw { fuse_ticks: 120 },
                1,
                2,
                60,
                0.0,
            );
            d.reload = ReloadMode::None;
            d
        },
        {
            let mut d = base_gun(
                "Flash",
                WeaponFamily::Throwable,
                3,
                FireMode::Throw { fuse_ticks: 90 },
                1,
                2,
                60,
                0.0,
            );
            d.reload = ReloadMode::None;
            d
        },
    ];
    list.shrink_to_fit();
    list
}

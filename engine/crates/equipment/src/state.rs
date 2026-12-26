//! Equipped weapon instance lifecycle, exact rational cadence, magazine/per-shell reload,
//! and heat lock hysteresis including while stowed (`docs/logic/14.1`, `14.2`).

use crate::catalog::{EquipmentDef, FireMode, ReloadMode};
use rg_infra::time::RationalCadence;

/// Live weapon action stage (`docs/logic/14.1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponStage {
    /// Inactive inside inventory.
    Stowed,
    /// Drawing toward ready.
    Drawing {
        /// Tick when ready completes.
        ready_at_tick: u64,
    },
    /// Ready for aim, reload, mode switch, or attack.
    Ready,
    /// Recovering / bolt / pump cycle before next shot.
    Cycling {
        /// Tick when cycle ends.
        ready_at_tick: u64,
    },
    /// Reloading magazine or per-shell.
    Reloading {
        /// Start tick of current reload milestone.
        next_milestone_tick: u64,
        /// End tick for magazine reloads.
        end_tick: u64,
        /// Unique reload occurrence ID.
        milestone_id: u64,
    },
    /// Stowing away.
    Stowing,
}

/// Live mutable instance of one weapon (`docs/logic/14.1`, `14.2`).
#[derive(Debug, Clone)]
pub struct EquippedInstance {
    /// Immutable definition ID.
    pub def_id: String,
    /// Instance generation (bumped on replace/discard so old work cancels cleanly).
    pub instance_gen: u32,
    /// Loaded rounds in magazine or chambers.
    pub magazine: u32,
    /// Reserve ammunition pool.
    pub reserve: u32,
    /// Selected fire-mode index into `def.fire_modes`.
    pub mode_idx: usize,
    /// Current action stage.
    pub stage: WeaponStage,
    /// Exact rational cadence scheduler (never banks missed shots).
    pub cadence: RationalCadence,
    /// Current heat level (`0.0..`).
    pub heat: f32,
    /// Whether heat lockout is currently active.
    pub overheated: bool,
    /// Active zoom step index.
    pub zoom_idx: usize,
    /// Trigger hold requirement for semi-auto / burst / charge.
    trigger_latched: bool,
    requires_fresh_press: bool,
    charge_started_tick: Option<u64>,
    reload_committed: bool,
    reload_occurrence: u64,
    /// Charge duration of the last accepted shot, capped at the authored maximum.
    pub last_shot_charge_ticks: u16,
    /// Remaining burst shots scheduled.
    burst_remaining: u8,
    /// Inter-burst lockout tick.
    burst_reset_tick: u64,
    /// Last tick when heat cooling was applied (supports stowed cooling!).
    last_cool_tick: u64,
    /// Monotonic shot occurrence counter.
    pub shot_occurrence: u64,
}

impl EquippedInstance {
    /// Creates an instance starting in `Ready` with full magazine and reserve.
    pub fn new(def: &EquipmentDef, instance_gen: u32, tick_hz: u32) -> Self {
        Self {
            def_id: def.id.clone(),
            instance_gen,
            magazine: def.mag_capacity,
            reserve: def.max_reserve,
            mode_idx: 0,
            stage: WeaponStage::Ready,
            cadence: RationalCadence::new(tick_hz, def.rpm)
                .unwrap_or_else(|_| RationalCadence::new(60, 60).unwrap()),
            heat: 0.0,
            overheated: false,
            zoom_idx: 0,
            trigger_latched: false,
            requires_fresh_press: false,
            charge_started_tick: None,
            reload_committed: false,
            reload_occurrence: 0,
            last_shot_charge_ticks: 0,
            burst_remaining: 0,
            burst_reset_tick: 0,
            last_cool_tick: 0,
            shot_occurrence: 0,
        }
    }

    /// Applies elapsed-tick heat cooling (works identically while active or stowed — `14.2`).
    pub fn cool_to_tick(&mut self, def: &EquipmentDef, tick: u64) {
        let elapsed = tick.saturating_sub(self.last_cool_tick);
        self.last_cool_tick = self.last_cool_tick.max(tick);
        if def.heat_per_shot <= 0.0 || elapsed == 0 {
            return;
        }
        self.heat = (self.heat - def.heat_cool_per_tick * elapsed as f32).max(0.0);
        if self.overheated && self.heat < def.heat_unlock {
            self.overheated = false;
        }
    }

    /// Starts drawing this weapon while preserving any longer cycle cooldown (`14.1`).
    pub fn begin_draw(&mut self, def: &EquipmentDef, tick: u64) {
        self.cool_to_tick(def, tick);
        let cycle_floor = match self.stage {
            WeaponStage::Drawing { ready_at_tick } | WeaponStage::Cycling { ready_at_tick } => {
                ready_at_tick
            }
            _ => tick,
        };
        let draw_ready = tick
            .saturating_add(u64::from(def.draw_ticks))
            .max(cycle_floor);
        self.stage = if draw_ready <= tick {
            WeaponStage::Ready
        } else {
            WeaponStage::Drawing {
                ready_at_tick: draw_ready,
            }
        };
        self.burst_remaining = 0;
        self.trigger_latched = false;
        self.charge_started_tick = None;
    }

    /// Starts reloading iff reserve available and magazine below capacity (`14.1`, `14.2`).
    pub fn begin_reload(&mut self, def: &EquipmentDef, tick: u64) -> bool {
        if self.magazine >= def.mag_capacity || self.reserve == 0 {
            return false;
        }
        if self.stage != WeaponStage::Ready {
            return false;
        }
        let milestone_id = self.reload_occurrence.saturating_add(1);
        self.stage = match def.reload {
            ReloadMode::Magazine {
                duration_ticks,
                commit_tick,
            } => WeaponStage::Reloading {
                next_milestone_tick: tick.saturating_add(u64::from(commit_tick)),
                end_tick: tick.saturating_add(u64::from(duration_ticks)),
                milestone_id,
            },
            ReloadMode::PerShell { ticks_per_shell } => {
                let first = tick.saturating_add(u64::from(ticks_per_shell));
                WeaponStage::Reloading {
                    next_milestone_tick: first,
                    end_tick: first,
                    milestone_id,
                }
            }
            ReloadMode::None => return false,
        };
        self.reload_occurrence = milestone_id;
        self.reload_committed = false;
        self.charge_started_tick = None;
        self.burst_remaining = 0;
        true
    }

    /// Cancels a reload cleanly (uncommitted transfer stays unspent; committed shells stay spent — `14.2`).
    pub fn cancel_reload(&mut self) {
        if matches!(self.stage, WeaponStage::Reloading { .. }) {
            self.stage = WeaponStage::Ready;
        }
    }

    /// Switches selectable fire mode only when ready (`14.2`, A5 rule).
    pub fn cycle_fire_mode(&mut self, def: &EquipmentDef) -> bool {
        if def.fire_modes.len() <= 1 || self.stage != WeaponStage::Ready || self.burst_remaining > 0
        {
            return false;
        }
        self.mode_idx = (self.mode_idx + 1) % def.fire_modes.len();
        self.requires_fresh_press = true;
        self.trigger_latched = false;
        self.charge_started_tick = None;
        true
    }

    /// Advances milestones and evaluates one fire attempt using `14.1`/`14.2` tie rules.
    /// Returns `Some(shot_occurrence)` iff a shot is accepted and debited this tick.
    pub fn tick(
        &mut self,
        def: &EquipmentDef,
        tick: u64,
        trigger_pressed: bool,
        trigger_held: bool,
        trigger_canceled: bool,
    ) -> Option<u64> {
        self.cool_to_tick(def, tick);

        // Forced cancellation clears latches/bursts without firing release attacks.
        if trigger_canceled {
            self.trigger_latched = false;
            self.burst_remaining = 0;
            self.charge_started_tick = None;
            self.requires_fresh_press = true;
            self.cancel_reload();
        }

        // Advance stage milestones before accepting new requests.
        match self.stage {
            WeaponStage::Drawing { ready_at_tick } | WeaponStage::Cycling { ready_at_tick } => {
                if tick >= ready_at_tick {
                    self.stage = WeaponStage::Ready;
                }
            }
            WeaponStage::Reloading {
                next_milestone_tick,
                end_tick,
                milestone_id,
            } => match def.reload {
                ReloadMode::Magazine { .. } => {
                    if !self.reload_committed && tick >= next_milestone_tick {
                        let move_n = def
                            .mag_capacity
                            .saturating_sub(self.magazine)
                            .min(self.reserve);
                        self.magazine += move_n;
                        self.reserve -= move_n;
                        self.reload_committed = true;
                    }
                    if tick >= end_tick {
                        self.stage = WeaponStage::Ready;
                    }
                }
                ReloadMode::PerShell { ticks_per_shell } => {
                    if tick >= next_milestone_tick
                        && self.magazine < def.mag_capacity
                        && self.reserve > 0
                    {
                        self.magazine += 1;
                        self.reserve -= 1;
                        if self.magazine < def.mag_capacity && self.reserve > 0 {
                            let next = tick.saturating_add(u64::from(ticks_per_shell));
                            self.reload_occurrence = milestone_id.saturating_add(1);
                            self.stage = WeaponStage::Reloading {
                                next_milestone_tick: next,
                                end_tick: next,
                                milestone_id: self.reload_occurrence,
                            };
                        } else {
                            self.stage = WeaponStage::Ready;
                        }
                    } else if self.magazine >= def.mag_capacity || self.reserve == 0 {
                        self.stage = WeaponStage::Ready;
                    }
                }
                ReloadMode::None => self.stage = WeaponStage::Ready,
            },
            WeaponStage::Ready | WeaponStage::Stowed | WeaponStage::Stowing => {}
        }

        if !trigger_held {
            self.trigger_latched = false;
        }
        if trigger_canceled || self.stage != WeaponStage::Ready || self.overheated {
            self.charge_started_tick = None;
            return None;
        }
        if self.requires_fresh_press && !trigger_pressed {
            return None;
        }
        self.requires_fresh_press = false;

        let mode = *def.fire_modes.get(self.mode_idx)?;
        let mut charge_ticks = 0;
        let wants_shot = match mode {
            FireMode::SemiAuto | FireMode::MeleeSwing { .. } | FireMode::Throw { .. } => {
                trigger_pressed && !self.trigger_latched
            }
            FireMode::Automatic => trigger_held || trigger_pressed,
            FireMode::Burst { count, .. } => {
                if self.burst_remaining > 0 {
                    true
                } else if trigger_pressed && !self.trigger_latched && tick >= self.burst_reset_tick
                {
                    self.burst_remaining = count;
                    self.trigger_latched = true;
                    true
                } else {
                    false
                }
            }
            FireMode::Charge { max_ticks } => {
                if trigger_pressed && trigger_held {
                    self.charge_started_tick.get_or_insert(tick);
                }
                if trigger_held {
                    return None;
                }
                let started = self.charge_started_tick.take()?;
                charge_ticks = tick.saturating_sub(started).min(u64::from(max_ticks)) as u16;
                true
            }
        };
        if !wants_shot {
            return None;
        }
        if matches!(
            mode,
            FireMode::SemiAuto | FireMode::MeleeSwing { .. } | FireMode::Throw { .. }
        ) {
            self.trigger_latched = true;
        }
        if def.mag_capacity > 0 && self.magazine == 0 {
            self.burst_remaining = 0;
            return None; // Empty: caller emits dry-fire cue only.
        }
        if !self.cadence.try_fire(tick) {
            return None;
        }

        if def.mag_capacity > 0 {
            self.magazine -= 1;
        }
        self.shot_occurrence = self.shot_occurrence.saturating_add(1);
        self.last_shot_charge_ticks = charge_ticks;
        if def.heat_per_shot > 0.0 {
            self.heat += def.heat_per_shot;
            if self.heat >= def.heat_lock {
                self.overheated = true;
                self.burst_remaining = 0;
                if let FireMode::Burst { reset_ticks, .. } = mode {
                    self.burst_reset_tick = tick.saturating_add(u64::from(reset_ticks));
                }
            }
        }
        if let FireMode::Burst { reset_ticks, .. } = mode {
            self.burst_remaining = self.burst_remaining.saturating_sub(1);
            if self.burst_remaining == 0 || (def.mag_capacity > 0 && self.magazine == 0) {
                self.burst_remaining = 0;
                self.burst_reset_tick = tick.saturating_add(u64::from(reset_ticks));
            }
        }
        if def.cycle_ticks > 0 {
            self.stage = WeaponStage::Cycling {
                ready_at_tick: tick.saturating_add(u64::from(def.cycle_ticks)),
            };
        }
        Some(self.shot_occurrence)
    }
}

#[cfg(test)]
mod recovery_tests {
    use super::*;

    #[test]
    fn drawing_twice_preserves_cycle_floor() {
        let mut def = crate::catalog::reference_catalog().remove(0);
        def.draw_ticks = 2;
        let mut weapon = EquippedInstance::new(&def, 1, 60);
        weapon.stage = WeaponStage::Cycling { ready_at_tick: 100 };
        weapon.begin_draw(&def, 5);
        weapon.begin_draw(&def, 6);
        weapon.tick(&def, 99, false, false, false);
        assert_eq!(weapon.stage, WeaponStage::Drawing { ready_at_tick: 100 });
        weapon.tick(&def, 100, false, false, false);
        assert_eq!(weapon.stage, WeaponStage::Ready);
    }
}

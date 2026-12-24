//! Spawn scoring (`2*enemy_safety + teammate_proximity - 2*death_exposure`), simultaneous
//! volume reservation, and protected fallback rooms (`docs/logic/16.2`).

use crate::ModeError;
use glam::Vec3;
use rg_core::{SeatId, TeamId};
use std::collections::BTreeSet;

/// Authored spawn anchor evaluated at respawn time (`16.2`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpawnPoint {
    /// Stable spawn point ID.
    pub id: u32,
    /// Optional team restriction (`None` for FFA / shared).
    pub team: Option<TeamId>,
    /// World feet position in meters.
    pub position: Vec3,
    /// Whether this anchor is a protected fallback room.
    pub is_fallback: bool,
    /// Last tick used (least-recently-used breaks score ties).
    pub last_used_tick: u64,
    /// Clear of geometry/capsule overlap.
    pub clear: bool,
    /// Visible to an enemy sightline right now.
    pub enemy_sightline: bool,
    /// Normalized safety score `[0, 1]` from nearest-enemy path distance.
    pub enemy_safety: f32,
    /// Normalized proximity `[0, 1]` to living teammates outside personal space.
    pub teammate_proximity: f32,
    /// Normalized recent-death exposure `[0, 1]` decayed by time and distance.
    pub death_exposure: f32,
}

/// Active spawn selection coordinator reserving chosen points within one tick (`16.2`).
#[derive(Debug, Default)]
pub struct SpawnSelector {
    reserved_this_tick: BTreeSet<u32>,
}

impl SpawnSelector {
    /// Clears per-tick volume reservations at the end of Phase 5 barrier.
    pub fn begin_tick(&mut self) {
        self.reserved_this_tick.clear();
    }

    /// Selects and reserves the best safe spawn for `seat`, omitting teammate weight in FFA.
    /// Falls back to a clear `is_fallback` point only when no normal spawn is safe.
    pub fn select(
        &mut self,
        points: &mut [SpawnPoint],
        team: Option<TeamId>,
        is_ffa: bool,
        tick: u64,
        _seat: SeatId,
    ) -> Result<u32, ModeError> {
        let pick_from = |allow_fallback: bool, reserved: &BTreeSet<u32>| -> Option<usize> {
            points
                .iter()
                .enumerate()
                .filter(|(_, p)| {
                    p.clear
                        && !p.enemy_sightline
                        && p.is_fallback == allow_fallback
                        && !reserved.contains(&p.id)
                        && (is_ffa || p.team.is_none() || p.team == team)
                })
                .max_by(|(_, a), (_, b)| {
                    let score = |p: &SpawnPoint| {
                        let safe = |v: f32| {
                            if v.is_finite() {
                                v.clamp(0.0, 1.0)
                            } else {
                                0.0
                            }
                        };
                        let tm = if is_ffa {
                            0.0
                        } else {
                            safe(p.teammate_proximity)
                        };
                        let exposure = if p.death_exposure.is_finite() {
                            p.death_exposure.clamp(0.0, 1.0)
                        } else {
                            1.0
                        };
                        2.0 * safe(p.enemy_safety) + tm - 2.0 * exposure
                    };
                    score(a)
                        .total_cmp(&score(b))
                        .then(b.last_used_tick.cmp(&a.last_used_tick))
                        .then(b.id.cmp(&a.id))
                })
                .map(|(idx, _)| idx)
        };

        let chosen = pick_from(false, &self.reserved_this_tick)
            .or_else(|| pick_from(true, &self.reserved_this_tick))
            .ok_or(ModeError::NoSafeSpawn)?;
        let id = points[chosen].id;
        points[chosen].last_used_tick = tick;
        self.reserved_this_tick.insert(id);
        Ok(id)
    }
}

/// Scheduled respawn entry ordered by `(due_tick, seat_id, retired_life_id)` (`16.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PendingRespawn {
    /// Earliest tick on which the actor may respawn.
    pub due_tick: u64,
    /// Seat awaiting replacement.
    pub seat: SeatId,
    /// Retired life generation prevented from duplicate spawn or stale hits.
    pub retired_life_id: u64,
}

/// Deterministic individual and wave respawn queue (`docs/logic/16.2`).
#[derive(Debug, Default, Clone)]
pub struct RespawnQueue {
    queue: BTreeSet<PendingRespawn>,
}

impl RespawnQueue {
    /// Enqueues a seat for individual respawn after `delay_ticks`.
    pub fn schedule_individual(
        &mut self,
        seat: SeatId,
        retired_life_id: u64,
        now_tick: u64,
        delay_ticks: u64,
    ) {
        self.queue.insert(PendingRespawn {
            due_tick: now_tick.saturating_add(delay_ticks),
            seat,
            retired_life_id,
        });
    }

    /// Enqueues a seat aligned to the next synchronized wave boundary.
    pub fn schedule_wave(
        &mut self,
        seat: SeatId,
        retired_life_id: u64,
        now_tick: u64,
        wave_period_ticks: u64,
    ) {
        let period = wave_period_ticks.max(1);
        let due_tick = now_tick.saturating_add(period - now_tick % period);
        self.queue.insert(PendingRespawn {
            due_tick,
            seat,
            retired_life_id,
        });
    }

    /// Pops all respawns due at or before `tick` in deterministic order.
    pub fn pop_due(&mut self, tick: u64) -> Vec<PendingRespawn> {
        let mut due = Vec::new();
        while let Some(&first) = self.queue.first() {
            if first.due_tick > tick {
                break;
            }
            self.queue.pop_first();
            due.push(first);
        }
        due
    }

    /// Clears pending respawns on round reset.
    pub fn clear(&mut self) {
        self.queue.clear();
    }
}

/// Exponentially decaying spatial death heatmap computing normalized `death_exposure` (`16.2`).
#[derive(Debug, Clone)]
pub struct ThreatFieldSpawnScorer {
    deaths: Vec<(u64, Vec3)>,
    half_life_ticks: f32,
    radius_m: f32,
}

impl ThreatFieldSpawnScorer {
    /// Creates a threat-field scorer with decay half-life and spatial influence radius.
    pub fn new(half_life_ticks: f32, radius_m: f32) -> Self {
        Self {
            deaths: Vec::new(),
            half_life_ticks: half_life_ticks.max(1.0),
            radius_m: radius_m.max(0.5),
        }
    }

    /// Records a confirmed elimination location (never uses undisclosed objectives).
    pub fn record_death(&mut self, tick: u64, pos: Vec3) {
        if pos.is_finite() {
            self.deaths.push((tick, pos));
        }
    }

    /// Evaluates normalized exposure in `[0.0, 1.0]` at `spawn_pos` and prunes old entries.
    pub fn evaluate_exposure(&mut self, now_tick: u64, spawn_pos: Vec3) -> f32 {
        let max_age = (self.half_life_ticks * 6.0) as u64;
        self.deaths
            .retain(|&(t, _)| now_tick.saturating_sub(t) <= max_age);
        let r2 = self.radius_m * self.radius_m;
        let mut sum = 0.0_f32;
        for &(t, p) in &self.deaths {
            let d2 = spawn_pos.distance_squared(p);
            if d2 < r2 {
                let age = now_tick.saturating_sub(t) as f32;
                let time_w = 0.5_f32.powf(age / self.half_life_ticks);
                let dist_w = 1.0 - (d2 / r2).sqrt();
                sum += time_w * dist_w;
            }
        }
        sum.clamp(0.0, 1.0)
    }
}

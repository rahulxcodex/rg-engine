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
                        let norm = |v: f32| if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 };
                        let tm = if is_ffa { 0.0 } else { norm(p.teammate_proximity) };
                        2.0 * norm(p.enemy_safety) + tm - 2.0 * norm(p.death_exposure)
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

//! Six reference roles, active ability rules, shared optical-depth obscuration,
//! and atomic 4v4 / 225-lineup roster reservation (`docs/logic/15.3`, `15.4`, `15.5`).

use crate::EffectsError;
use glam::Vec3;
use rg_core::{Obscurant, SeatId, TeamId, transmission};
use std::collections::{BTreeMap, BTreeSet};

/// Six example reusable role archetypes (`docs/logic/15.3`, `RG-Engine §14`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum RoleId {
    /// Tank: extra protection & frontal directional barrier.
    Guardian = 0,
    /// Logistics: extra carrying budget & bounded teammate supply transfer.
    Carrier = 1,
    /// Perception: directional scan excluding hidden objectives.
    Scout = 2,
    /// Recovery: interruptible ally heal channel (no revive/objective repair).
    Medic = 3,
    /// Control: temporary destructible crossing sensor.
    Engineer = 4,
    /// Mage: temporary bounded distortion field using shared smoke transmission.
    Arcanist = 5,
}

impl RoleId {
    /// All six reference roles.
    pub const ALL: [Self; 6] = [
        Self::Guardian,
        Self::Carrier,
        Self::Scout,
        Self::Medic,
        Self::Engineer,
        Self::Arcanist,
    ];
}

/// Checks whether a Guardian's frontal barrier blocks an incoming attack direction (`15.3`).
/// Side/rear attacks pass unimpeded (`dot <= 0.0`).
pub fn guardian_barrier_blocks(barrier_forward: Vec3, incoming_from_attacker: Vec3) -> bool {
    let Some(fwd) = barrier_forward.try_normalize() else {
        return false;
    };
    let Some(inc) = incoming_from_attacker.try_normalize() else {
        return false;
    };
    // Incoming attack vector points from target toward attacker; block if inside frontal hemisphere.
    fwd.dot(inc) > 0.0
}

/// Bounded Carrier supply transfer rejecting self-transfer, overdraw, and cap overflow (`15.3`).
pub fn carrier_transfer_supply(
    caster: SeatId,
    recipient: SeatId,
    caster_pool: &mut u32,
    recipient_count: &mut u32,
    recipient_cap: u32,
    amount: u32,
) -> Result<u32, EffectsError> {
    if caster == recipient {
        return Err(EffectsError::AbilityRejected("self-transfer forbidden"));
    }
    if amount == 0 || *caster_pool < amount {
        return Err(EffectsError::AbilityRejected(
            "insufficient carrier supply pool",
        ));
    }
    let space = recipient_cap.saturating_sub(*recipient_count);
    let moved = amount.min(space);
    if moved == 0 {
        return Err(EffectsError::AbilityRejected("recipient at hard item cap"));
    }
    *caster_pool -= moved;
    *recipient_count += moved;
    Ok(moved)
}

/// Checks whether an incoming segment intersects a finite oriented Guardian barrier face
/// from the protected frontal side (`15.3`).
pub fn guardian_face_blocks(
    barrier_center: Vec3,
    barrier_right: Vec3,
    barrier_up: Vec3,
    half_width: f32,
    half_height: f32,
    from: Vec3,
    to: Vec3,
) -> bool {
    let (Some(r), Some(u)) = (barrier_right.try_normalize(), barrier_up.try_normalize()) else {
        return false;
    };
    let n = r.cross(u);
    let Some(normal) = n.try_normalize() else {
        return false;
    };
    let d0 = (from - barrier_center).dot(normal);
    let d1 = (to - barrier_center).dot(normal);
    // Attack must originate strictly on the frontal side and cross the barrier plane.
    if d0 <= 0.0 || d1 > 0.0 {
        return false;
    }
    let denom = d0 - d1;
    if denom.abs() <= 1e-8 {
        return false;
    }
    let t = (d0 / denom).clamp(0.0, 1.0);
    let hit = from.lerp(to, t) - barrier_center;
    hit.dot(r).abs() <= half_width.max(0.0) && hit.dot(u).abs() <= half_height.max(0.0)
}

/// Scout directional cone scan filter that ALWAYS excludes Watchdog objective tags (`15.3`).
pub fn scout_scan_allows(
    scanner_pos: Vec3,
    scanner_fwd: Vec3,
    target_pos: Vec3,
    max_range_m: f32,
    min_dot: f32,
    is_hidden_objective: bool,
    has_line_of_sight: bool,
) -> bool {
    if is_hidden_objective
        || !has_line_of_sight
        || !max_range_m.is_finite()
        || max_range_m <= 0.0
        || !min_dot.is_finite()
    {
        return false;
    }
    let delta = target_pos - scanner_pos;
    let dist_sq = delta.length_squared();
    if !dist_sq.is_finite() || dist_sq <= 1e-6 || dist_sq > max_range_m * max_range_m {
        return false;
    }
    let Some(fwd) = scanner_fwd.try_normalize() else {
        return false;
    };
    fwd.dot(delta / dist_sq.sqrt()) >= min_dot
}

/// Shared obscuration volume evaluation reusing `rg_core::transmission` (`docs/logic/15.4`).
/// Identical across bots, disclosure checks, and minimum rendering mask (particles never matter!).
pub fn sight_visible_through_obscurants(
    volumes: &[Obscurant],
    from: Vec3,
    to: Vec3,
    visibility_threshold: f32,
) -> (bool, f32) {
    let t = transmission(volumes, from, to);
    (t >= visibility_threshold, t)
}

/// Atomic per-team roster reservation manager (`docs/logic/15.5`).
#[derive(Debug, Default)]
pub struct RosterSelector {
    unique_per_team: bool,
    locked: bool,
    picks: BTreeMap<(TeamId, SeatId), RoleId>,
}

impl RosterSelector {
    /// Creates a selector (uniqueness enforces max 1 of each role per team).
    pub const fn new(unique_per_team: bool) -> Self {
        Self {
            unique_per_team,
            locked: false,
            picks: BTreeMap::new(),
        }
    }

    /// Reserves `role` atomically in server order; releases old pick only on success (`15.5`).
    pub fn pick(&mut self, team: TeamId, seat: SeatId, role: RoleId) -> Result<(), EffectsError> {
        if self.locked {
            return Err(EffectsError::RoleRejected("roster already locked"));
        }
        if self.unique_per_team
            && self
                .picks
                .iter()
                .any(|(&(t, s), &r)| t == team && s != seat && r == role)
        {
            return Err(EffectsError::RoleRejected("role already reserved on team"));
        }
        self.picks.insert((team, seat), role);
        Ok(())
    }

    /// Auto-fills empty seats deterministically at timeout and locks roster (`15.5`).
    pub fn lock_with_autofill(&mut self, seats: &[(TeamId, SeatId)]) -> Result<(), EffectsError> {
        if self.locked {
            return Err(EffectsError::RoleRejected("roster is already locked"));
        }
        // Stage the roster so a failed fill leaves every reservation intact.
        let mut picks = self.picks.clone();
        let mut sorted = seats.to_vec();
        sorted.sort();
        for (team, seat) in sorted {
            if picks.contains_key(&(team, seat)) {
                continue;
            }
            let taken: BTreeSet<RoleId> = picks
                .iter()
                .filter_map(|(&(t, _), &r)| (t == team).then_some(r))
                .collect();
            let chosen = RoleId::ALL
                .into_iter()
                .find(|r| !self.unique_per_team || !taken.contains(r))
                .ok_or(EffectsError::RoleRejected(
                    "no legal roles remain for autofill",
                ))?;
            picks.insert((team, seat), chosen);
        }
        self.picks = picks;
        self.locked = true;
        Ok(())
    }

    /// Queries the reserved role for `seat`.
    pub fn role_of(&self, team: TeamId, seat: SeatId) -> Option<RoleId> {
        self.picks.get(&(team, seat)).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::batch::{CombatantState, DamageProposal, HealProposal, resolve_effect_batch};
    use crate::status::{StackPolicy, StatusEffect, StatusSet};
    use rg_core::EntityId;
    use rg_infra::math::DefensePool;

    #[test]
    fn worked_batch_15_1_exact_values_credit_and_dedup() {
        let victim = EntityId::new(1, 10);
        let a = EntityId::new(1, 1);
        let b = EntityId::new(1, 2);
        let initial = [CombatantState {
            id: victim,
            life_gen: 1,
            team: Some(TeamId(2)),
            alive: true,
            immune: false,
            pool: DefensePool {
                shield: 10,
                armor: 8,
                health: 20,
                armor_absorption_pct: 50,
            },
            max_health: 20,
            is_objective: false,
        }];
        let dmg = [
            DamageProposal {
                contact_id: 1,
                action_order: 1,
                contact_index: 0,
                source: a,
                source_team: Some(TeamId(1)),
                cause_action_id: 11,
                target: victim,
                target_gen: 1,
                amount: 18,
                is_objective: false,
            },
            DamageProposal {
                contact_id: 2,
                action_order: 2,
                contact_index: 0,
                source: b,
                source_team: Some(TeamId(1)),
                cause_action_id: 22,
                target: victim,
                target_gen: 1,
                amount: 22,
                is_objective: false,
            },
            // Duplicate contact B ignored!
            DamageProposal {
                contact_id: 2,
                action_order: 2,
                contact_index: 0,
                source: b,
                source_team: Some(TeamId(1)),
                cause_action_id: 22,
                target: victim,
                target_gen: 1,
                amount: 22,
                is_objective: false,
            },
        ];
        let heals = [HealProposal {
            target: victim,
            target_gen: 1,
            amount: 5,
            from_channel_caster: None,
        }];
        let res = resolve_effect_batch(&initial, &dmg, &heals, false);
        let st = res.states[&victim];
        assert_eq!(
            (st.pool.shield, st.pool.armor, st.pool.health, st.alive),
            (0, 0, 0, false)
        );
        assert_eq!(res.duplicate_contacts, 1);
        assert_eq!(res.eliminations.len(), 1);
        assert_eq!(res.eliminations[0].killer, b);
    }

    #[test]
    fn obscuration_15_4_and_status_exclusive_end_tick() {
        let s1 = Obscurant::sphere(Vec3::ZERO, 1.0, 0.2).unwrap(); // chord 2.0 * 0.2 = 0.4
        let s2 = Obscurant::sphere(Vec3::ZERO, 1.0, 0.3).unwrap(); // chord 2.0 * 0.3 = 0.6
        let (vis2, t2) = sight_visible_through_obscurants(
            &[s1, s2],
            Vec3::new(-2.0, 0.0, 0.0),
            Vec3::new(2.0, 0.0, 0.0),
            0.5,
        );
        assert!(!vis2 && (t2 - (-1.0f32).exp()).abs() < 1e-4);
        let (vis1, t1) = sight_visible_through_obscurants(
            &[s1],
            Vec3::new(-2.0, 0.0, 0.0),
            Vec3::new(2.0, 0.0, 0.0),
            0.5,
        );
        assert!(vis1 && (t1 - (-0.4f32).exp()).abs() < 1e-4);

        let mut set = StatusSet::default();
        set.apply(StatusEffect {
            def_id: 1,
            source_id: 1,
            priority: 1,
            flat_add: 5.0,
            mult: 1.0,
            expires_at_tick: 160,
            policy: StackPolicy::Unique,
        });
        assert_eq!(set.expire_at(159), 0);
        assert_eq!(set.expire_at(160), 1);
    }

    #[test]
    fn role_abilities_and_atomic_roster_lock() {
        assert!(guardian_barrier_blocks(Vec3::NEG_Z, Vec3::NEG_Z));
        assert!(!guardian_barrier_blocks(Vec3::NEG_Z, Vec3::X));
        assert!(!scout_scan_allows(
            Vec3::ZERO,
            Vec3::NEG_Z,
            Vec3::new(0.0, 0.0, -1.0),
            10.0,
            0.5,
            true,
            true
        ));

        let mut pool = 2;
        let mut recv = 1;
        assert!(carrier_transfer_supply(SeatId(1), SeatId(1), &mut pool, &mut recv, 3, 1).is_err());
        assert_eq!(
            carrier_transfer_supply(SeatId(1), SeatId(2), &mut pool, &mut recv, 3, 1).unwrap(),
            1
        );
        assert_eq!((pool, recv), (1, 2));

        let mut roster = RosterSelector::new(true);
        roster.pick(TeamId(1), SeatId(0), RoleId::Guardian).unwrap();
        assert!(roster.pick(TeamId(1), SeatId(1), RoleId::Guardian).is_err());
        roster
            .lock_with_autofill(&[(TeamId(1), SeatId(0)), (TeamId(1), SeatId(1))])
            .unwrap();
        assert_ne!(roster.role_of(TeamId(1), SeatId(1)), Some(RoleId::Guardian));
    }
}

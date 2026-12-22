//! Authoritative Phase 4 batch damage, protection order, credit/assists, channel interrupts,
//! and simultaneous lethal resolution (`docs/logic/15.1`).

use rg_core::{EntityId, TeamId};
use rg_infra::math::{DefensePool, apply_fixed_damage};
use std::collections::{BTreeMap, BTreeSet};

/// One deduplicable damage proposal gathered in Phase 3 (`15.1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DamageProposal {
    /// Unique contact/proposal ID (deduplicated before arithmetic).
    pub contact_id: u64,
    /// Action order key for deterministic sorting.
    pub action_order: u32,
    /// Contact sub-index within the action.
    pub contact_index: u16,
    /// Attacker source entity (kept even if dead after delayed throwable release).
    pub source: EntityId,
    /// Attacker team, if any.
    pub source_team: Option<TeamId>,
    /// Triggering action identifier (for Relay Rack attribution).
    pub cause_action_id: u64,
    /// Target entity ID.
    pub target: EntityId,
    /// Expected live generation of target (rejects stale hits after respawn!).
    pub target_gen: u32,
    /// Whole-unit damage amount (`>= 0`; negative rejected).
    pub amount: i64,
    /// Whether this target is a hidden objective (cannot be healed/repaired).
    pub is_objective: bool,
}

/// Queued healing proposal resolved strictly after damage & channel interrupts (`15.1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HealProposal {
    /// Target entity ID.
    pub target: EntityId,
    /// Expected live generation.
    pub target_gen: u32,
    /// Whole-unit healing amount (`>= 0`).
    pub amount: i64,
    /// Whether this heal originates from an interruptible channel.
    pub from_channel_caster: Option<EntityId>,
}

/// Authoritative combatant snapshot frozen at start of Phase 4.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CombatantState {
    /// Entity ID.
    pub id: EntityId,
    /// Live generation.
    pub life_gen: u32,
    /// Team affiliation.
    pub team: Option<TeamId>,
    /// Whether alive at start of batch.
    pub alive: bool,
    /// Whether immune via previously active barrier/immunity.
    pub immune: bool,
    /// Defense pools (shield, armor, health, absorption %).
    pub pool: DefensePool,
    /// Maximum health cap.
    pub max_health: i64,
    /// Hidden objective flag (cannot receive healing).
    pub is_objective: bool,
}

/// Committed elimination record emitted at most once per target generation (`15.1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EliminationFact {
    /// Retired target entity ID.
    pub victim: EntityId,
    /// Retired target generation.
    pub victim_gen: u32,
    /// Credited source entity (highest post-protection damage; ties: earliest contact, source ID).
    pub killer: EntityId,
    /// Credited action ID (highest damage from `killer`; ties: earliest contact).
    pub cause_action_id: u64,
    /// Assisting sources contributing damage within the batch.
    pub damage_contributors_count: usize,
}

/// Committed output of one Phase 4 effect batch.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct EffectBatchResult {
    /// Updated combatant states.
    pub states: BTreeMap<EntityId, CombatantState>,
    /// Eliminations emitted once per target generation.
    pub eliminations: Vec<EliminationFact>,
    /// Entities whose active channels were interrupted by losing shield/armor/health.
    pub interrupted_casters: BTreeSet<EntityId>,
    /// Ignored duplicate contact IDs.
    pub duplicate_contacts: usize,
}

/// Resolves an entire tick's damage and healing batch simultaneously (`docs/logic/15.1`).
/// Arrival order of proposals cannot alter final state, credit, or eliminations.
pub fn resolve_effect_batch(
    initial: &[CombatantState],
    damage_proposals: &[DamageProposal],
    heal_proposals: &[HealProposal],
    friendly_fire: bool,
) -> EffectBatchResult {
    let mut states: BTreeMap<EntityId, CombatantState> =
        initial.iter().copied().map(|s| (s.id, s)).collect();
    let mut contacts = BTreeMap::new();
    let mut dup_count = 0usize;
    for &proposal in damage_proposals {
        match contacts.entry(proposal.contact_id) {
            std::collections::btree_map::Entry::Vacant(slot) => {
                slot.insert(Some(proposal));
            }
            std::collections::btree_map::Entry::Occupied(mut slot) => {
                dup_count += 1;
                if *slot.get() != Some(proposal) {
                    slot.insert(None);
                }
            }
        }
    }

    let mut accepted = Vec::new();
    for p in contacts.into_values().flatten() {
        if p.amount < 0 {
            continue;
        }
        let Some(target) = states.get(&p.target) else {
            continue;
        };
        if !target.alive || target.life_gen != p.target_gen || target.immune {
            continue;
        }
        if !friendly_fire
            && p.source != p.target
            && target.team.is_some()
            && p.source_team == target.team
        {
            continue;
        }
        accepted.push(p);
    }
    accepted.sort_by_key(|p| (p.target, p.action_order, p.contact_index, p.contact_id));

    let mut interrupted_casters = BTreeSet::new();
    // Per target: map source -> (total_post_dmg, earliest_key, action_totals)
    type ContactOrder = (u32, u16, u64);
    type Contribution = (i128, ContactOrder);
    type ContribMap = BTreeMap<EntityId, (i128, ContactOrder, BTreeMap<u64, Contribution>)>;
    let mut contribs: BTreeMap<EntityId, ContribMap> = BTreeMap::new();

    for p in accepted {
        let target = states.get_mut(&p.target).unwrap();
        let bd = apply_fixed_damage(&mut target.pool, p.amount);
        if !target.is_objective && (bd.shield_lost > 0 || bd.armor_lost > 0 || bd.health_lost > 0) {
            interrupted_casters.insert(target.id);
        }
        let health_damage = i128::from(p.amount - bd.shield_lost - bd.armor_lost);
        if health_damage > 0 && p.source != p.target {
            let order_key = (p.action_order, p.contact_index, p.contact_id);
            let entry = contribs
                .entry(p.target)
                .or_default()
                .entry(p.source)
                .or_insert((0, order_key, BTreeMap::new()));
            entry.0 += health_damage;
            if order_key < entry.1 {
                entry.1 = order_key;
            }
            let act = entry.2.entry(p.cause_action_id).or_insert((0, order_key));
            act.0 += health_damage;
            if order_key < act.1 {
                act.1 = order_key;
            }
        }
    }

    // Determine eliminations before healing (healing cannot rescue a lethal batch!).
    let mut eliminations = Vec::new();
    for (&id, st) in states.iter_mut() {
        if st.alive && st.pool.health <= 0 {
            st.pool.health = 0;
            st.alive = false;
            if let Some(target_contribs) = contribs.get(&id)
                && let Some((&killer, (_, _, actions))) =
                    target_contribs
                        .iter()
                        .max_by(|(sa, (da, ka, _)), (sb, (db, kb, _))| {
                            da.cmp(db).then(kb.cmp(ka)).then(sb.cmp(sa))
                        })
            {
                let cause_action_id = actions
                    .iter()
                    .max_by(|(_, (da, ka)), (_, (db, kb))| da.cmp(db).then(kb.cmp(ka)))
                    .map(|(&aid, _)| aid)
                    .unwrap_or(0);
                eliminations.push(EliminationFact {
                    victim: id,
                    victim_gen: st.life_gen,
                    killer,
                    cause_action_id,
                    damage_contributors_count: target_contribs.len(),
                });
            }
        }
    }

    // Apply eligible healing strictly to survivors whose channel caster was NOT interrupted.
    for h in heal_proposals {
        if h.amount <= 0 {
            continue;
        }
        if let Some(caster) = h.from_channel_caster
            && (interrupted_casters.contains(&caster)
                || !states.get(&caster).is_some_and(|s| s.alive))
        {
            continue;
        }
        if let Some(st) = states.get_mut(&h.target)
            && st.alive
            && !st.is_objective
            && st.life_gen == h.target_gen
        {
            st.pool.health = st.pool.health.saturating_add(h.amount).min(st.max_health);
        }
    }

    EffectBatchResult {
        states,
        eliminations,
        interrupted_casters,
        duplicate_contacts: dup_count,
    }
}

/// Rolling-window damage contributor tracker for elimination assists (`15.1`).
#[derive(Debug, Default, Clone)]
pub struct AssistTracker {
    window_ticks: u64,
    // victim -> (attacker -> (last_hit_tick, accumulated_damage))
    entries: BTreeMap<EntityId, BTreeMap<EntityId, (u64, i64)>>,
}

impl AssistTracker {
    /// Creates an assist tracker retaining contributions for `window_ticks`.
    pub const fn new(window_ticks: u64) -> Self {
        Self {
            window_ticks,
            entries: BTreeMap::new(),
        }
    }

    /// Records positive post-protection damage dealt by `attacker` to `victim` at `tick`.
    pub fn record(&mut self, tick: u64, victim: EntityId, attacker: EntityId, damage: i64) {
        if damage <= 0 || victim == attacker {
            return;
        }
        let slot = self
            .entries
            .entry(victim)
            .or_default()
            .entry(attacker)
            .or_insert((tick, 0));
        if tick.saturating_sub(slot.0) > self.window_ticks {
            *slot = (tick, damage);
        } else {
            slot.0 = slot.0.max(tick);
            slot.1 = slot.1.saturating_add(damage);
        }
    }

    /// Consumes and returns sorted assisting attackers (excluding `killer`) meeting `min_damage`.
    pub fn take_assists(
        &mut self,
        tick: u64,
        victim: EntityId,
        killer: EntityId,
        min_damage: i64,
    ) -> Vec<EntityId> {
        let Some(map) = self.entries.remove(&victim) else {
            return Vec::new();
        };
        map.into_iter()
            .filter_map(|(attacker, (last_tick, dmg))| {
                (attacker != killer
                    && tick.saturating_sub(last_tick) <= self.window_ticks
                    && dmg >= min_damage)
                    .then_some(attacker)
            })
            .collect()
    }

    /// Clears all tracked contributions (e.g., on round reset).
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

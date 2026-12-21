//! Attribute combining and status stacking policies with exclusive end-tick expiry (`15.2`).

use std::collections::BTreeMap;

/// Stacking policy when a matching status ID is re-applied (`docs/logic/15.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StackPolicy {
    /// Ignore while active unless `refresh_on_match` is true.
    Unique,
    /// Keep one magnitude and refresh expiration tick.
    Refresh,
    /// Stack independently up to `max_stacks`.
    Stack {
        /// Maximum simultaneous stacks.
        max_stacks: usize,
    },
    /// Replace lower priority (ties: stable definition & source ID).
    Replace,
}

/// Active status/modifier record with exclusive `expires_at_tick` (`[start, start + duration)`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StatusEffect {
    /// Definition ID.
    pub def_id: u32,
    /// Source entity ID.
    pub source_id: u64,
    /// Priority (higher wins for `Replace`).
    pub priority: i16,
    /// Flat additive delta.
    pub flat_add: f32,
    /// Multiplicative scale factor (`1.0` = neutral).
    pub mult: f32,
    /// Exclusive expiration tick (`start + duration`; active iff `tick < expires_at_tick`).
    pub expires_at_tick: u64,
    /// Stacking rule.
    pub policy: StackPolicy,
}

/// Per-actor status registry supporting exact recomputation and round reset (`15.2`).
#[derive(Debug, Default, Clone)]
pub struct StatusSet {
    active: BTreeMap<u32, Vec<StatusEffect>>,
}

impl StatusSet {
    /// Applies `effect` according to its [`StackPolicy`].
    pub fn apply(&mut self, effect: StatusEffect) -> bool {
        let list = self.active.entry(effect.def_id).or_default();
        match effect.policy {
            StackPolicy::Unique => {
                if !list.is_empty() {
                    return false;
                }
                list.push(effect);
                true
            }
            StackPolicy::Refresh => {
                if let Some(existing) = list.first_mut() {
                    existing.expires_at_tick = existing.expires_at_tick.max(effect.expires_at_tick);
                } else {
                    list.push(effect);
                }
                true
            }
            StackPolicy::Stack { max_stacks } => {
                if list.len() >= max_stacks {
                    return false;
                }
                list.push(effect);
                true
            }
            StackPolicy::Replace => {
                if let Some(existing) = list.first() {
                    let wins = (effect.priority, effect.def_id, effect.source_id)
                        > (existing.priority, existing.def_id, existing.source_id);
                    if !wins {
                        return false;
                    }
                    list[0] = effect;
                } else {
                    list.push(effect);
                }
                true
            }
        }
    }

    /// Expires all records where `tick >= expires_at_tick` (exclusive end tick — `15.2`).
    pub fn expire_at(&mut self, tick: u64) -> usize {
        let mut removed = 0usize;
        for list in self.active.values_mut() {
            let before = list.len();
            list.retain(|e| tick < e.expires_at_tick);
            removed += before - list.len();
        }
        self.active.retain(|_, list| !list.is_empty());
        removed
    }

    /// Recomputes final attribute strictly from active records: `((base + sum_flat) * prod_mult).clamp(min, max)`.
    pub fn compute_attribute(&self, base: f32, min_bound: f32, max_bound: f32) -> f32 {
        let mut flat = 0.0f32;
        let mut mult = 1.0f32;
        for list in self.active.values() {
            for e in list {
                flat += e.flat_add;
                mult *= e.mult;
            }
        }
        ((base + flat) * mult).clamp(min_bound, max_bound)
    }

    /// Clears all round-scoped statuses at reset.
    pub fn clear(&mut self) {
        self.active.clear();
    }
}

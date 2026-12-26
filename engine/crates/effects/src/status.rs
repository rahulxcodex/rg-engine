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
    /// Applies `effect` according to its [`StackPolicy`], rejecting non-finite modifiers.
    pub fn apply(&mut self, effect: StatusEffect) -> bool {
        if !effect.flat_add.is_finite() || !effect.mult.is_finite() {
            return false;
        }
        if matches!(effect.policy, StackPolicy::Stack { max_stacks: 0 }) {
            return false;
        }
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
                list.sort_by_key(|e| {
                    (
                        e.source_id,
                        e.priority,
                        e.expires_at_tick,
                        e.flat_add.to_bits(),
                        e.mult.to_bits(),
                    )
                });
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
        let mut flat = 0.0f64;
        let mut mult = 1.0f64;
        for list in self.active.values() {
            for e in list {
                flat += f64::from(e.flat_add);
                mult *= f64::from(e.mult);
            }
        }
        let val = ((f64::from(base) + flat) * mult) as f32;
        if !val.is_finite() {
            return base.clamp(min_bound, max_bound);
        }
        val.clamp(min_bound, max_bound)
    }

    /// Clears all round-scoped statuses at reset.
    pub fn clear(&mut self) {
        self.active.clear();
    }
}

/// Independent status buckets keyed by the host's attribute (including units).
#[derive(Debug, Default, Clone)]
pub struct AttributeStatuses(BTreeMap<u32, StatusSet>);

impl AttributeStatuses {
    /// Admit a status using the stack policy local to this attribute.
    pub fn apply(&mut self, attribute: u32, effect: StatusEffect) -> bool {
        let bucket = self.0.entry(attribute).or_default();
        let accepted = bucket.apply(effect);
        if bucket.active.is_empty() {
            self.0.remove(&attribute);
        }
        accepted
    }

    /// Rebuild the requested value without including modifiers of other units.
    pub fn value(&self, attribute: u32, base: f32, min: f32, max: f32) -> f32 {
        self.0.get(&attribute).map_or_else(
            || base.clamp(min, max),
            |set| set.compute_attribute(base, min, max),
        )
    }

    /// Remove expired stacks and return the number removed.
    pub fn expire_at(&mut self, tick: u64) -> usize {
        let count = self.0.values_mut().map(|set| set.expire_at(tick)).sum();
        self.0.retain(|_, set| !set.active.is_empty());
        count
    }

    /// End all modifiers owned by a retired source, preserving other grants.
    pub fn remove_source(&mut self, source: u64) {
        self.0.retain(|_, set| {
            set.active.retain(|_, stack| {
                stack.retain(|effect| effect.source_id != source);
                !stack.is_empty()
            });
            !set.active.is_empty()
        });
    }
}

/// Ordered attribute evaluation stage (`Base -> Add -> Mult -> Override`, GAS-style `15.2`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AttrOp {
    /// Replace the starting value before flat and multiplicative modifiers.
    Base {
        /// Higher priorities win.
        priority: i16,
        /// Stable tie breaker.
        source_id: u64,
        /// Starting value in attribute units.
        value: f32,
    },
    /// Additive delta applied to base value.
    Add(f32),
    /// Multiplicative factor applied after additive deltas.
    Mult(f32),
    /// Explicit override (highest priority, then source ID wins).
    Override {
        /// Priority tier.
        priority: i16,
        /// Stable source tie-breaker.
        source_id: u64,
        /// Replacement value.
        value: f32,
    },
}

/// Deterministic attribute modifier pipeline evaluated in canonical `Base -> Add -> Mult -> Override` order.
#[derive(Debug, Default, Clone)]
pub struct AttributeAggregator {
    bases: Vec<(i16, u64, f32)>,
    adds: Vec<f32>,
    mults: Vec<f32>,
    overrides: Vec<(i16, u64, f32)>,
}

impl AttributeAggregator {
    /// Adds one modifier operation (non-finite inputs are ignored).
    pub fn push(&mut self, op: AttrOp) {
        match op {
            AttrOp::Base {
                priority,
                source_id,
                value,
            } if value.is_finite() => self.bases.push((priority, source_id, value)),
            AttrOp::Add(v) if v.is_finite() => self.adds.push(v),
            AttrOp::Mult(v) if v.is_finite() => self.mults.push(v),
            AttrOp::Override {
                priority,
                source_id,
                value,
            } if value.is_finite() => self.overrides.push((priority, source_id, value)),
            _ => {}
        }
    }

    /// Evaluates the aggregated attribute value clamped into `[min_bound, max_bound]`.
    pub fn evaluate(&self, base: f32, min_bound: f32, max_bound: f32) -> f32 {
        if let Some(&(_, _, ov)) = self
            .overrides
            .iter()
            .max_by_key(|&&(prio, src, _)| (prio, src))
        {
            return ov.clamp(min_bound, max_bound);
        }
        let base = self
            .bases
            .iter()
            .max_by_key(|&&(priority, id, _)| (priority, id))
            .map_or(base, |&(_, _, v)| v);
        let add: f64 = self.adds.iter().map(|&v| f64::from(v)).sum();
        let mult: f64 = self.mults.iter().fold(1.0f64, |acc, &v| acc * f64::from(v));
        let val = ((f64::from(base) + add) * mult) as f32;
        if val.is_finite() {
            val.clamp(min_bound, max_bound)
        } else {
            base.clamp(min_bound, max_bound)
        }
    }
}

/// Lightweight ref-counted gameplay tag container (e.g., `"state.stunned"`, `"buff.shielded"`).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TagSet {
    counts: BTreeMap<String, u32>,
}

impl TagSet {
    /// Adds one reference to `tag`.
    pub fn add(&mut self, tag: impl Into<String>) {
        let entry = self.counts.entry(tag.into()).or_insert(0);
        *entry = entry.saturating_add(1);
    }

    /// Removes one reference to `tag`, deleting the key when the count hits zero.
    pub fn remove(&mut self, tag: &str) {
        if let Some(count) = self.counts.get_mut(tag) {
            if *count <= 1 {
                self.counts.remove(tag);
            } else {
                *count -= 1;
            }
        }
    }

    /// Returns `true` if `tag` currently has at least one active reference.
    pub fn has(&self, tag: &str) -> bool {
        self.counts.contains_key(tag)
    }

    /// Returns `true` if `tag` or any child tag prefixed with `"{prefix}."` is active.
    pub fn has_prefix(&self, prefix: &str) -> bool {
        self.counts.keys().any(|k| {
            k == prefix || (k.starts_with(prefix) && k.as_bytes().get(prefix.len()) == Some(&b'.'))
        })
    }

    /// Clears all active tags.
    pub fn clear(&mut self) {
        self.counts.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_rejects_nan_and_aggregator_orders_base_add_mult_override() {
        let mut set = StatusSet::default();
        assert!(!set.apply(StatusEffect {
            def_id: 1,
            source_id: 1,
            priority: 1,
            flat_add: f32::NAN,
            mult: 1.0,
            expires_at_tick: 10,
            policy: StackPolicy::Unique,
        }));
        let mut agg = AttributeAggregator::default();
        agg.push(AttrOp::Add(10.0));
        agg.push(AttrOp::Mult(2.0));
        assert_eq!(agg.evaluate(5.0, 0.0, 100.0), 30.0);
        agg.push(AttrOp::Override {
            priority: 5,
            source_id: 1,
            value: 12.0,
        });
        assert_eq!(agg.evaluate(5.0, 0.0, 100.0), 12.0);

        let mut tags = TagSet::default();
        tags.add("state.stunned");
        tags.add("state.stunned");
        assert!(tags.has_prefix("state"));
        tags.remove("state.stunned");
        assert!(tags.has("state.stunned"));
        tags.remove("state.stunned");
        assert!(!tags.has("state.stunned"));
    }
}

#[cfg(test)]
mod attribute_tests {
    use super::*;
    #[test]
    fn units_and_sources_are_isolated() {
        let mut set = AttributeStatuses::default();
        let e = StatusEffect {
            def_id: 1,
            source_id: 1,
            priority: 0,
            flat_add: 0.,
            mult: 0.5,
            expires_at_tick: 10,
            policy: StackPolicy::Unique,
        };
        assert!(set.apply(1, e));
        assert!(set.apply(
            2,
            StatusEffect {
                source_id: 2,
                mult: 0.25,
                ..e
            }
        ));
        assert!(!set.apply(1, e));
        assert_eq!(set.value(1, 8., 0., 10.), 4.);
        assert_eq!(set.value(2, 8., 0., 10.), 2.);
        set.remove_source(1);
        assert_eq!(set.value(1, 8., 0., 10.), 8.);
        assert_eq!(set.expire_at(9), 0);
        assert_eq!(set.expire_at(10), 1);
        assert_eq!(set.value(2, 8., 0., 10.), 8.);
    }
    #[test]
    fn base_selection_precedes_modifiers() {
        for ids in [[1, 2], [2, 1]] {
            let mut agg = AttributeAggregator::default();
            for id in ids {
                agg.push(AttrOp::Base {
                    priority: 1,
                    source_id: id,
                    value: id as f32,
                });
            }
            agg.push(AttrOp::Add(1.));
            agg.push(AttrOp::Mult(3.));
            assert_eq!(agg.evaluate(0., 0., 10.), 9.);
            assert_eq!(agg.evaluate(0., 0., 8.), 8.);
        }
    }
}

use crate::RenderError;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Depth,
    LinearHdr,
    Output,
}

#[derive(Debug, Clone, Copy)]
pub struct Resource {
    pub key: &'static str,
    pub format: Format,
}

#[derive(Debug, Clone, Copy)]
pub struct Pass {
    pub key: &'static str,
    pub reads: &'static [Resource],
    pub writes: &'static [Resource],
}

pub fn order_passes(
    imports: &[Resource],
    passes: &[Pass],
) -> Result<Vec<&'static str>, RenderError> {
    let mut producers = BTreeMap::new();
    let mut add = |resource: Resource, pass| {
        if producers
            .insert(resource.key, (resource.format, pass))
            .is_some()
        {
            return Err(RenderError::Invalid(
                "multiple producers for a resource version",
            ));
        }
        Ok(())
    };
    for &resource in imports {
        add(resource, None)?;
    }
    let mut deps = BTreeMap::new();
    for pass in passes {
        if deps.insert(pass.key, BTreeSet::new()).is_some() {
            return Err(RenderError::Invalid("duplicate render pass"));
        }
        for &resource in pass.writes {
            add(resource, Some(pass.key))?;
        }
    }
    for pass in passes {
        for input in pass.reads {
            let (format, producer) = producers
                .get(input.key)
                .ok_or_else(|| RenderError::Missing(input.key.into()))?;
            if *format != input.format {
                return Err(RenderError::Invalid("incompatible render resource format"));
            }
            if let Some(producer) = producer {
                deps.get_mut(pass.key).unwrap().insert(*producer);
            }
        }
    }
    let mut result = Vec::new();
    while !deps.is_empty() {
        let next = deps
            .iter()
            .find_map(|(&key, incoming)| incoming.is_empty().then_some(key))
            .ok_or(RenderError::Invalid("cycle in frame graph"))?;
        deps.remove(next);
        for incoming in deps.values_mut() {
            incoming.remove(next);
        }
        result.push(next);
    }
    Ok(result)
}

/// Assignment of non-overlapping transient frame-graph resources onto shared physical slots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransientAliasPlan {
    /// Mapping from logical resource key to shared physical slot index.
    pub slot_for_resource: BTreeMap<&'static str, usize>,
    /// Minimum physical slot count needed per [`Format`].
    pub slots_per_format: BTreeMap<FormatKey, usize>,
}

/// Orderable wrapper around [`Format`] for deterministic alias maps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FormatKey {
    /// Depth buffer format.
    Depth,
    /// Linear HDR color buffer format.
    LinearHdr,
    /// Final output format.
    Output,
}

impl From<Format> for FormatKey {
    fn from(value: Format) -> Self {
        match value {
            Format::Depth => Self::Depth,
            Format::LinearHdr => Self::LinearHdr,
            Format::Output => Self::Output,
        }
    }
}

/// Computes resource lifetime intervals `[first_pass, last_pass]` along `ordered` passes
/// and greedily aliases non-overlapping transient resources of matching format onto shared slots.
pub fn plan_transient_aliases(
    imports: &[Resource],
    passes: &[Pass],
    ordered: &[&'static str],
) -> Result<TransientAliasPlan, RenderError> {
    let pass_map: BTreeMap<&'static str, &Pass> = passes.iter().map(|p| (p.key, p)).collect();
    let import_keys: BTreeSet<&'static str> = imports.iter().map(|r| r.key).collect();
    let mut lifetimes: BTreeMap<&'static str, (FormatKey, usize, usize)> = BTreeMap::new();

    for (step, &name) in ordered.iter().enumerate() {
        let pass = pass_map
            .get(name)
            .ok_or_else(|| RenderError::Missing(name.into()))?;
        for res in pass.writes {
            if import_keys.contains(res.key) {
                continue;
            }
            lifetimes
                .entry(res.key)
                .and_modify(|entry| entry.2 = entry.2.max(step))
                .or_insert((FormatKey::from(res.format), step, step));
        }
        for res in pass.reads {
            if import_keys.contains(res.key) {
                continue;
            }
            if let Some(entry) = lifetimes.get_mut(res.key) {
                entry.2 = entry.2.max(step);
            }
        }
    }

    let mut ordered_items: Vec<(&'static str, FormatKey, usize, usize)> = lifetimes
        .into_iter()
        .map(|(k, (f, s, e))| (k, f, s, e))
        .collect();
    ordered_items.sort_by_key(|&(k, f, s, _)| (f, s, k));

    let mut slot_end: BTreeMap<FormatKey, Vec<usize>> = BTreeMap::new();
    let mut slot_for_resource = BTreeMap::new();
    for (key, fmt, start, end) in ordered_items {
        let pool = slot_end.entry(fmt).or_default();
        if let Some((slot_idx, last)) = pool.iter_mut().enumerate().find(|(_, last)| **last < start)
        {
            *last = end;
            slot_for_resource.insert(key, slot_idx);
        } else {
            let slot_idx = pool.len();
            pool.push(end);
            slot_for_resource.insert(key, slot_idx);
        }
    }
    let slots_per_format = slot_end
        .into_iter()
        .map(|(fmt, vec)| (fmt, vec.len()))
        .collect();
    Ok(TransientAliasPlan {
        slot_for_resource,
        slots_per_format,
    })
}

/// First and last ordered pass index during which a transient frame-graph resource is live (`logic/01.3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransientLifetime {
    pub key: &'static str,
    pub format: Format,
    pub first_pass: usize,
    pub last_pass: usize,
}

impl TransientLifetime {
    /// Returns `true` if two same-format transient resources have non-overlapping lifetimes and
    /// can safely share transient GPU memory.
    pub fn can_alias_with(&self, other: &Self) -> bool {
        self.format == other.format
            && (self.last_pass < other.first_pass || other.last_pass < self.first_pass)
    }
}

/// Computes transient lifetimes for all pass-produced resources in topological order (`logic/01.3`).
///
/// Imported resources (including prior-frame history surfaces) are excluded from transient aliasing.
pub fn compute_transient_lifetimes(
    imports: &[Resource],
    passes: &[Pass],
) -> Result<Vec<TransientLifetime>, RenderError> {
    let order = order_passes(imports, passes)?;
    let pass_map: BTreeMap<&'static str, &Pass> = passes.iter().map(|p| (p.key, p)).collect();
    let imported: BTreeSet<&'static str> = imports.iter().map(|r| r.key).collect();
    let mut lifetimes: BTreeMap<&'static str, TransientLifetime> = BTreeMap::new();
    for (idx, pass_key) in order.into_iter().enumerate() {
        let pass = pass_map[pass_key];
        for r in pass.writes {
            if imported.contains(r.key) {
                continue;
            }
            lifetimes
                .entry(r.key)
                .and_modify(|lt| {
                    lt.first_pass = lt.first_pass.min(idx);
                    lt.last_pass = lt.last_pass.max(idx);
                })
                .or_insert(TransientLifetime {
                    key: r.key,
                    format: r.format,
                    first_pass: idx,
                    last_pass: idx,
                });
        }
        for r in pass.reads {
            if imported.contains(r.key) {
                continue;
            }
            if let Some(lt) = lifetimes.get_mut(r.key) {
                lt.last_pass = lt.last_pass.max(idx);
            }
        }
    }
    Ok(lifetimes.into_values().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transient_aliasing_reuses_non_overlapping_hdr_slots() {
        const A: Resource = Resource {
            key: "a",
            format: Format::LinearHdr,
        };
        const B: Resource = Resource {
            key: "b",
            format: Format::LinearHdr,
        };
        const C: Resource = Resource {
            key: "c",
            format: Format::LinearHdr,
        };
        let passes = [
            Pass {
                key: "p0",
                reads: &[],
                writes: &[A],
            },
            Pass {
                key: "p1",
                reads: &[A],
                writes: &[B],
            },
            Pass {
                key: "p2",
                reads: &[B],
                writes: &[C],
            },
        ];
        let order = order_passes(&[], &passes).unwrap();
        let plan = plan_transient_aliases(&[], &passes, &order).unwrap();
        assert_eq!(plan.slots_per_format.get(&FormatKey::LinearHdr), Some(&2));
        assert_eq!(plan.slot_for_resource["a"], plan.slot_for_resource["c"]);
    }
}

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

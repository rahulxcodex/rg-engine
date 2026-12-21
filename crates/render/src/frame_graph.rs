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

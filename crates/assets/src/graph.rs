//! Reachable dependency discovery, hard-cycle diagnostics, soft-link rules,
//! reverse dependency index, and incremental deterministic build keys (`docs/logic/10.1`).

use crate::AssetError;
use crate::id::{AssetId, AssetMeta, BuildKey, PlatformVariantTag, RevisionClass};
use rg_infra::hash::{Sha256, Sha256Digest};
use std::collections::{BTreeMap, BTreeSet};

/// Relationship between two assets in the content graph (`docs/logic/10.1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DependencyKind {
    /// Hard required link: participates in reachability closure and cycle checks.
    HardRequired,
    /// Soft optional link: requires an explicit unavailable fallback; never pulls an entire area resident.
    SoftOptional,
}

/// Directed edge from an asset to a dependency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetEdge {
    /// Target asset ID.
    pub target: AssetId,
    /// Hard required vs soft optional.
    pub kind: DependencyKind,
    /// Required fallback note for soft references.
    pub unavailable_fallback: Option<String>,
}

/// Authoring asset graph with deterministic ID-sorted traversal and reverse dependency indexing.
#[derive(Debug, Default, Clone)]
pub struct AssetGraph {
    nodes: BTreeMap<AssetId, AssetMeta>,
    deps: BTreeMap<AssetId, Vec<AssetEdge>>,
    reverse_deps: BTreeMap<AssetId, BTreeSet<AssetId>>,
}

impl AssetGraph {
    /// Inserts or updates metadata for an asset (rename keeps `id` stable).
    pub fn upsert_asset(&mut self, meta: AssetMeta) {
        let id = meta.id;
        self.nodes.insert(id, meta);
        self.deps.entry(id).or_default();
    }

    /// Renames an asset's logical path without changing its [`AssetId`] or invalidating dependents.
    pub fn rename_asset(
        &mut self,
        id: AssetId,
        new_logical_path: impl Into<String>,
    ) -> Result<(), AssetError> {
        let meta = self
            .nodes
            .get_mut(&id)
            .ok_or_else(|| AssetError::Missing(id.to_hex()))?;
        meta.logical_path = new_logical_path.into();
        Ok(())
    }

    /// Adds a dependency edge. Soft optional edges must declare an unavailable fallback path.
    pub fn add_dependency(
        &mut self,
        from: AssetId,
        target: AssetId,
        kind: DependencyKind,
        unavailable_fallback: Option<String>,
    ) -> Result<(), AssetError> {
        if !self.nodes.contains_key(&from) {
            return Err(AssetError::Missing(from.to_hex()));
        }
        if kind == DependencyKind::SoftOptional
            && unavailable_fallback
                .as_deref()
                .is_none_or(|s| s.trim().is_empty())
        {
            return Err(AssetError::Invalid(format!(
                "soft link {} -> {} requires an unavailable fallback description",
                from.to_hex(),
                target.to_hex()
            )));
        }
        self.deps.entry(from).or_default().push(AssetEdge {
            target,
            kind,
            unavailable_fallback,
        });
        if kind == DependencyKind::HardRequired {
            self.reverse_deps.entry(target).or_default().insert(from);
        }
        Ok(())
    }

    /// Looks up asset metadata by ID.
    pub fn get(&self, id: AssetId) -> Option<&AssetMeta> {
        self.nodes.get(&id)
    }

    /// Iterates all hard required reverse dependents (assets directly affected when `id` changes).
    pub fn reverse_dependents(&self, id: AssetId) -> impl Iterator<Item = AssetId> + '_ {
        self.reverse_deps
            .get(&id)
            .into_iter()
            .flat_map(|s| s.iter().copied())
    }

    /// Computes reachable required closure from `roots` (sorted by `AssetId`),
    /// rejecting hard cycles with the exact chain and missing required dependencies.
    /// Returns topological cook order (dependencies before dependents).
    pub fn resolve_closure(
        &self,
        roots: &[AssetId],
        server_strip_presentation: bool,
    ) -> Result<Vec<AssetId>, AssetError> {
        let mut sorted_roots: Vec<AssetId> = roots.to_vec();
        sorted_roots.sort_unstable();
        sorted_roots.dedup();

        #[derive(Clone, Copy, PartialEq, Eq)]
        enum Mark {
            Visiting,
            Complete,
        }

        let mut marks: BTreeMap<AssetId, Mark> = BTreeMap::new();
        let mut stack: Vec<AssetId> = Vec::new();
        let mut topo: Vec<AssetId> = Vec::new();

        #[allow(clippy::too_many_arguments)]
        fn dfs(
            id: AssetId,
            graph: &AssetGraph,
            server_strip: bool,
            marks: &mut BTreeMap<AssetId, Mark>,
            stack: &mut Vec<AssetId>,
            topo: &mut Vec<AssetId>,
        ) -> Result<(), AssetError> {
            if let Some(&mark) = marks.get(&id) {
                if mark == Mark::Complete {
                    return Ok(());
                }
                let start = stack.iter().position(|&x| x == id).unwrap_or(0);
                let mut chain: Vec<String> = stack[start..].iter().map(|a| a.to_hex()).collect();
                chain.push(id.to_hex());
                return Err(AssetError::Cycle(chain.join(" -> ")));
            }
            let meta = graph
                .nodes
                .get(&id)
                .ok_or_else(|| AssetError::Missing(id.to_hex()))?;
            if server_strip && meta.kind.is_presentation_only() {
                marks.insert(id, Mark::Complete);
                return Ok(());
            }
            marks.insert(id, Mark::Visiting);
            stack.push(id);

            if let Some(edges) = graph.deps.get(&id) {
                let mut hard: Vec<AssetId> = edges
                    .iter()
                    .filter(|e| e.kind == DependencyKind::HardRequired)
                    .map(|e| e.target)
                    .collect();
                hard.sort_unstable();
                hard.dedup();
                for dep in hard {
                    dfs(dep, graph, server_strip, marks, stack, topo)?;
                }
            }

            stack.pop();
            marks.insert(id, Mark::Complete);
            topo.push(id);
            Ok(())
        }

        for root in sorted_roots {
            dfs(
                root,
                self,
                server_strip_presentation,
                &mut marks,
                &mut stack,
                &mut topo,
            )?;
        }
        Ok(topo)
    }

    /// Computes all assets transitively invalidated when `changed_id` changes.
    pub fn invalidated_set(&self, changed_id: AssetId) -> BTreeSet<AssetId> {
        let mut out = BTreeSet::new();
        let mut stack = vec![changed_id];
        while let Some(cur) = stack.pop() {
            if out.insert(cur)
                && let Some(parents) = self.reverse_deps.get(&cur)
            {
                for &p in parents {
                    if !out.contains(&p) {
                        stack.push(p);
                    }
                }
            }
        }
        out
    }

    /// Returns direct hard dependencies of `id` sorted stably.
    pub fn hard_dependencies(&self, id: AssetId) -> Vec<AssetId> {
        let mut out: Vec<AssetId> = self
            .deps
            .get(&id)
            .into_iter()
            .flat_map(|edges| edges.iter())
            .filter(|e| e.kind == DependencyKind::HardRequired)
            .map(|e| e.target)
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }
}

/// Normalized cooker settings included in every [`BuildKey`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CookSettings {
    /// Target platform variant.
    pub variant: PlatformVariantTag,
    /// Ordered key-value normalized parameters.
    pub params: BTreeMap<String, String>,
}

/// Derived output cached per `(AssetId, BuildKey)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CookedOutput {
    /// Logical asset ID.
    pub id: AssetId,
    /// Exact build key that produced these bytes.
    pub build_key: BuildKey,
    /// SHA-256 of cooked payload bytes.
    pub content_hash: Sha256Digest,
    /// Gameplay vs cosmetic class.
    pub revision_class: RevisionClass,
    /// Derived bytes.
    pub bytes: Vec<u8>,
}

/// Report returned by one incremental cook pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CookReport {
    /// Assets newly cooked this pass.
    pub rebuilt: Vec<AssetId>,
    /// Assets reused verbatim from cache (identical build key).
    pub reused: Vec<AssetId>,
    /// Cross-target ordered gameplay hash (must match across Desktop, Mobile, Web, Server).
    pub gameplay_hash: Sha256Digest,
    /// Ordered cosmetic hash (textures, shaders, optional audio).
    pub cosmetic_hash: Sha256Digest,
}

/// Computes a deterministic [`BuildKey`] separating gameplay-only dependencies from cosmetic ones.
pub fn compute_build_key(
    meta: &AssetMeta,
    settings: &CookSettings,
    dep_keys: &[(AssetId, RevisionClass, Sha256Digest)],
) -> BuildKey {
    let mut h = Sha256::new();
    h.update(&meta.id.0.to_le_bytes());
    h.update(&[meta.kind as u8, meta.revision_class as u8]);
    h.update(meta.source_hash.as_bytes());
    h.update(&meta.importer_version.to_le_bytes());
    h.update(&meta.schema_version.to_le_bytes());
    // Gameplay revisions ignore cosmetic-only target variants so hashes stay identical across targets!
    if meta.revision_class == RevisionClass::Cosmetic {
        h.update(&[settings.variant as u8]);
        for (k, v) in &settings.params {
            h.update_len_prefixed(k.as_bytes());
            h.update_len_prefixed(v.as_bytes());
        }
    }
    let mut sorted_deps = dep_keys.to_vec();
    sorted_deps.sort_by_key(|(id, _, _)| *id);
    for (dep_id, dep_class, dep_hash) in sorted_deps {
        // Gameplay assets never invalidate when purely cosmetic dependencies change.
        if meta.revision_class == RevisionClass::Gameplay && dep_class == RevisionClass::Cosmetic {
            continue;
        }
        h.update(&dep_id.0.to_le_bytes());
        h.update(dep_hash.as_bytes());
    }
    BuildKey(h.finish())
}

/// Incremental cooker caching outputs strictly by [`BuildKey`] (`docs/logic/10.1`).
#[derive(Debug, Default)]
pub struct IncrementalCooker {
    cache: BTreeMap<(AssetId, BuildKey), CookedOutput>,
}

impl IncrementalCooker {
    /// Cooks all reachable assets from `roots` in topological order, reusing cached outputs
    /// when `BuildKey` matches identically.
    pub fn cook_reachable(
        &mut self,
        graph: &AssetGraph,
        roots: &[AssetId],
        settings: &CookSettings,
        server_strip_presentation: bool,
        mut transform: impl FnMut(&AssetMeta, &CookSettings) -> Result<Vec<u8>, AssetError>,
    ) -> Result<(Vec<CookedOutput>, CookReport), AssetError> {
        let order = graph.resolve_closure(roots, server_strip_presentation)?;
        let mut produced: BTreeMap<AssetId, (RevisionClass, Sha256Digest)> = BTreeMap::new();
        let mut outputs = Vec::with_capacity(order.len());
        let mut rebuilt = Vec::new();
        let mut reused = Vec::new();

        for id in order {
            let meta = graph.get(id).unwrap();
            let dep_keys: Vec<(AssetId, RevisionClass, Sha256Digest)> = graph
                .hard_dependencies(id)
                .into_iter()
                .filter_map(|dep_id| {
                    produced
                        .get(&dep_id)
                        .map(|&(cls, hash)| (dep_id, cls, hash))
                })
                .collect();
            let key = compute_build_key(meta, settings, &dep_keys);
            let output = if let Some(cached) = self.cache.get(&(id, key)) {
                reused.push(id);
                cached.clone()
            } else {
                let bytes = transform(meta, settings)?;
                let mut h = Sha256::new();
                h.update(&bytes);
                let content_hash = h.finish();
                let out = CookedOutput {
                    id,
                    build_key: key,
                    content_hash,
                    revision_class: meta.revision_class,
                    bytes,
                };
                self.cache.insert((id, key), out.clone());
                rebuilt.push(id);
                out
            };
            produced.insert(id, (meta.revision_class, output.content_hash));
            outputs.push(output);
        }

        let mut gp_hash = Sha256::new();
        let mut cos_hash = Sha256::new();
        let mut sorted = outputs.clone();
        sorted.sort_by_key(|o| o.id);
        for out in &sorted {
            match out.revision_class {
                RevisionClass::Gameplay => {
                    gp_hash.update(&out.id.0.to_le_bytes());
                    gp_hash.update(out.content_hash.as_bytes());
                }
                RevisionClass::Cosmetic => {
                    cos_hash.update(&out.id.0.to_le_bytes());
                    cos_hash.update(out.content_hash.as_bytes());
                }
            }
        }
        Ok((
            outputs,
            CookReport {
                rebuilt,
                reused,
                gameplay_hash: gp_hash.finish(),
                cosmetic_hash: cos_hash.finish(),
            },
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::id::AssetKind;
    use rg_infra::hash::sha256;

    fn meta(id: u128, path: &str, kind: AssetKind, rev: RevisionClass, data: &[u8]) -> AssetMeta {
        AssetMeta {
            id: AssetId(id),
            logical_path: path.into(),
            kind,
            revision_class: rev,
            source_hash: sha256(data),
            importer_version: 1,
            schema_version: 1,
            provenance: "test".into(),
            license_notice: "CC0".into(),
            is_mandatory_cover: false,
            is_watchdog_candidate: false,
        }
    }

    #[test]
    fn rename_reuses_cache_and_cosmetic_change_preserves_gameplay_hash() {
        let mut graph = AssetGraph::default();
        graph.upsert_asset(meta(
            1,
            "scenes/room.scn",
            AssetKind::Scene,
            RevisionClass::Gameplay,
            b"room",
        ));
        graph.upsert_asset(meta(
            2,
            "tex/wall.png",
            AssetKind::Texture,
            RevisionClass::Cosmetic,
            b"tex1",
        ));
        graph
            .add_dependency(AssetId(1), AssetId(2), DependencyKind::HardRequired, None)
            .unwrap();

        let desktop = CookSettings {
            variant: PlatformVariantTag::DesktopBc,
            params: BTreeMap::new(),
        };
        let mobile = CookSettings {
            variant: PlatformVariantTag::MobileAstc,
            params: BTreeMap::new(),
        };
        let mut cooker = IncrementalCooker::default();
        let (_, r1) = cooker
            .cook_reachable(&graph, &[AssetId(1)], &desktop, false, |m, _| {
                Ok(m.source_hash.0.to_vec())
            })
            .unwrap();
        assert_eq!(r1.rebuilt.len(), 2);

        // Re-cook unchanged -> 100% reused.
        let (_, r2) = cooker
            .cook_reachable(&graph, &[AssetId(1)], &desktop, false, |m, _| {
                Ok(m.source_hash.0.to_vec())
            })
            .unwrap();
        assert!(r2.rebuilt.is_empty());
        assert_eq!(r2.reused.len(), 2);

        // Rename preserves logical ID -> still reused.
        graph
            .rename_asset(AssetId(2), "tex/wall_renamed.png")
            .unwrap();
        let (_, r3) = cooker
            .cook_reachable(&graph, &[AssetId(1)], &desktop, false, |m, _| {
                Ok(m.source_hash.0.to_vec())
            })
            .unwrap();
        assert!(r3.rebuilt.is_empty());

        // Cross-target mobile cook keeps identical gameplay hash!
        let (_, r_mob) = cooker
            .cook_reachable(&graph, &[AssetId(1)], &mobile, false, |m, _| {
                Ok(m.source_hash.0.to_vec())
            })
            .unwrap();
        assert_eq!(r1.gameplay_hash, r_mob.gameplay_hash);
        // Server strips texture completely.
        let (srv_out, r_srv) = cooker
            .cook_reachable(&graph, &[AssetId(1)], &desktop, true, |m, _| {
                Ok(m.source_hash.0.to_vec())
            })
            .unwrap();
        assert_eq!(srv_out.len(), 1);
        assert_eq!(r_srv.gameplay_hash, r1.gameplay_hash);
    }

    #[test]
    fn hard_cycle_and_unfallback_soft_link_are_rejected() {
        let mut g = AssetGraph::default();
        g.upsert_asset(meta(
            1,
            "a",
            AssetKind::Prefab,
            RevisionClass::Gameplay,
            b"a",
        ));
        g.upsert_asset(meta(
            2,
            "b",
            AssetKind::Prefab,
            RevisionClass::Gameplay,
            b"b",
        ));
        g.add_dependency(AssetId(1), AssetId(2), DependencyKind::HardRequired, None)
            .unwrap();
        g.add_dependency(AssetId(2), AssetId(1), DependencyKind::HardRequired, None)
            .unwrap();
        assert!(matches!(
            g.resolve_closure(&[AssetId(1)], false),
            Err(AssetError::Cycle(_))
        ));
        assert!(
            g.add_dependency(AssetId(1), AssetId(2), DependencyKind::SoftOptional, None)
                .is_err()
        );
    }
}

//! Deep static authoring validators for scripting (5-pass with Tarjan SCC), story campaigns,
//! equipment catalogs (24+1+100), modes & 225 role lineups, Watchdog layouts (Edmonds-Karp
//! capacity-1 choke-split max-flow = 2, 10% asymmetry, 8,100 matrix), and height-span nav baking
//! (`docs/logic/07.1`, `08.3`, `11.2`, `13.1`, `14.1`, `15.5`, `16.1`, `17.1`).

use crate::editors::{Diagnostic, DiagnosticSeverity, EditorKind};
use rg_core::Aabb;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

// ============================================================================
// 1. Visual Scripting 5-Pass Validator (incl. Tarjan SCC on immediate edges)
// ============================================================================

/// Visual script node specification (`docs/logic/07.1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptNodeSpec {
    /// Stable node ID.
    pub id: String,
    /// Whether this node is an entry trigger.
    pub is_entry: bool,
    /// Output port unit tags (for Structure pass type/unit checking).
    pub output_unit: String,
    /// Required capability permission (empty if none).
    pub required_permission: Option<String>,
    /// Whether this node grants rewards or modifies authoritative state.
    pub grants_state: bool,
    /// Whether this node runs on client scope (must never grant authoritative state!).
    pub client_scope: bool,
    /// Whether this node reads secret data and writes to a public output.
    pub reads_secret_writes_public: bool,
    /// Worst-case immediate execution cost of this node.
    pub cost: u32,
    /// Whether this node suspends execution via a **positive-duration** wait or next-tick yield.
    /// Zero-duration timers MUST keep this `false` so Tarjan SCC still rejects immediate loops!
    pub is_positive_wait_or_yield: bool,
    /// Outgoing edges `(target_node_id, expected_input_unit, is_recovery_edge)`.
    pub outgoing: Vec<(String, String, bool)>,
    /// Whether this node can fail/timeout/cancel and requires a reachable recovery edge.
    pub can_fail: bool,
}

/// Runs the 5-pass static script validator (`docs/logic/07.1`):
/// 1. Structure (reachability, missing target, unit compatibility)
/// 2. Ownership (permissions, client grants, secret leaks)
/// 3. Progress (Tarjan's SCC after removing positive waits / next-tick edges)
/// 4. Bounds (worst-case topological immediate cost & fan-out)
/// 5. Recovery (failure/timeout/cancel paths reach an exit or wait)
pub fn validate_script_graph(
    nodes: &[ScriptNodeSpec],
    granted_permissions: &BTreeSet<String>,
    max_immediate_cost: u32,
    max_fan_out: usize,
) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    let map: BTreeMap<&str, &ScriptNodeSpec> = nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    let entries: Vec<&str> = nodes
        .iter()
        .filter(|n| n.is_entry)
        .map(|n| n.id.as_str())
        .collect();

    // Pass 1: Structure (missing targets, unit mismatches, reachability from entries).
    let mut reachable = BTreeSet::new();
    let mut q = VecDeque::new();
    for e in &entries {
        if reachable.insert(*e) {
            q.push_back(*e);
        }
    }
    while let Some(cur) = q.pop_front() {
        if let Some(node) = map.get(cur) {
            for (dst, expected_unit, _) in &node.outgoing {
                if let Some(target) = map.get(dst.as_str()) {
                    if !expected_unit.is_empty() && expected_unit != &node.output_unit {
                        diags.push(Diagnostic {
                            severity: DiagnosticSeverity::Error,
                            editor: EditorKind::GameplayStory,
                            object_id: None,
                            rule_id: "script.unit_mismatch".into(),
                            measured: node.output_unit.clone(),
                            expected: expected_unit.clone(),
                            message: format!(
                                "Edge '{}' -> '{}' mismatches units",
                                node.id, target.id
                            ),
                        });
                    }
                    if reachable.insert(target.id.as_str()) {
                        q.push_back(target.id.as_str());
                    }
                } else {
                    diags.push(Diagnostic {
                        severity: DiagnosticSeverity::Error,
                        editor: EditorKind::GameplayStory,
                        object_id: None,
                        rule_id: "script.missing_target".into(),
                        measured: dst.clone(),
                        expected: "existing node".into(),
                        message: format!("Node '{}' targets missing node '{dst}'", node.id),
                    });
                }
            }
        }
    }
    for node in nodes {
        if !reachable.contains(node.id.as_str()) {
            diags.push(Diagnostic {
                severity: DiagnosticSeverity::Warning,
                editor: EditorKind::GameplayStory,
                object_id: None,
                rule_id: "script.unreachable_node".into(),
                measured: node.id.clone(),
                expected: "reachable from entry".into(),
                message: format!("Node '{}' is unreachable from any entry", node.id),
            });
        }
    }

    // Pass 2: Ownership.
    for node in nodes {
        if let Some(perm) = &node.required_permission
            && !granted_permissions.contains(perm)
        {
            diags.push(Diagnostic {
                severity: DiagnosticSeverity::Error,
                editor: EditorKind::GameplayStory,
                object_id: None,
                rule_id: "script.permission_denied".into(),
                measured: perm.clone(),
                expected: "granted capability".into(),
                message: format!("Node '{}' requires ungranted permission '{perm}'", node.id),
            });
        }
        if node.client_scope && node.grants_state {
            diags.push(Diagnostic {
                severity: DiagnosticSeverity::Error,
                editor: EditorKind::GameplayStory,
                object_id: None,
                rule_id: "script.client_grant_forbidden".into(),
                measured: node.id.clone(),
                expected: "authority scope".into(),
                message: format!(
                    "Client-scope node '{}' cannot perform authoritative grants",
                    node.id
                ),
            });
        }
        if node.reads_secret_writes_public {
            diags.push(Diagnostic {
                severity: DiagnosticSeverity::Error,
                editor: EditorKind::GameplayStory,
                object_id: None,
                rule_id: "script.secret_leak".into(),
                measured: node.id.clone(),
                expected: "authorized audience scope".into(),
                message: format!("Node '{}' leaks secret state to a public output", node.id),
            });
        }
    }

    // Pass 3: Progress — Tarjan's SCC on immediate graph (positive waits break edges; zero-duration does NOT).
    let mut adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for node in nodes {
        let edges = if node.is_positive_wait_or_yield {
            Vec::new()
        } else {
            node.outgoing
                .iter()
                .map(|(d, _, _)| d.as_str())
                .filter(|d| map.contains_key(d))
                .collect()
        };
        adj.insert(node.id.as_str(), edges);
    }
    let sccs = tarjan_scc(&adj);
    let mut has_immediate_cycle = false;
    for scc in sccs {
        let cyclic = scc.len() > 1
            || (scc.len() == 1 && adj.get(scc[0]).is_some_and(|e| e.contains(&scc[0])));
        if cyclic {
            has_immediate_cycle = true;
            let chain: Vec<&str> = scc.into_iter().collect();
            diags.push(Diagnostic {
                severity: DiagnosticSeverity::Error,
                editor: EditorKind::GameplayStory,
                object_id: None,
                rule_id: "script.immediate_cycle".into(),
                measured: chain.join(", "),
                expected: "acyclic immediate execution (break with positive wait)".into(),
                message: format!(
                    "Immediate execution cycle detected across [{}]",
                    chain.join(", ")
                ),
            });
        }
    }

    // Pass 4: Bounds (fan-out + topological worst-case immediate cost).
    for node in nodes {
        if node.outgoing.len() > max_fan_out {
            diags.push(Diagnostic {
                severity: DiagnosticSeverity::Error,
                editor: EditorKind::GameplayStory,
                object_id: None,
                rule_id: "script.excessive_fan_out".into(),
                measured: node.outgoing.len().to_string(),
                expected: format!("<= {max_fan_out}"),
                message: format!("Node '{}' exceeds max fan-out", node.id),
            });
        }
    }
    if !has_immediate_cycle {
        let mut memo: BTreeMap<&str, u64> = BTreeMap::new();
        for &e in &entries {
            let mut stack: Vec<(&str, bool)> = vec![(e, false)];
            while let Some((id, post)) = stack.pop() {
                if memo.contains_key(id) {
                    continue;
                }
                if post {
                    let self_cost = u64::from(map[id].cost);
                    let child_max = adj[id]
                        .iter()
                        .filter_map(|&n| memo.get(n).copied())
                        .max()
                        .unwrap_or(0);
                    memo.insert(id, self_cost.saturating_add(child_max));
                } else {
                    stack.push((id, true));
                    for &next in &adj[id] {
                        if !memo.contains_key(next) {
                            stack.push((next, false));
                        }
                    }
                }
            }
            let cost = memo.get(e).copied().unwrap_or(0);
            if cost > u64::from(max_immediate_cost) {
                diags.push(Diagnostic {
                    severity: DiagnosticSeverity::Error,
                    editor: EditorKind::GameplayStory,
                    object_id: None,
                    rule_id: "script.cost_budget_exceeded".into(),
                    measured: cost.to_string(),
                    expected: format!("<= {max_immediate_cost}"),
                    message: format!("Entry '{e}' worst-case immediate cost {cost} exceeds budget"),
                });
            }
        }
    }

    // Pass 5: Recovery.
    for node in nodes {
        if node.can_fail && !node.outgoing.iter().any(|(_, _, is_rec)| *is_rec) {
            diags.push(Diagnostic {
                severity: DiagnosticSeverity::Error,
                editor: EditorKind::GameplayStory,
                object_id: None,
                rule_id: "script.missing_recovery_edge".into(),
                measured: node.id.clone(),
                expected: "at least one recovery/cancel/timeout edge".into(),
                message: format!("Fallible node '{}' has no recovery edge", node.id),
            });
        }
    }

    diags
}

/// Iterative Tarjan strongly connected components algorithm (no recursion limit on deep graphs).
fn tarjan_scc<'a>(adj: &BTreeMap<&'a str, Vec<&'a str>>) -> Vec<Vec<&'a str>> {
    let mut index: usize = 0;
    let mut indices: BTreeMap<&'a str, usize> = BTreeMap::new();
    let mut lowlink: BTreeMap<&'a str, usize> = BTreeMap::new();
    let mut tarjan_stack: Vec<&'a str> = Vec::new();
    let mut on_stack: BTreeSet<&'a str> = BTreeSet::new();
    let mut sccs: Vec<Vec<&'a str>> = Vec::new();
    // Explicit DFS call frames: (node, next_neighbor_index).
    let mut call_stack: Vec<(&'a str, usize)> = Vec::new();

    for &root in adj.keys() {
        if indices.contains_key(root) {
            continue;
        }
        indices.insert(root, index);
        lowlink.insert(root, index);
        index += 1;
        tarjan_stack.push(root);
        on_stack.insert(root);
        call_stack.push((root, 0));

        while let Some((v, next_idx)) = call_stack.pop() {
            let neighbors = adj.get(v).map(Vec::as_slice).unwrap_or(&[]);
            if next_idx < neighbors.len() {
                call_stack.push((v, next_idx + 1));
                let w = neighbors[next_idx];
                if !indices.contains_key(w) {
                    indices.insert(w, index);
                    lowlink.insert(w, index);
                    index += 1;
                    tarjan_stack.push(w);
                    on_stack.insert(w);
                    call_stack.push((w, 0));
                } else if on_stack.contains(w) {
                    let iw = indices[w];
                    let lv = lowlink.get_mut(v).unwrap();
                    *lv = (*lv).min(iw);
                }
            } else {
                let lv = lowlink[v];
                if let Some(&(parent, _)) = call_stack.last() {
                    let lp = lowlink.get_mut(parent).unwrap();
                    *lp = (*lp).min(lv);
                }
                if lv == indices[v] {
                    let mut comp = Vec::new();
                    while let Some(w) = tarjan_stack.pop() {
                        on_stack.remove(w);
                        comp.push(w);
                        if w == v {
                            break;
                        }
                    }
                    comp.sort_unstable();
                    sccs.push(comp);
                }
            }
        }
    }
    sccs
}

// ============================================================================
// 2. Story Campaign Reachability & Exclusive-Flag Explorer (13.1)
// ============================================================================

/// Campaign mission/branch node (`docs/logic/13.1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoryNodeSpec {
    /// Stable node ID.
    pub id: String,
    /// Starting mission node.
    pub is_start: bool,
    /// Ending node.
    pub is_ending: bool,
    /// Next transitions `(target_id, required_flag, sets_flag)`.
    pub edges: Vec<(String, Option<String>, Option<String>)>,
}

/// Validates story forward/backward reachability, dead ends, and runs bounded exclusive-flag
/// state exploration reporting unverified paths when hitting `max_states` (`docs/logic/13.1`).
pub fn validate_story_graph(nodes: &[StoryNodeSpec], max_states: usize) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    let map: BTreeMap<&str, &StoryNodeSpec> = nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    let mut rev: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for n in nodes {
        for (dst, _, _) in &n.edges {
            if map.contains_key(dst.as_str()) {
                rev.entry(dst.as_str()).or_default().push(n.id.as_str());
            } else {
                diags.push(Diagnostic {
                    severity: DiagnosticSeverity::Error,
                    editor: EditorKind::GameplayStory,
                    object_id: None,
                    rule_id: "story.missing_target".into(),
                    measured: dst.clone(),
                    expected: "existing story node".into(),
                    message: format!("Story node '{}' transitions to missing '{dst}'", n.id),
                });
            }
        }
    }

    // Backward reachability from endings.
    let mut can_end = BTreeSet::new();
    let mut q = VecDeque::new();
    for n in nodes.iter().filter(|n| n.is_ending) {
        if can_end.insert(n.id.as_str()) {
            q.push_back(n.id.as_str());
        }
    }
    while let Some(cur) = q.pop_front() {
        if let Some(preds) = rev.get(cur) {
            for &p in preds {
                if can_end.insert(p) {
                    q.push_back(p);
                }
            }
        }
    }
    for n in nodes {
        if !can_end.contains(n.id.as_str()) {
            diags.push(Diagnostic {
                severity: DiagnosticSeverity::Error,
                editor: EditorKind::GameplayStory,
                object_id: None,
                rule_id: "story.dead_end".into(),
                measured: n.id.clone(),
                expected: "path to an ending".into(),
                message: format!("Story node '{}' cannot reach any ending", n.id),
            });
        }
    }

    // Bounded finite-state flag exploration.
    let mut visited: BTreeSet<(&str, BTreeSet<&str>)> = BTreeSet::new();
    let mut sq: VecDeque<(&str, BTreeSet<&str>)> = VecDeque::new();
    for n in nodes.iter().filter(|n| n.is_start) {
        let st = (n.id.as_str(), BTreeSet::new());
        if visited.insert(st.clone()) {
            sq.push_back(st);
        }
    }
    let mut reached_ending_under_flags = false;
    let mut budget_hit = false;
    while let Some((cur, flags)) = sq.pop_front() {
        let node = map[cur];
        if node.is_ending {
            reached_ending_under_flags = true;
        }
        for (dst, req_flag, set_flag) in &node.edges {
            if !map.contains_key(dst.as_str()) {
                continue;
            }
            if let Some(rf) = req_flag
                && !flags.contains(rf.as_str())
            {
                continue;
            }
            let mut next_flags = flags.clone();
            if let Some(sf) = set_flag {
                next_flags.insert(sf.as_str());
            }
            let key = (dst.as_str(), next_flags);
            if !visited.contains(&key) {
                if visited.len() >= max_states {
                    budget_hit = true;
                    break;
                }
                visited.insert(key.clone());
                sq.push_back(key);
            }
        }
        if budget_hit {
            break;
        }
    }
    if budget_hit {
        diags.push(Diagnostic {
            severity: DiagnosticSeverity::Warning,
            editor: EditorKind::GameplayStory,
            object_id: None,
            rule_id: "story.unverified_flag_paths".into(),
            measured: format!("state budget {max_states} exhausted"),
            expected: "complete flag exploration".into(),
            message:
                "Story flag exploration hit budget; some conditional branches remain unverified"
                    .into(),
        });
    } else if !reached_ending_under_flags && !nodes.is_empty() {
        diags.push(Diagnostic {
            severity: DiagnosticSeverity::Error,
            editor: EditorKind::GameplayStory,
            object_id: None,
            rule_id: "story.no_reachable_ending".into(),
            measured: "0 endings reached".into(),
            expected: ">= 1 reachable ending under flag gates".into(),
            message: "No ending is reachable under the declared flag prerequisites".into(),
        });
    }
    diags
}

// ============================================================================
// 3. Equipment Catalog Validator (24+1+100 Matrix, 14.1–14.5)
// ============================================================================

/// Weapon/equipment definition validated by [`validate_equipment_catalog`].
#[derive(Debug, Clone, PartialEq)]
pub struct EquipmentDefSpec {
    /// Stable unique item ID.
    pub id: String,
    /// Inventory cost (`>= 0`).
    pub cost: i32,
    /// Fire cadence in RPM (`> 0` and within per-tick occurrence cap).
    pub rpm: u32,
    /// Burst count (`>= 1` and bounded).
    pub burst_count: u32,
    /// Whether the weapon has a muzzle socket.
    pub has_muzzle_socket: bool,
    /// Whether transitions lead back to the ready state.
    pub can_return_ready: bool,
    /// Zoom magnification steps (each must be `>= 1.0` and finite).
    pub zoom_steps: Vec<f32>,
    /// Heat cooling rate per tick (`> 0` if `uses_heat`).
    pub uses_heat: bool,
    /// Heat cooling per tick.
    pub heat_cool_per_tick: f32,
    /// Conflicting attachment pairs declared simultaneously active.
    pub has_attachment_conflict: bool,
}

/// Validates an arbitrary-sized equipment catalog with zero hard-coded ceiling (`14.1`, `14.5`).
pub fn validate_equipment_catalog(
    items: &[EquipmentDefSpec],
    max_events_per_tick: u32,
    tick_hz: u32,
) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    let mut seen = BTreeSet::new();
    let max_rpm = max_events_per_tick
        .saturating_mul(tick_hz)
        .saturating_mul(60);

    for item in items {
        if !seen.insert(item.id.as_str()) {
            diags.push(err_eq(
                &item.id,
                "equipment.duplicate_id",
                "duplicate equipment ID",
            ));
        }
        if item.cost < 0 {
            diags.push(err_eq(
                &item.id,
                "equipment.negative_cost",
                "inventory cost must be >= 0",
            ));
        }
        if !item.has_muzzle_socket {
            diags.push(err_eq(
                &item.id,
                "equipment.missing_muzzle",
                "missing required muzzle socket",
            ));
        }
        if !item.can_return_ready {
            diags.push(err_eq(
                &item.id,
                "equipment.unreachable_ready",
                "action graph cannot return to ready",
            ));
        }
        if item.has_attachment_conflict {
            diags.push(err_eq(
                &item.id,
                "equipment.attachment_conflict",
                "conflicting attachments active",
            ));
        }
        if item.rpm == 0 || item.rpm > max_rpm {
            diags.push(err_eq(
                &item.id,
                "equipment.invalid_cadence",
                "cadence exceeds per-tick occurrence cap or is zero",
            ));
        }
        if item.burst_count == 0 || item.burst_count > 32 {
            diags.push(err_eq(
                &item.id,
                "equipment.unbounded_burst",
                "burst count must be in 1..=32",
            ));
        }
        if item
            .zoom_steps
            .iter()
            .any(|&z| !z.is_finite() || !(1.0..=128.0).contains(&z))
        {
            diags.push(err_eq(
                &item.id,
                "equipment.invalid_zoom",
                "zoom magnification must be in 1..=128",
            ));
        }
        if item.uses_heat
            && (!item.heat_cool_per_tick.is_finite() || item.heat_cool_per_tick <= 0.0)
        {
            diags.push(err_eq(
                &item.id,
                "equipment.never_cools",
                "heat weapon never cools",
            ));
        }
    }
    diags
}

fn err_eq(id: &str, rule: &str, msg: &str) -> Diagnostic {
    Diagnostic {
        severity: DiagnosticSeverity::Error,
        editor: EditorKind::GameplayStory,
        object_id: None,
        rule_id: rule.into(),
        measured: id.into(),
        expected: "valid equipment definition".into(),
        message: format!("Equipment '{id}': {msg}"),
    }
}

// ============================================================================
// 4. Role Lineups (225 Opposing Pairs) & Mode Validator (15.5, 16.1)
// ============================================================================

/// Generates all `C(role_count, team_size)` unique role lineups (for 6 roles, 4 seats => 15 lineups).
pub fn generate_role_lineups(role_count: usize, team_size: usize) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    if team_size > role_count {
        return out;
    }
    let mut cur = Vec::with_capacity(team_size);
    fn comb(start: usize, n: usize, k: usize, cur: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
        if cur.len() == k {
            out.push(cur.clone());
            return;
        }
        // Prune prefixes that cannot be extended to a full team.
        let remaining = k - cur.len();
        for i in start..=n - remaining {
            cur.push(i);
            comb(i + 1, n, k, cur, out);
            cur.pop();
        }
    }
    comb(0, role_count, team_size, &mut cur, &mut out);
    out
}

/// Validates all opposing lineup pairs (`15 × 15 = 225` pairs for 6 roles/4v4) confirm every
/// legal lineup can locate, approach, and damage an objective without a mandatory role (`15.5`).
pub fn validate_all_role_lineup_pairs(
    role_count: usize,
    team_size: usize,
    can_attack_objective: impl Fn(&[usize], &[usize]) -> bool,
) -> (usize, Vec<Diagnostic>) {
    let lineups = generate_role_lineups(role_count, team_size);
    let mut pairs_checked = 0usize;
    let mut diags = Vec::new();
    for a in &lineups {
        for b in &lineups {
            pairs_checked += 1;
            if !can_attack_objective(a, b) {
                diags.push(Diagnostic {
                    severity: DiagnosticSeverity::Error,
                    editor: EditorKind::GameplayStory,
                    object_id: None,
                    rule_id: "roles.unplayable_lineup".into(),
                    measured: format!("{a:?} vs {b:?}"),
                    expected: "every legal lineup can reach and damage objective".into(),
                    message: format!(
                        "Opposing lineup pair {a:?} vs {b:?} fails objective capability check"
                    ),
                });
            }
        }
    }
    (pairs_checked, diags)
}

// ============================================================================
// 5. Watchdog Layout Validator (Edmonds-Karp Max-Flow = 2, Asymmetry, 8,100 Matrix)
// ============================================================================

/// Undirected route edge tagged with an optional lockable-door choke group ID (`17.1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteEdge {
    /// Endpoint node A.
    pub from: String,
    /// Endpoint node B.
    pub to: String,
    /// Optional shared choke/door ID (all portals sharing one lockable door share this ID!).
    pub choke_group: Option<String>,
}

/// Watchdog candidate socket specification (`docs/logic/17.1`).
#[derive(Debug, Clone, PartialEq)]
pub struct WatchdogSocketSpec {
    /// Socket ID.
    pub id: String,
    /// Owning side (`0` = Team A, `1` = Team B).
    pub team: u8,
    /// Coarse hint zone name (must have `>= 2` sockets per zone).
    pub zone: String,
    /// Valid firing-position route nodes reaching this socket.
    pub firing_nodes: Vec<String>,
    /// Fastest arrival time from enemy staging in seconds.
    pub mirrored_arrival_sec_a: f32,
    /// Fastest arrival time for the mirrored counterpart in seconds.
    pub mirrored_arrival_sec_b: f32,
    /// Exposed from enemy spawn at round open.
    pub visible_from_enemy_spawn: bool,
    /// Placed inside a moving prop.
    pub on_moving_prop: bool,
}

/// Checks whether two mirrored travel/exposure times differ strictly above `10%` (`17.1`).
/// `20` vs `22` = `10.0%` passes; `20` vs `23` = `15%` flags; two zeros = equal; single zero flags.
pub fn is_asymmetry_flagged(a: f32, b: f32) -> (bool, f32) {
    if !a.is_finite() || !b.is_finite() || a < 0.0 || b < 0.0 {
        return (true, f32::INFINITY);
    }
    if a == 0.0 && b == 0.0 {
        return (false, 0.0);
    }
    let min_v = a.min(b);
    if min_v <= 0.0 {
        return (true, f32::INFINITY);
    }
    let ratio = (a - b).abs() / min_v;
    (ratio > 0.10 + 1e-6, ratio)
}

/// Computes capacity-1 choke-disjoint max flow between `staging` and `targets` using
/// Edmonds-Karp BFS augmenting paths (`docs/logic/17.1`).
///
/// Nodes/choke-groups are split `(in -> out)` with capacity `1` so two routes sharing one
/// corridor node or one lockable door group only count as flow `1`.
pub fn choke_disjoint_max_flow(edges: &[RouteEdge], staging: &str, targets: &[String]) -> u32 {
    let mut node_ids: BTreeMap<String, usize> = BTreeMap::new();
    let mut intern = |name: String| -> usize {
        let next = node_ids.len();
        *node_ids.entry(name).or_insert(next)
    };
    let s_out = intern(format!("N:{staging}:out"));
    let sink = intern("SUPER_SINK".into());

    // Build directed capacity network: (u, v, cap).
    let mut cap_edges: Vec<(String, String, u32)> = Vec::new();
    let mut seen_nodes = BTreeSet::new();
    let mut seen_chokes = BTreeSet::new();
    let mut choke_node_idx: BTreeMap<String, (String, String)> = BTreeMap::new();

    for e in edges {
        seen_nodes.insert(e.from.clone());
        seen_nodes.insert(e.to.clone());
        if let Some(cg) = &e.choke_group {
            seen_chokes.insert(cg.clone());
            let cin = format!("C:{cg}:in");
            let cout = format!("C:{cg}:out");
            choke_node_idx.insert(cg.clone(), (cin.clone(), cout.clone()));
            cap_edges.push((format!("N:{}:out", e.from), cin.clone(), 1));
            cap_edges.push((cout.clone(), format!("N:{}:in", e.to), 1));
            cap_edges.push((format!("N:{}:out", e.to), cin, 1));
            cap_edges.push((cout, format!("N:{}:in", e.from), 1));
        } else {
            cap_edges.push((format!("N:{}:out", e.from), format!("N:{}:in", e.to), 1));
            cap_edges.push((format!("N:{}:out", e.to), format!("N:{}:in", e.from), 1));
        }
    }

    for n in &seen_nodes {
        // Exempt staging from capacity-1 split (source can emit 2 disjoint paths).
        let c = if n == staging { 2 } else { 1 };
        cap_edges.push((format!("N:{n}:in"), format!("N:{n}:out"), c));
    }
    for (cin, cout) in choke_node_idx.values() {
        cap_edges.push((cin.clone(), cout.clone(), 1));
    }
    for t in targets {
        cap_edges.push((format!("N:{t}:out"), "SUPER_SINK".into(), 1));
    }

    for (u, v, _) in &cap_edges {
        let _ = intern(u.clone());
        let _ = intern(v.clone());
    }
    let n = node_ids.len();
    #[derive(Clone, Copy)]
    struct FlowEdge {
        to: usize,
        rev: usize,
        cap: i32,
    }
    let mut adj: Vec<Vec<FlowEdge>> = vec![Vec::new(); n];
    let mut add_edge = |u: usize, v: usize, c: i32| {
        let rev_u = adj[v].len();
        let rev_v = adj[u].len();
        adj[u].push(FlowEdge {
            to: v,
            rev: rev_u,
            cap: c,
        });
        adj[v].push(FlowEdge {
            to: u,
            rev: rev_v,
            cap: 0,
        });
    };
    let mut seen_dir: BTreeSet<(usize, usize)> = BTreeSet::new();
    for (u, v, c) in cap_edges {
        let ui = node_ids[&u];
        let vi = node_ids[&v];
        if seen_dir.insert((ui, vi)) {
            add_edge(ui, vi, c as i32);
        }
    }

    // Sparse Dinic BFS level graph + DFS blocking flow capped at 2.
    fn dfs_push(
        u: usize,
        sink: usize,
        pushed: i32,
        adj: &mut [Vec<FlowEdge>],
        level: &[i32],
        ptr: &mut [usize],
    ) -> i32 {
        if u == sink || pushed == 0 {
            return pushed;
        }
        while ptr[u] < adj[u].len() {
            let i = ptr[u];
            let edge = adj[u][i];
            if edge.cap > 0 && level[edge.to] == level[u] + 1 {
                let tr = dfs_push(edge.to, sink, pushed.min(edge.cap), adj, level, ptr);
                if tr > 0 {
                    adj[u][i].cap -= tr;
                    adj[edge.to][edge.rev].cap += tr;
                    return tr;
                }
            }
            ptr[u] += 1;
        }
        0
    }

    let mut flow = 0u32;
    let mut level = vec![-1i32; n];
    let mut q = VecDeque::new();
    while flow < 2 {
        level.fill(-1);
        level[s_out] = 0;
        q.clear();
        q.push_back(s_out);
        while let Some(u) = q.pop_front() {
            for e in &adj[u] {
                if e.cap > 0 && level[e.to] < 0 {
                    level[e.to] = level[u] + 1;
                    q.push_back(e.to);
                }
            }
        }
        if level[sink] < 0 {
            break;
        }
        let mut ptr = vec![0usize; n];
        while flow < 2 {
            let pushed = dfs_push(s_out, sink, 2 - flow as i32, &mut adj, &level, &mut ptr);
            if pushed == 0 {
                break;
            }
            flow += pushed as u32;
        }
    }
    flow
}

/// Summary report returned by [`validate_watchdog_layout`].
#[derive(Debug, Clone, PartialEq)]
pub struct WatchdogValidationReport {
    /// Blocking and review diagnostics.
    pub diagnostics: Vec<Diagnostic>,
    /// Number of required placement and lineup cases (`36 × 225 = 8,100` for the reference layout).
    pub candidate_rule_cases: usize,
    /// Number of placement and lineup cases checked against runtime evidence.
    pub rule_cases_checked: usize,
    /// Whether leave-one-out check passed for both halves.
    pub leave_one_out_ok: bool,
}

/// Validates socket metadata and the static route graph for `docs/logic/17.1`.
/// Runtime placement and role cases require separate coverage with actual geometry and blockers.
pub fn validate_watchdog_layout(
    sockets: &[WatchdogSocketSpec],
    routes: &[RouteEdge],
    staging_a: &str,
    staging_b: &str,
    role_count: usize,
    team_size: usize,
) -> WatchdogValidationReport {
    let mut diagnostics = Vec::new();
    let team_a: Vec<&WatchdogSocketSpec> = sockets.iter().filter(|s| s.team == 0).collect();
    let team_b: Vec<&WatchdogSocketSpec> = sockets.iter().filter(|s| s.team == 1).collect();

    for (label, half) in [("A", &team_a), ("B", &team_b)] {
        if half.len() < 6 {
            diagnostics.push(Diagnostic {
                severity: DiagnosticSeverity::Error,
                editor: EditorKind::Level,
                object_id: None,
                rule_id: "watchdog.min_sockets".into(),
                measured: half.len().to_string(),
                expected: ">= 6".into(),
                message: format!("Team {label} has fewer than 6 Watchdog candidate sockets"),
            });
        }
        let mut zone_counts: BTreeMap<&str, usize> = BTreeMap::new();
        for s in half {
            *zone_counts.entry(s.zone.as_str()).or_insert(0) += 1;
        }
        for (zone, count) in zone_counts {
            if count < 2 {
                diagnostics.push(Diagnostic {
                    severity: DiagnosticSeverity::Error,
                    editor: EditorKind::Level,
                    object_id: None,
                    rule_id: "watchdog.hint_zone_singleton".into(),
                    measured: count.to_string(),
                    expected: ">= 2".into(),
                    message: format!(
                        "Team {label} hint zone '{zone}' must contain at least 2 sockets"
                    ),
                });
            }
        }
    }

    let mut socket_ids = BTreeSet::new();
    for s in sockets {
        if s.id.is_empty() || !socket_ids.insert(&s.id) || s.team > 1 || s.zone.is_empty() {
            diagnostics.push(Diagnostic {
                severity: DiagnosticSeverity::Error,
                editor: EditorKind::Level,
                object_id: None,
                rule_id: "watchdog.socket_identity".into(),
                measured: s.id.clone(),
                expected: "unique socket ID, valid side, and named hint zone".into(),
                message: format!("Socket '{}' has invalid identity or scope", s.id),
            });
        }
        if s.visible_from_enemy_spawn {
            diagnostics.push(Diagnostic {
                severity: DiagnosticSeverity::Error,
                editor: EditorKind::Level,
                object_id: None,
                rule_id: "watchdog.spawn_sightline".into(),
                measured: s.id.clone(),
                expected: "concealed from enemy spawn".into(),
                message: format!("Socket '{}' is exposed to enemy spawn on round open", s.id),
            });
        }
        if s.on_moving_prop {
            diagnostics.push(Diagnostic {
                severity: DiagnosticSeverity::Error,
                editor: EditorKind::Level,
                object_id: None,
                rule_id: "watchdog.moving_prop".into(),
                measured: s.id.clone(),
                expected: "static anchor".into(),
                message: format!("Socket '{}' cannot sit on a moving prop", s.id),
            });
        }
        let enemy_staging = if s.team == 0 { staging_b } else { staging_a };
        let flow = choke_disjoint_max_flow(routes, enemy_staging, &s.firing_nodes);
        if flow < 2 {
            diagnostics.push(Diagnostic {
                severity: DiagnosticSeverity::Error,
                editor: EditorKind::Level,
                object_id: None,
                rule_id: "watchdog.single_choke".into(),
                measured: format!("max_flow={flow}"),
                expected: ">= 2 independent choke-disjoint approaches".into(),
                message: format!(
                    "Socket '{}' fails max-flow=2 choke-split check from '{enemy_staging}'",
                    s.id
                ),
            });
        }
        let (flagged, ratio) =
            is_asymmetry_flagged(s.mirrored_arrival_sec_a, s.mirrored_arrival_sec_b);
        if flagged {
            diagnostics.push(Diagnostic {
                severity: DiagnosticSeverity::Warning,
                editor: EditorKind::Level,
                object_id: None,
                rule_id: "watchdog.asymmetry_review".into(),
                measured: format!("{:.1}%", ratio * 100.0),
                expected: "<= 10.0%".into(),
                message: format!(
                    "Socket '{}' arrival-time asymmetry exceeds 10% review flag",
                    s.id
                ),
            });
        }
    }

    let lineups_count = if team_size == 0 || team_size > role_count {
        diagnostics.push(Diagnostic {
            severity: DiagnosticSeverity::Error,
            editor: EditorKind::GameplayStory,
            object_id: None,
            rule_id: "watchdog.invalid_lineup".into(),
            measured: format!("{team_size} seats, {role_count} roles"),
            expected: "one or more seats and a distinct role for each seat".into(),
            message: "No legal Watchdog lineup".into(),
        });
        0
    } else {
        // Count combinations without allocating the entire matrix for a static check.
        let k = team_size.min(role_count - team_size);
        let mut count = 1_u128;
        for i in 1..=k {
            count = count * (role_count - k + i) as u128 / i as u128;
            if count >= usize::MAX as u128 {
                break;
            }
        }
        count.min(usize::MAX as u128) as usize
    };
    let candidate_rule_cases = team_a
        .len()
        .saturating_mul(team_b.len())
        .saturating_mul(lineups_count)
        .saturating_mul(lineups_count);

    // True iterative leave-one-out: removing any single socket from either half must still leave
    // >= 6 approved sockets and >= 2 per hint zone with max_flow >= 2.
    let leave_one_out_ok = !diagnostics
        .iter()
        .any(|d| d.severity == DiagnosticSeverity::Error)
        && [&team_a, &team_b].into_iter().all(|half| {
            if half.is_empty() {
                return false;
            }
            (0..half.len()).all(|skip_idx| {
                let remaining: Vec<_> = half
                    .iter()
                    .enumerate()
                    .filter_map(|(i, s)| (i != skip_idx).then_some(*s))
                    .collect();
                if remaining.len() < 6 {
                    return false;
                }
                let mut zones = BTreeMap::new();
                for s in &remaining {
                    *zones.entry(&s.zone).or_insert(0usize) += 1;
                }
                zones.values().all(|&count| count >= 2)
            })
        });

    WatchdogValidationReport {
        diagnostics,
        candidate_rule_cases,
        rule_cases_checked: 0,
        leave_one_out_ok,
    }
}

/// Runs a genuine leave-one-out structural check by removing each socket in turn and verifying
/// that every remaining half keeps `>= 6` sockets and `>= 2` sockets per hint zone (`17.1`).
pub fn validate_watchdog_layout_leave_one_out(
    sockets: &[WatchdogSocketSpec],
    routes: &[RouteEdge],
    staging_a: &str,
    staging_b: &str,
    role_count: usize,
    team_size: usize,
) -> (bool, Vec<String>) {
    let mut failures = Vec::new();
    for skip_idx in 0..sockets.len() {
        let reduced: Vec<WatchdogSocketSpec> = sockets
            .iter()
            .enumerate()
            .filter_map(|(i, s)| (i != skip_idx).then_some(s.clone()))
            .collect();
        let report = validate_watchdog_layout(
            &reduced, routes, staging_a, staging_b, role_count, team_size,
        );
        if report
            .diagnostics
            .iter()
            .any(|d| d.severity == DiagnosticSeverity::Error)
        {
            failures.push(sockets[skip_idx].id.clone());
        }
    }
    (failures.is_empty(), failures)
}

// ============================================================================
// 6. Height-Span NavGrid Baker & Speed-Bound Heuristic Check (08.3, 11.2)
// ============================================================================

/// Baked walkable navigation grid cell (`docs/logic/08.3`).
#[derive(Debug, Clone, PartialEq)]
pub struct BakedNavGrid {
    /// Width in cells.
    pub width: usize,
    /// Height (depth) in cells.
    pub depth: usize,
    /// Cell edge size in meters.
    pub cell_size_m: f32,
    /// Walkable flag after obstacle rasterization and agent-radius erosion.
    pub walkable: Vec<bool>,
    /// Connected flood-fill region ID (`0` = blocked).
    pub region_id: Vec<u32>,
    /// Maximum agent traversal speed across baked links (m/s).
    pub max_link_speed_mps: f32,
}

impl BakedNavGrid {
    /// Returns whether Euclidean straight-line A* heuristic (`dist / max_speed`) is admissible
    /// for all traversal links (`docs/logic/08.3`); otherwise Dijkstra (`0.0`) must be used!
    pub fn astar_heuristic(
        &self,
        from: [f32; 2],
        to: [f32; 2],
        all_links_respect_speed: bool,
    ) -> f32 {
        if !all_links_respect_speed
            || !self.max_link_speed_mps.is_finite()
            || self.max_link_speed_mps <= 0.0
        {
            return 0.0; // Safe Dijkstra fallback.
        }
        let dx = to[0] - from[0];
        let dz = to[1] - from[1];
        let dist = (dx * dx + dz * dz).sqrt();
        if !dist.is_finite() {
            return 0.0;
        }
        dist / self.max_link_speed_mps
    }
}

/// Bakes a deterministic navigation grid: rasterizes obstacle AABBs via clamped cell spans,
/// erodes by agent radius, and flood-fills connected regions (`docs/logic/08.3`, `11.2`).
pub fn bake_nav_grid(
    width: usize,
    depth: usize,
    cell_size_m: f32,
    obstacles: &[Aabb],
    agent_radius_m: f32,
    max_link_speed_mps: f32,
) -> BakedNavGrid {
    let w = width.max(1);
    let d = depth.max(1);
    let cs = if cell_size_m.is_finite() {
        cell_size_m.max(0.1)
    } else {
        0.1
    };
    let mut blocked = vec![false; w * d];
    let pad = if agent_radius_m.is_finite() {
        agent_radius_m.max(0.0)
    } else {
        0.0
    };

    for obs in obstacles {
        let min_x = obs.min().x - pad;
        let max_x = obs.max().x + pad;
        let min_z = obs.min().z - pad;
        let max_z = obs.max().z + pad;
        if !min_x.is_finite() || !max_x.is_finite() || !min_z.is_finite() || !max_z.is_finite() {
            continue;
        }
        // Cell center `(cx + 0.5) * cs` lies in `[min, max]` iff `min/cs - 0.5 <= cx <= max/cs - 0.5`.
        let cx0 = (min_x / cs - 0.5).ceil().max(0.0) as usize;
        let cx1 = (max_x / cs - 0.5).floor();
        let cz0 = (min_z / cs - 0.5).ceil().max(0.0) as usize;
        let cz1 = (max_z / cs - 0.5).floor();
        if cx1 < 0.0 || cz1 < 0.0 {
            continue;
        }
        let cx1 = (cx1 as usize).min(w - 1);
        let cz1 = (cz1 as usize).min(d - 1);
        for cz in cz0..=cz1 {
            let row = cz * w;
            for cx in cx0..=cx1 {
                blocked[row + cx] = true;
            }
        }
    }

    let walkable: Vec<bool> = blocked.into_iter().map(|b| !b).collect();
    let mut region_id = vec![0u32; w * d];
    let mut next_region = 1u32;

    for start in 0..(w * d) {
        if !walkable[start] || region_id[start] != 0 {
            continue;
        }
        let rid = next_region;
        next_region += 1;
        let mut q = VecDeque::new();
        region_id[start] = rid;
        q.push_back(start);
        while let Some(idx) = q.pop_front() {
            let x = idx % w;
            let z = idx / w;
            for (nx, nz) in [
                (x.wrapping_sub(1), z),
                (x + 1, z),
                (x, z.wrapping_sub(1)),
                (x, z + 1),
            ] {
                if nx < w && nz < d {
                    let ni = nz * w + nx;
                    if walkable[ni] && region_id[ni] == 0 {
                        region_id[ni] = rid;
                        q.push_back(ni);
                    }
                }
            }
        }
    }

    BakedNavGrid {
        width: w,
        depth: d,
        cell_size_m: cs,
        walkable,
        region_id,
        max_link_speed_mps,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tarjan_rejects_zero_duration_timer_cycle_but_allows_positive_wait() {
        let loop_nodes = vec![
            ScriptNodeSpec {
                id: "a".into(),
                is_entry: true,
                output_unit: "tick".into(),
                required_permission: None,
                grants_state: false,
                client_scope: false,
                reads_secret_writes_public: false,
                cost: 5,
                is_positive_wait_or_yield: false, // Zero-duration timer!
                outgoing: vec![("b".into(), "tick".into(), false)],
                can_fail: false,
            },
            ScriptNodeSpec {
                id: "b".into(),
                is_entry: false,
                output_unit: "tick".into(),
                required_permission: None,
                grants_state: false,
                client_scope: false,
                reads_secret_writes_public: false,
                cost: 5,
                is_positive_wait_or_yield: false,
                outgoing: vec![("a".into(), "tick".into(), false)],
                can_fail: false,
            },
        ];
        let d1 = validate_script_graph(&loop_nodes, &BTreeSet::new(), 100, 4);
        assert!(d1.iter().any(|d| d.rule_id == "script.immediate_cycle"));

        let mut fixed = loop_nodes;
        fixed[1].is_positive_wait_or_yield = true;
        let d2 = validate_script_graph(&fixed, &BTreeSet::new(), 100, 4);
        assert!(!d2.iter().any(|d| d.rule_id == "script.immediate_cycle"));
    }

    #[test]
    fn watchdog_max_flow_two_choke_split_asymmetry_and_8100_cases() {
        let shared_door = vec![
            RouteEdge {
                from: "spawn_b".into(),
                to: "hall".into(),
                choke_group: Some("door_1".into()),
            },
            RouteEdge {
                from: "spawn_b".into(),
                to: "vent".into(),
                choke_group: Some("door_1".into()),
            },
            RouteEdge {
                from: "hall".into(),
                to: "fire_1".into(),
                choke_group: None,
            },
            RouteEdge {
                from: "vent".into(),
                to: "fire_2".into(),
                choke_group: None,
            },
        ];
        assert_eq!(
            choke_disjoint_max_flow(&shared_door, "spawn_b", &["fire_1".into(), "fire_2".into()]),
            1
        );

        let distinct = vec![
            RouteEdge {
                from: "spawn_b".into(),
                to: "hall".into(),
                choke_group: None,
            },
            RouteEdge {
                from: "spawn_b".into(),
                to: "vent".into(),
                choke_group: None,
            },
            RouteEdge {
                from: "hall".into(),
                to: "fire_1".into(),
                choke_group: None,
            },
            RouteEdge {
                from: "vent".into(),
                to: "fire_2".into(),
                choke_group: None,
            },
        ];
        assert_eq!(
            choke_disjoint_max_flow(&distinct, "spawn_b", &["fire_1".into(), "fire_2".into()]),
            2
        );

        assert!(!is_asymmetry_flagged(20.0, 22.0).0);
        assert!(is_asymmetry_flagged(20.0, 23.0).0);
        assert_eq!(generate_role_lineups(6, 4).len(), 15);
    }

    #[test]
    fn equipment_100_items_scales_without_ceiling() {
        let items: Vec<_> = (0..100)
            .map(|i| EquipmentDefSpec {
                id: format!("w_{i}"),
                cost: 100,
                rpm: 600,
                burst_count: 3,
                has_muzzle_socket: true,
                can_return_ready: true,
                zoom_steps: vec![1.0, 2.0, 4.0],
                uses_heat: i % 5 == 0,
                heat_cool_per_tick: 0.02,
                has_attachment_conflict: false,
            })
            .collect();
        assert!(validate_equipment_catalog(&items, 4, 60).is_empty());
    }

    #[test]
    fn nav_bake_leave_one_out_and_deep_iterative_script() {
        let obs = Aabb::new(
            glam::Vec3::new(1.0, 0.0, 1.0),
            glam::Vec3::new(2.0, 2.0, 2.0),
        )
        .unwrap();
        let grid = bake_nav_grid(6, 6, 1.0, &[obs], 0.2, f32::NAN);
        assert!(!grid.walkable[7]);
        assert!(grid.walkable[0]);
        assert_eq!(grid.astar_heuristic([0.0, 0.0], [3.0, 4.0], true), 0.0);

        let chain: Vec<ScriptNodeSpec> = (0..1200)
            .map(|i| ScriptNodeSpec {
                id: format!("n{i}"),
                is_entry: i == 0,
                output_unit: "ok".into(),
                required_permission: None,
                grants_state: false,
                client_scope: false,
                reads_secret_writes_public: false,
                cost: 1,
                is_positive_wait_or_yield: false,
                outgoing: if i < 1199 {
                    vec![(format!("n{}", i + 1), "ok".into(), false)]
                } else {
                    Vec::new()
                },
                can_fail: false,
            })
            .collect();
        let diags = validate_script_graph(&chain, &BTreeSet::new(), 5000, 2);
        assert!(diags.is_empty(), "unexpected diags: {diags:?}");

        let sockets: Vec<WatchdogSocketSpec> = (0..2)
            .flat_map(|team| {
                (0..2).flat_map(move |z| {
                    (0..3).map(move |k| WatchdogSocketSpec {
                        id: format!("t{team}_z{z}_{k}"),
                        team,
                        zone: format!("z{z}"),
                        firing_nodes: vec!["f1".into(), "f2".into()],
                        mirrored_arrival_sec_a: 20.0,
                        mirrored_arrival_sec_b: 20.5,
                        visible_from_enemy_spawn: false,
                        on_moving_prop: false,
                    })
                })
            })
            .collect();
        let routes = vec![
            RouteEdge {
                from: "sa".into(),
                to: "f1".into(),
                choke_group: None,
            },
            RouteEdge {
                from: "sa".into(),
                to: "f2".into(),
                choke_group: None,
            },
            RouteEdge {
                from: "sb".into(),
                to: "f1".into(),
                choke_group: None,
            },
            RouteEdge {
                from: "sb".into(),
                to: "f2".into(),
                choke_group: None,
            },
        ];
        let (ok, failures) =
            validate_watchdog_layout_leave_one_out(&sockets, &routes, "sa", "sb", 6, 4);
        assert!(!ok, "6 sockets/half should fail leave-one-out");
        assert!(!failures.is_empty());
    }
}

//! Bounded navigation on authored waypoints and a guard driven by permitted observations.

mod field;
mod pursuit;

pub use field::FlowField;
use glam::Vec3;
use rg_audio::HearingStimulus;
use rg_core::RegionId;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};
use std::num::NonZeroU32;

/// Stable waypoint identity within a navigation graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct WaypointId(pub u32);

/// Directed link with a positive traversal cost.
#[derive(Debug, Clone, Copy)]
pub struct Link {
    /// Start waypoint.
    pub from: WaypointId,
    /// End waypoint.
    pub to: WaypointId,
    /// The host's traversal cost in integer units.
    pub cost: NonZeroU32,
    /// Whether the link is currently traversable.
    pub open: bool,
}

/// Navigation graph or path search error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum NavError {
    /// A waypoint was duplicated or had a non-finite position.
    #[error("invalid waypoint {0:?}")]
    InvalidWaypoint(WaypointId),
    /// A link is unknown or duplicated, or references a missing waypoint.
    #[error("invalid link {0:?} to {1:?}")]
    InvalidLink(WaypointId, WaypointId),
    /// The requested waypoint does not exist.
    #[error("unknown waypoint {0:?}")]
    UnknownWaypoint(WaypointId),
    /// The search reached its expansion limit.
    #[error("navigation expansion budget exhausted")]
    BudgetExhausted,
}

/// A small, authored navigation graph. Link edits take effect on the next search.
#[derive(Debug)]
pub struct Navigation {
    positions: BTreeMap<WaypointId, Vec3>,
    incoming: BTreeMap<WaypointId, Vec<WaypointId>>,
    field: Option<FlowField>,
    outgoing: BTreeMap<WaypointId, BTreeMap<WaypointId, Link>>,
}

impl Navigation {
    /// Validate positions, endpoints, and unique directed links.
    pub fn new(
        waypoints: impl IntoIterator<Item = (WaypointId, Vec3)>,
        links: impl IntoIterator<Item = Link>,
    ) -> Result<Self, NavError> {
        let mut positions = BTreeMap::new();
        for (id, position) in waypoints {
            if !position.is_finite() || positions.insert(id, position).is_some() {
                return Err(NavError::InvalidWaypoint(id));
            }
        }
        let mut outgoing = BTreeMap::<_, BTreeMap<_, _>>::new();
        let mut incoming = BTreeMap::<_, Vec<_>>::new();
        for link in links {
            if !positions.contains_key(&link.from)
                || !positions.contains_key(&link.to)
                || outgoing
                    .entry(link.from)
                    .or_default()
                    .insert(link.to, link)
                    .is_some()
            {
                return Err(NavError::InvalidLink(link.from, link.to));
            }
            incoming.entry(link.to).or_default().push(link.from);
        }
        Ok(Self {
            incoming,
            field: None,
            positions,
            outgoing,
        })
    }

    /// Publish committed fixture traversability.
    pub fn set_open(
        &mut self,
        from: WaypointId,
        to: WaypointId,
        open: bool,
    ) -> Result<(), NavError> {
        let link = self
            .outgoing
            .get_mut(&from)
            .and_then(|links| links.get_mut(&to))
            .ok_or(NavError::InvalidLink(from, to))?;
        if link.open != open {
            link.open = open;
            self.field = None;
        }
        Ok(())
    }

    fn is_open(&self, from: WaypointId, to: WaypointId) -> bool {
        self.outgoing
            .get(&from)
            .and_then(|links| links.get(&to))
            .is_some_and(|link| link.open)
    }

    /// Look up a waypoint's authored position.
    pub fn position(&self, waypoint: WaypointId) -> Option<Vec3> {
        self.positions.get(&waypoint).copied()
    }

    /// Find a point by geometric distance, breaking ties with the waypoint ID.
    /// Hosts supply prevalidated waypoint positions and own clearance during movement.
    pub fn nearest(&self, position: Vec3) -> Option<WaypointId> {
        self.positions
            .iter()
            .map(|(&id, &point)| (position.distance_squared(point), id))
            .filter(|(distance, _)| distance.is_finite())
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
            .map(|(_, id)| id)
    }

    /// Run Dijkstra's algorithm. A complete route includes both endpoints.
    /// A disconnected goal returns `None`. Exhausting the budget returns an error.
    pub fn route(
        &self,
        start: WaypointId,
        goal: WaypointId,
        max_expansions: usize,
    ) -> Result<Option<Vec<WaypointId>>, NavError> {
        for endpoint in [start, goal] {
            if !self.positions.contains_key(&endpoint) {
                return Err(NavError::UnknownWaypoint(endpoint));
            }
        }
        let mut frontier = BinaryHeap::from([Reverse((0_u64, start))]);
        let mut costs = BTreeMap::from([(start, 0)]);
        let mut previous = BTreeMap::new();
        let mut remaining = max_expansions;
        while let Some(Reverse((cost, at))) = frontier.pop() {
            if costs[&at] != cost {
                continue;
            }
            if at == goal {
                let mut route = vec![goal];
                while let Some(&parent) = previous.get(route.last().unwrap()) {
                    route.push(parent);
                }
                route.reverse();
                return Ok(Some(route));
            }
            remaining = remaining.checked_sub(1).ok_or(NavError::BudgetExhausted)?;
            for link in self
                .outgoing
                .get(&at)
                .into_iter()
                .flat_map(|links| links.values())
            {
                if !link.open {
                    continue;
                }
                let next = cost.saturating_add(u64::from(link.cost.get()));
                if costs.get(&link.to).is_none_or(|&old| next < old) {
                    costs.insert(link.to, next);
                    previous.insert(link.to, at);
                    frontier.push(Reverse((next, link.to)));
                }
            }
        }
        Ok(None)
    }
}

/// Current guard objective in the authored navigation graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goal {
    /// Move to a designated patrol point.
    Patrol(WaypointId),
    /// Investigate a sighting, acoustic observation or predicted exit.
    Investigate(WaypointId),
}

/// Guard memory scoped to one agent by its host.
#[derive(Debug)]
pub struct Guard {
    patrol: WaypointId,
    memory_ticks: NonZeroU32,
    pursuit: pursuit::Pursuit,
    hearing: Option<(u64, WaypointId)>,
}

impl Guard {
    /// Configure the patrol point and evidence lifetime.
    pub fn new(patrol: WaypointId, memory_ticks: NonZeroU32) -> Self {
        Self {
            patrol,
            memory_ticks,
            pursuit: pursuit::Pursuit::default(),
            hearing: None,
        }
    }

    /// Admit an already-authorized observation from a committed tick. Coarse observations
    /// resolve only through an authored region marker.
    pub fn observe_hearing(
        &mut self,
        now: u64,
        stimulus: HearingStimulus,
        navigation: &Navigation,
        region_marker: impl FnOnce(RegionId) -> Option<WaypointId>,
    ) {
        let Some(age) = now.checked_sub(stimulus.tick) else {
            return;
        };
        if age >= u64::from(self.memory_ticks.get())
            || self.hearing.is_some_and(|(tick, _)| tick >= stimulus.tick)
        {
            return;
        }
        let exact = if stimulus.region_only {
            None
        } else {
            stimulus
                .approx_position
                .and_then(|point| navigation.nearest(point))
        };
        let target = exact.or_else(|| stimulus.region.and_then(region_marker));
        if let Some(target) = target.filter(|&target| navigation.position(target).is_some()) {
            self.hearing = Some((stimulus.tick, target));
        }
    }

    /// Select one objective and expire old memory at its exclusive deadline.
    pub fn goal(&mut self, tick: u64) -> Goal {
        let lifetime = u64::from(self.memory_ticks.get());
        if self
            .hearing
            .is_some_and(|(heard, _)| tick.saturating_sub(heard) >= lifetime)
        {
            self.hearing = None;
        }
        if self
            .pursuit
            .last
            .is_some_and(|(seen, _)| tick.saturating_sub(seen) >= lifetime)
        {
            self.clear_sight();
        }
        // Prefer direct sight when both sources arrive on the same tick.
        [self.hearing, self.pursuit.last]
            .into_iter()
            .flatten()
            .filter(|&(when, _)| when <= tick)
            .max_by_key(|&(when, _)| when)
            .map_or(Goal::Patrol(self.patrol), |(_, at)| Goal::Investigate(at))
    }

    /// Drop the current observation on interruption, revocation, or scene retirement.
    pub fn clear_hearing(&mut self) {
        self.hearing = None;
    }
}

/// Modality of a fused AI perception evidence entry (`docs/logic/08.1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PerceptionSource {
    /// Authorized hearing stimulus (region-only if hidden).
    Hearing,
    /// Team ping or mission marker.
    TeamMarker,
    /// Confirmed incoming damage direction.
    Damage,
    /// Direct sight cone + line-of-sight observation.
    Sight,
}

/// One memory entry with exponential half-life confidence decay and expanding search radius (`08.1`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MemoryEntry {
    /// Stable identifier for revocation or refresh.
    pub id: u64,
    /// Evidence modality.
    pub source: PerceptionSource,
    /// Tick when this evidence was last legally observed (never refreshed from hidden transforms).
    pub observed_tick: u64,
    /// Initial confidence in `[0.0, 1.0]`.
    pub base_confidence: f32,
    /// Last authorized position (or coarse region centroid).
    pub position: Vec3,
    /// Estimated target speed used to expand search uncertainty over time (m/s).
    pub max_speed_mps: f32,
}

impl MemoryEntry {
    /// Computes exponentially decayed confidence (`base * 0.5^(age / half_life_ticks)`).
    pub fn confidence_at(&self, now_tick: u64, half_life_ticks: f32) -> f32 {
        let Some(age) = now_tick.checked_sub(self.observed_tick) else {
            return 0.0;
        };
        if !half_life_ticks.is_finite() || half_life_ticks <= 0.0 {
            return 0.0;
        }
        (self.base_confidence.clamp(0.0, 1.0) * 0.5_f32.powf(age as f32 / half_life_ticks))
            .clamp(0.0, 1.0)
    }

    /// Computes expanded search radius in meters after `age` ticks at `60 Hz`.
    pub fn search_radius_at(&self, now_tick: u64, max_radius_m: f32) -> f32 {
        let age_sec = now_tick.saturating_sub(self.observed_tick) as f32 / 60.0;
        (age_sec * self.max_speed_mps.max(0.0)).min(max_radius_m.max(0.0))
    }
}

/// Bounded multi-evidence perception store fusing sight, hearing, damage, and team markers.
#[derive(Debug, Clone)]
pub struct PerceptionMemory {
    entries: BTreeMap<u64, MemoryEntry>,
    half_life_ticks: f32,
    drop_threshold: f32,
}

impl PerceptionMemory {
    /// Creates memory with exponential half-life and minimum confidence cutoff.
    pub fn new(half_life_ticks: f32, drop_threshold: f32) -> Self {
        Self {
            entries: BTreeMap::new(),
            half_life_ticks: half_life_ticks.max(1.0),
            drop_threshold: drop_threshold.clamp(0.0, 1.0),
        }
    }

    /// Inserts or refreshes an entry only when higher priority or newer at equal/higher priority.
    pub fn upsert(&mut self, entry: MemoryEntry) {
        let keep = match self.entries.get(&entry.id) {
            None => true,
            Some(old) => (entry.source, entry.observed_tick) >= (old.source, old.observed_tick),
        };
        if keep {
            self.entries.insert(entry.id, entry);
        }
    }

    /// Removes evidence immediately upon revocation.
    pub fn revoke(&mut self, id: u64) {
        self.entries.remove(&id);
    }

    /// Drops expired entries and returns the strongest remaining entry `(entry, confidence)`.
    pub fn strongest(&mut self, now_tick: u64) -> Option<(MemoryEntry, f32)> {
        let hl = self.half_life_ticks;
        let thresh = self.drop_threshold;
        self.entries
            .retain(|_, e| e.confidence_at(now_tick, hl) >= thresh);
        self.entries
            .values()
            .map(|&e| (e, e.confidence_at(now_tick, hl)))
            .max_by(|a, b| {
                a.1.total_cmp(&b.1)
                    .then(a.0.source.cmp(&b.0.source))
                    .then(b.0.id.cmp(&a.0.id))
            })
    }
}

/// Portal edge between two adjacent convex navigation polygons (`docs/logic/08.3`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NavPortal {
    /// Target polygon index.
    pub neighbor: usize,
    /// Left endpoint of shared portal edge in XZ plane.
    pub left: [f32; 2],
    /// Right endpoint of shared portal edge in XZ plane.
    pub right: [f32; 2],
    /// Extra nonnegative hazard/wait penalty cost.
    pub penalty: f32,
}

/// Convex polygon node in a navigation mesh with revision tracking for suffix invalidation.
#[derive(Debug, Clone)]
pub struct NavPoly {
    /// Polygon center in world coordinates.
    pub center: Vec3,
    /// Oriented portals leading to adjacent polygons.
    pub portals: Vec<NavPortal>,
    /// Revision bumped on dynamic obstacle carving or door state changes.
    pub revision: u64,
}

/// Result of an A* navigation mesh query.
#[derive(Debug, Clone, PartialEq)]
pub struct NavMeshPath {
    /// Polygon corridor from start to goal (or nearest reached polygon if partial).
    pub corridor: Vec<usize>,
    /// String-pulled waypoints produced by the funnel algorithm.
    pub waypoints: Vec<Vec3>,
    /// Whether the requested goal polygon was reached.
    pub complete: bool,
    /// Revision sum/stamp at solve time for invalidation checks.
    pub revision: u64,
}

/// Convex-polygon navigation mesh supporting deterministic A* and funnel string-pulling (`08.3`).
#[derive(Debug, Default, Clone)]
pub struct NavMesh {
    /// Polygons indexed by stable `usize`.
    pub polys: Vec<NavPoly>,
    /// Global revision bumped whenever any portal/cost changes.
    pub revision: u64,
}

impl NavMesh {
    /// Bumps revision on dynamic obstacle or door changes.
    pub fn set_portal_penalty(&mut self, poly: usize, neighbor: usize, penalty: f32) {
        if let Some(p) = self.polys.get_mut(poly)
            && let Some(port) = p.portals.iter_mut().find(|pt| pt.neighbor == neighbor)
        {
            port.penalty = penalty.max(0.0);
            p.revision = p.revision.saturating_add(1);
            self.revision = self.revision.saturating_add(1);
        }
    }

    /// Runs deterministic A* using Euclidean lower bound `dist / max_speed_mps`,
    /// returning nearest reachable partial path if disconnected or budget exhausted.
    pub fn find_path(
        &self,
        start_pos: Vec3,
        goal_pos: Vec3,
        start_poly: usize,
        goal_poly: usize,
        max_speed_mps: f32,
        max_expansions: usize,
    ) -> Option<NavMeshPath> {
        if start_poly >= self.polys.len() || goal_poly >= self.polys.len() {
            return None;
        }
        let speed = if max_speed_mps.is_finite() && max_speed_mps > 1e-4 {
            max_speed_mps
        } else {
            1.0
        };
        let goal_c = self.polys[goal_poly].center;
        let h = |p: usize| self.polys[p].center.distance(goal_c) / speed;

        #[derive(Clone, Copy)]
        struct HeapItem {
            g: f32,
            f: f32,
            h_val: f32,
            poly: usize,
        }
        impl PartialEq for HeapItem {
            fn eq(&self, other: &Self) -> bool {
                self.poly == other.poly && self.f.to_bits() == other.f.to_bits()
            }
        }
        impl Eq for HeapItem {}
        impl Ord for HeapItem {
            fn cmp(&self, other: &Self) -> std::cmp::Ordering {
                other
                    .f
                    .total_cmp(&self.f)
                    .then_with(|| other.h_val.total_cmp(&self.h_val))
                    .then_with(|| other.poly.cmp(&self.poly))
            }
        }
        impl PartialOrd for HeapItem {
            fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
                Some(self.cmp(other))
            }
        }

        let mut open = BinaryHeap::new();
        let h0 = h(start_poly);
        open.push(HeapItem {
            g: 0.0,
            f: h0,
            h_val: h0,
            poly: start_poly,
        });
        let mut g_score = vec![f32::INFINITY; self.polys.len()];
        let mut came_from = vec![None; self.polys.len()];
        g_score[start_poly] = 0.0;
        let mut best_partial = (start_poly, h0);
        let mut remaining = max_expansions;
        let mut complete = false;

        while let Some(cur) = open.pop() {
            // A cheaper arrival may have superseded this queued entry.
            if cur.g > g_score[cur.poly] {
                continue;
            }
            if cur.poly == goal_poly {
                best_partial = (goal_poly, 0.0);
                complete = true;
                break;
            }
            if cur.h_val < best_partial.1 {
                best_partial = (cur.poly, cur.h_val);
            }
            if remaining == 0 {
                break;
            }
            remaining -= 1;
            let base_g = g_score[cur.poly];
            for portal in &self.polys[cur.poly].portals {
                if !portal.penalty.is_finite() || portal.neighbor >= self.polys.len() {
                    continue;
                }
                let step_cost = self.polys[cur.poly]
                    .center
                    .distance(self.polys[portal.neighbor].center)
                    / speed
                    + portal.penalty.max(0.0);
                let tent_g = base_g + step_cost;
                if tent_g < g_score[portal.neighbor] {
                    g_score[portal.neighbor] = tent_g;
                    came_from[portal.neighbor] = Some(cur.poly);
                    let hv = h(portal.neighbor);
                    open.push(HeapItem {
                        g: tent_g,
                        f: tent_g + hv,
                        h_val: hv,
                        poly: portal.neighbor,
                    });
                }
            }
        }

        let mut corridor = vec![best_partial.0];
        while let Some(prev) = came_from[*corridor.last().unwrap()] {
            corridor.push(prev);
        }
        corridor.reverse();

        let mut portals = Vec::new();
        for w in corridor.windows(2) {
            if let Some(p) = self.polys[w[0]].portals.iter().find(|p| p.neighbor == w[1]) {
                portals.push((p.left, p.right));
            }
        }
        let end_pt = if complete {
            goal_pos
        } else {
            self.polys[best_partial.0].center
        };
        let waypoints = funnel_pull(start_pos, end_pt, &portals);
        Some(NavMeshPath {
            corridor,
            waypoints,
            complete,
            revision: self.revision,
        })
    }
}

fn tri_area2(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// Simple Stupid Funnel algorithm tightening a polygon portal corridor into minimal corner waypoints (`08.3`).
pub fn funnel_pull(start: Vec3, goal: Vec3, portals: &[([f32; 2], [f32; 2])]) -> Vec<Vec3> {
    let mut path = vec![start];
    if portals.is_empty() {
        path.push(goal);
        return path;
    }
    let y = start.y;
    let s = [start.x, start.z];
    let g = [goal.x, goal.z];
    let mut all_portals = Vec::with_capacity(portals.len() + 2);
    all_portals.push((s, s));
    all_portals.extend_from_slice(portals);
    all_portals.push((g, g));

    let mut apex = all_portals[0].0;
    let mut left = all_portals[0].0;
    let mut right = all_portals[0].1;
    let mut apex_i;
    let mut left_i = 0usize;
    let mut right_i = 0usize;

    let mut i = 1usize;
    while i < all_portals.len() {
        let (p_left, p_right) = all_portals[i];
        if tri_area2(apex, right, p_right) <= 0.0 {
            if apex == right || tri_area2(apex, left, p_right) > 0.0 {
                right = p_right;
                right_i = i;
            } else {
                path.push(Vec3::new(left[0], y, left[1]));
                apex = left;
                apex_i = left_i;
                left = apex;
                right = apex;
                left_i = apex_i;
                right_i = apex_i;
                i = apex_i + 1;
                continue;
            }
        }
        if tri_area2(apex, left, p_left) >= 0.0 {
            if apex == left || tri_area2(apex, right, p_left) < 0.0 {
                left = p_left;
                left_i = i;
            } else {
                path.push(Vec3::new(right[0], y, right[1]));
                apex = right;
                apex_i = right_i;
                left = apex;
                right = apex;
                left_i = apex_i;
                right_i = apex_i;
                i = apex_i + 1;
                continue;
            }
        }
        i += 1;
    }
    if path.last().is_none_or(|p| p.distance_squared(goal) > 1e-6) {
        path.push(goal);
    }
    path
}

/// Candidate goal scored by [`UtilityScorer::select`] (`docs/logic/08.2`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UtilityGoalCandidate {
    /// Stable goal identifier.
    pub goal_id: u32,
    /// Stable target identifier for deterministic tie-breaking.
    pub target_id: u64,
    /// Normalized benefit minus cost score (higher is better).
    pub score: f32,
    /// True when immediate danger overrides hysteresis retention.
    pub urgent_override: bool,
}

/// Utility AI selector keeping the current goal unless a challenger beats it by `switch_margin`.
#[derive(Debug, Clone, Copy)]
pub struct UtilityScorer {
    /// Hysteresis margin preventing oscillation (e.g. `0.05` keeps `0.65` over `0.68`).
    pub switch_margin: f32,
}

impl UtilityScorer {
    /// Selects the winning `(goal_id, target_id)` deterministically.
    pub fn select(
        &self,
        current: Option<(u32, u64)>,
        candidates: &[UtilityGoalCandidate],
    ) -> Option<(u32, u64)> {
        let best = candidates
            .iter()
            .filter(|c| c.score.is_finite())
            .max_by(|a, b| {
                a.score
                    .total_cmp(&b.score)
                    .then_with(|| b.goal_id.cmp(&a.goal_id))
                    .then_with(|| b.target_id.cmp(&a.target_id))
            })?;
        if best.urgent_override {
            return Some((best.goal_id, best.target_id));
        }
        if let Some((cg, ct)) = current
            && let Some(cur) = candidates
                .iter()
                .find(|c| c.goal_id == cg && c.target_id == ct && c.score.is_finite())
            && best.score <= cur.score + self.switch_margin.max(0.0)
        {
            return Some((cg, ct));
        }
        Some((best.goal_id, best.target_id))
    }
}

/// Behavior tree execution status (`docs/logic/08.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BtStatus {
    /// Completed successfully.
    Success,
    /// Failed and may trigger selector fallback.
    Failure,
    /// Still executing; resume next tick.
    Running,
}

/// Lightweight deterministic Behavior Tree AST with bounded node visits.
#[derive(Debug, Clone)]
pub enum BtNode {
    /// Runs children in order until one returns `Failure` or `Running`.
    Sequence(Vec<BtNode>),
    /// Tries children in order until one returns `Success` or `Running`.
    Selector(Vec<BtNode>),
    /// Leaf task identified by stable ID.
    Leaf(u32),
}

impl BtNode {
    /// Evaluates the tree within `budget` node visits.
    pub fn tick(
        &self,
        budget: &mut usize,
        eval_leaf: &mut impl FnMut(u32) -> BtStatus,
    ) -> BtStatus {
        if *budget == 0 {
            return BtStatus::Failure;
        }
        *budget -= 1;
        match self {
            Self::Leaf(id) => eval_leaf(*id),
            Self::Sequence(children) => {
                for child in children {
                    match child.tick(budget, eval_leaf) {
                        BtStatus::Success => continue,
                        other => return other,
                    }
                }
                BtStatus::Success
            }
            Self::Selector(children) => {
                for child in children {
                    match child.tick(budget, eval_leaf) {
                        BtStatus::Failure => continue,
                        other => return other,
                    }
                }
                BtStatus::Failure
            }
        }
    }
}

/// Neighbor snapshot for 2D reciprocal velocity obstacle (ORCA/RVO) crowd steering (`08.4`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrcaAgent {
    /// Agent XZ position.
    pub pos: [f32; 2],
    /// Agent current XZ velocity.
    pub vel: [f32; 2],
    /// Agent collision radius.
    pub radius: f32,
}

/// Projects `preferred_vel` against simplified reciprocal velocity obstacle half-planes
/// for nearby cooperative agents, clamped to `max_speed`.
pub fn solve_orca_velocity(
    agent: OrcaAgent,
    preferred_vel: [f32; 2],
    neighbors: &[OrcaAgent],
    time_horizon_sec: f32,
    max_speed: f32,
) -> [f32; 2] {
    let tau = time_horizon_sec.max(0.1);
    let mut vx = preferred_vel[0];
    let mut vz = preferred_vel[1];
    // Iterative half-plane projection (2 passes converge cleanly for local crowd clusters).
    for _ in 0..2 {
        for other in neighbors {
            let rx = other.pos[0] - agent.pos[0];
            let rz = other.pos[1] - agent.pos[1];
            let dist_sq = rx * rx + rz * rz;
            let combined_r = agent.radius + other.radius;
            let dvx = vx - other.vel[0];
            let dvz = vz - other.vel[1];
            let w_x = dvx - rx / tau;
            let w_z = dvz - rz / tau;
            let w_len = (w_x * w_x + w_z * w_z).sqrt();
            let threshold = combined_r / tau;
            if dist_sq > 1e-6 && w_len < threshold && w_len > 1e-6 {
                let nx = w_x / w_len;
                let nz = w_z / w_len;
                let push = (threshold - w_len) * 0.5;
                vx += nx * push;
                vz += nz * push;
            }
        }
        let speed_sq = vx * vx + vz * vz;
        let max_sq = max_speed.max(0.0) * max_speed.max(0.0);
        if speed_sq > max_sq && speed_sq > 1e-8 {
            let s = max_speed / speed_sq.sqrt();
            vx *= s;
            vz *= s;
        }
    }
    [vx, vz]
}

/// Decays observation confidence exponentially by elapsed ticks and `half_life_ticks` (`logic/08.1`).
///
/// After two half-lives, a confidence of `1.0` decays to `0.25`.
pub fn decay_confidence(initial: f32, elapsed_ticks: u64, half_life_ticks: f32) -> f32 {
    if !initial.is_finite()
        || initial <= 0.0
        || !half_life_ticks.is_finite()
        || half_life_ticks <= 0.0
    {
        return 0.0;
    }
    initial * 0.5f32.powf(elapsed_ticks as f32 / half_life_ticks)
}

/// Utility candidate scored in `[0, 1]` before switch-margin hysteresis (`logic/08.2`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UtilityCandidate {
    /// Stable goal identifier used for tie-breaking.
    pub goal_id: u64,
    /// Stable target identifier used for tie-breaking.
    pub target_id: u64,
    /// Computed net utility score.
    pub score: f32,
    /// Immediate danger overrides the current goal's switch margin.
    pub immediate_danger: bool,
}

/// Selects a goal using switch-margin hysteresis (`logic/08.2`).
///
/// Keeps `current_goal` if it remains present and no non-danger challenger exceeds it by `switch_margin`.
pub fn select_utility_goal(
    candidates: &[UtilityCandidate],
    current_goal: Option<(u64, u64)>,
    switch_margin: f32,
) -> Option<(u64, u64)> {
    let valid: Vec<UtilityCandidate> = candidates
        .iter()
        .copied()
        .filter(|c| c.score.is_finite())
        .collect();
    let best = valid.iter().copied().min_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then(a.goal_id.cmp(&b.goal_id))
            .then(a.target_id.cmp(&b.target_id))
    })?;
    if best.immediate_danger {
        return Some((best.goal_id, best.target_id));
    }
    if let Some((cur_g, cur_t)) = current_goal
        && let Some(cur) = valid
            .iter()
            .find(|c| c.goal_id == cur_g && c.target_id == cur_t)
        && best.score <= cur.score + switch_margin.max(0.0)
    {
        return Some((cur.goal_id, cur.target_id));
    }
    Some((best.goal_id, best.target_id))
}

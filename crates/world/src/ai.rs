//! Bounded navigation on authored waypoints and a guard driven by permitted observations.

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
        }
        Ok(Self {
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
        link.open = open;
        Ok(())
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
                let next = cost + u64::from(link.cost.get());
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
    /// Investigate a projected acoustic observation.
    Investigate(WaypointId),
}

/// Guard memory scoped to one agent by its host.
#[derive(Debug)]
pub struct Guard {
    patrol: WaypointId,
    memory_ticks: NonZeroU32,
    hearing: Option<(u64, WaypointId)>,
}

impl Guard {
    /// Configure the patrol point and evidence lifetime.
    pub fn new(patrol: WaypointId, memory_ticks: NonZeroU32) -> Self {
        Self {
            patrol,
            memory_ticks,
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
        if let Some((heard, target)) = self.hearing
            && let Some(age) = tick.checked_sub(heard)
        {
            if age < u64::from(self.memory_ticks.get()) {
                return Goal::Investigate(target);
            }
            self.hearing = None;
        }
        Goal::Patrol(self.patrol)
    }

    /// Drop the current observation on interruption, revocation, or scene retirement.
    pub fn clear_hearing(&mut self) {
        self.hearing = None;
    }
}

/// Decays observation confidence exponentially by elapsed ticks and `half_life_ticks` (`logic/08.1`).
///
/// After two half-lives, a confidence of `1.0` decays to `0.25`.
pub fn decay_confidence(initial: f32, elapsed_ticks: u64, half_life_ticks: f32) -> f32 {
    if !initial.is_finite() || initial <= 0.0 || !half_life_ticks.is_finite() || half_life_ticks <= 0.0 {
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

//! Reverse Dijkstra for groups moving toward one destination.
use super::{NavError, Navigation, WaypointId};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

/// Exact cost and downhill neighbor for each waypoint that can reach a goal.
/// Borrowed from Navigation so link edits cannot leave callers with stale fields.
#[derive(Debug)]
pub struct FlowField {
    goal: WaypointId,
    routes: BTreeMap<WaypointId, (u64, WaypointId)>,
}

impl FlowField {
    /// Minimum traversal cost, or None for unreachable or unknown starts.
    pub fn cost(&self, start: WaypointId) -> Option<u64> {
        self.routes.get(&start).map(|&(cost, _)| cost)
    }

    /// First step on a cheapest route. None at the goal or if unreachable.
    pub fn next_step(&self, start: WaypointId) -> Option<WaypointId> {
        self.routes
            .get(&start)
            .and_then(|&(_, next)| (start != self.goal).then_some(next))
    }
}

impl Navigation {
    /// Cache one destination until a link changes or another field succeeds.
    /// Cache hits cost zero expansions. A miss charges one expansion per
    /// reachable waypoint, including the goal. Never publish a partial field.
    pub fn flow_field(
        &mut self,
        goal: WaypointId,
        max_expansions: usize,
    ) -> Result<&FlowField, NavError> {
        if !self.positions.contains_key(&goal) {
            return Err(NavError::UnknownWaypoint(goal));
        }
        if self.field.as_ref().is_none_or(|f| f.goal != goal) {
            let mut routes = BTreeMap::from([(goal, (0, goal))]);
            let mut frontier = BinaryHeap::from([Reverse((0_u64, goal))]);
            let mut remaining = max_expansions;
            while let Some(Reverse((cost, at))) = frontier.pop() {
                if routes[&at].0 != cost {
                    continue;
                }
                remaining = remaining.checked_sub(1).ok_or(NavError::BudgetExhausted)?;
                for &from in self.incoming.get(&at).into_iter().flatten() {
                    let link = &self.outgoing[&from][&at];
                    if !link.open {
                        continue;
                    }
                    let next = cost.saturating_add(u64::from(link.cost.get()));
                    if routes.get(&from).is_none_or(|&(old, _)| next < old) {
                        routes.insert(from, (next, at));
                        frontier.push(Reverse((next, from)));
                    }
                }
            }
            self.field = Some(FlowField { goal, routes });
        }
        Ok(self.field.as_ref().unwrap())
    }
}

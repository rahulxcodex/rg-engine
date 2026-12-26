//! Short-term, per-guard player movement memory.
use super::{Goal, Guard, Navigation, WaypointId};
use std::collections::{BTreeMap, VecDeque};

#[derive(Debug)]
struct Transition {
    approach: Option<WaypointId>,
    from: WaypointId,
    to: WaypointId,
}

#[derive(Debug, Default)]
pub(super) struct Pursuit {
    pub(super) last: Option<(u64, WaypointId)>,
    approach: Option<WaypointId>,
    history: VecDeque<Transition>,
}

impl Pursuit {
    // Prefer the direction of approach at intersections. Back off only when
    // the specific context is sparse, never when it is well sampled but split.
    fn predict(&self, from: WaypointId) -> Option<WaypointId> {
        for contextual in [true, false] {
            if contextual && self.approach.is_none() {
                continue;
            }
            let mut counts = BTreeMap::new();
            let mut total = 0;
            for step in self
                .history
                .iter()
                .rev()
                .filter(|step| step.from == from && (!contextual || step.approach == self.approach))
                .take(8)
            {
                *counts.entry(step.to).or_insert(0) += 1;
                total += 1;
            }
            if total >= 3 {
                return counts
                    .into_iter()
                    .find(|&(_, n)| 3 * n >= 2 * total)
                    .map(|(id, _)| id);
            }
        }
        None
    }
}

impl Guard {
    /// Feed one authorized, committed sighting of the same player per tick.
    /// Call clear_sight on target changes, revocation or scene retirement.
    /// Duplicate ticks, stale samples and unknown waypoints are ignored.
    pub fn observe_sight(&mut self, tick: u64, at: WaypointId, nav: &Navigation) {
        if nav.position(at).is_none() {
            return;
        }
        let memory = u64::from(self.memory_ticks.get());
        let p = &mut self.pursuit;
        if let Some((last, from)) = p.last {
            if tick <= last {
                return;
            }
            if tick - last >= memory {
                *p = Pursuit::default();
            } else if tick - last != 1 {
                p.approach = None;
            } else if from != at {
                if nav.is_open(from, at) {
                    if p.history.len() == 64 {
                        p.history.pop_front();
                    }
                    p.history.push_back(Transition {
                        approach: p.approach,
                        from,
                        to: at,
                    });
                    p.approach = Some(from);
                } else {
                    p.approach = None;
                }
            }
        }
        p.last = Some((tick, at));
    }

    /// Forget both the sighting and learned transitions.
    pub fn clear_sight(&mut self) {
        self.pursuit = Pursuit::default();
    }

    /// Investigate a likely exit after losing sight for at least one tick.
    /// Falls back to the freshest evidence or patrol. Never extends the
    /// sighting's lifetime or records the prediction as an observation.
    ///
    /// A player repeatedly circles a junction. After losing sight, two
    /// guards can share a field for the predicted exit if both are
    /// authorized to investigate it.
    /// ```
    /// use glam::Vec3;
    /// use rg_world::ai::{Goal, Guard, Link, Navigation, WaypointId as W};
    /// use std::num::NonZeroU32;
    ///
    /// let mut nav = Navigation::new(
    ///     [(W(0), Vec3::ZERO), (W(1), Vec3::X), (W(2), Vec3::Z)],
    ///     [(0, 1), (1, 2), (2, 0)].map(|(a, b)| Link {
    ///         from: W(a), to: W(b), open: true, cost: NonZeroU32::MIN,
    ///     }),
    /// ).unwrap();
    /// let mut guard = Guard::new(W(2), NonZeroU32::new(60).unwrap());
    /// for tick in 0..=9 {
    ///     guard.observe_sight(tick, W((tick % 3) as u32), &nav);
    /// }
    /// let Goal::Investigate(exit) = guard.search_goal(10, &nav) else { panic!() };
    /// assert_eq!(exit, W(1));
    /// let field = nav.flow_field(exit, 3).unwrap();
    /// assert_eq!(field.next_step(W(2)), Some(W(0)));
    /// assert_eq!(field.next_step(W(0)), Some(W(1)));
    /// ```
    pub fn search_goal(&mut self, tick: u64, nav: &Navigation) -> Goal {
        let fallback = self.goal(tick);
        if let Some((seen, from)) = self.pursuit.last
            && seen < tick
            && self
                .hearing
                .is_none_or(|(heard, _)| heard <= seen || heard > tick)
            && let Some(next) = self.pursuit.predict(from)
            && nav.is_open(from, next)
        {
            return Goal::Investigate(next);
        }
        fallback
    }
}

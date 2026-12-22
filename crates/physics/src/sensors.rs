use crate::{
    ColliderKey, Layers, PhysicsError, QueryScene, SceneCollider,
    query_scene::{intersects, isometry, rotation_delta, vector},
};
use glam::Vec3;
use parry3d::{
    na::Point3,
    query::{self, NonlinearRigidMotion},
};
use rg_core::EntityId;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SensorPair {
    pub sensor: EntityId,
    pub other: EntityId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum OverlapPhase {
    Enter,
    Stay,
    Exit,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OverlapEvent {
    pub pair: SensorPair,
    pub phase: OverlapPhase,
    /// Fraction through the tick. Discrete overlap transitions are committed at 1.
    pub time: f32,
}

#[derive(Debug, Default)]
pub struct SensorTracker {
    pairs: BTreeSet<SensorPair>,
    continuous: BTreeSet<ColliderKey>,
    previous: BTreeMap<ColliderKey, SceneCollider>,
}

impl SensorTracker {
    pub fn set_continuous(&mut self, key: ColliderKey, enabled: bool) {
        if enabled {
            self.continuous.insert(key);
        } else {
            self.continuous.remove(&key);
        }
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Removes all tracked state belonging to `owner` so unloading never leaks into a reused slot.
    pub fn unload_entity(&mut self, owner: EntityId) {
        self.pairs.retain(|p| p.sensor != owner && p.other != owner);
        self.continuous.retain(|k| k.owner != owner);
        self.previous.retain(|k, _| k.owner != owner);
    }

    /// Compare committed poses after motion. Pass only live, same-epoch collider identities.
    pub fn update(&mut self, scene: &QueryScene) -> Result<Vec<OverlapEvent>, PhysicsError> {
        let mut present = BTreeSet::new();
        let mut crossings: BTreeMap<SensorPair, (f32, f32)> = BTreeMap::new();
        let relevant: BTreeMap<_, _> = scene
            .iter()
            .filter(|(_, c)| c.sensor || c.mask.intersects(Layers::SENSOR))
            .map(|(key, collider)| (key, collider.clone()))
            .collect();

        for (&key, sensor) in &relevant {
            if !sensor.sensor {
                continue;
            }
            let filter = crate::QueryFilter {
                source: sensor.layers,
                ..crate::QueryFilter::new(sensor.mask).excluding(key.owner)
            };
            for (other_key, other) in scene.candidates(sensor.shape.bounds(sensor.pose)?, filter) {
                if intersects(&sensor.shape, isometry(sensor.pose), other)? {
                    present.insert(SensorPair {
                        sensor: key.owner,
                        other: other_key.owner,
                    });
                }
            }
            let Some(old_sensor) = self
                .previous
                .get(&key)
                .filter(|_| self.continuous.contains(&key))
            else {
                continue;
            };
            let sensor_moved = old_sensor.pose != sensor.pose;
            for (&other_key, other) in &relevant {
                if other_key.owner == key.owner
                    || !other.layers.intersects(sensor.mask)
                    || !sensor.layers.intersects(other.mask)
                    || !other.shape.convex
                {
                    continue;
                }
                let Some(old_other) = self.previous.get(&other_key) else {
                    continue;
                };
                if !sensor_moved && old_other.pose == other.pose {
                    continue;
                }
                let pair = SensorPair {
                    sensor: key.owner,
                    other: other_key.owner,
                };
                if self.pairs.contains(&pair)
                    || present.contains(&pair)
                    || !swept_region(old_sensor, sensor)?
                        .intersects(swept_region(old_other, other)?)
                {
                    continue;
                }
                if let Some(entry) = crossing(old_sensor, sensor, old_other, other)? {
                    let exit = crossing(sensor, old_sensor, other, old_other)?
                        .map_or(entry, |rev| (1.0 - rev).max(entry));
                    let span = crossings.entry(pair).or_insert((entry, exit));
                    span.0 = span.0.min(entry);
                    span.1 = span.1.max(exit);
                }
            }
        }
        let event = |pair, phase| OverlapEvent {
            pair,
            phase,
            time: 1.0,
        };
        let mut events: Vec<_> = present
            .iter()
            .map(|&pair| {
                event(
                    pair,
                    if self.pairs.contains(&pair) {
                        OverlapPhase::Stay
                    } else {
                        OverlapPhase::Enter
                    },
                )
            })
            .collect();
        events.extend(
            self.pairs
                .difference(&present)
                .map(|&pair| event(pair, OverlapPhase::Exit)),
        );
        for (pair, (entry, exit)) in crossings {
            if !present.contains(&pair) {
                events.push(OverlapEvent {
                    pair,
                    phase: OverlapPhase::Enter,
                    time: entry,
                });
                events.push(OverlapEvent {
                    pair,
                    phase: OverlapPhase::Exit,
                    time: exit,
                });
            }
        }
        events.sort_unstable_by(|a, b| {
            a.time
                .total_cmp(&b.time)
                .then(a.pair.cmp(&b.pair))
                .then(a.phase.cmp(&b.phase))
        });
        self.pairs = present;
        self.previous = relevant;
        self.continuous
            .retain(|key| scene.get(*key).is_some_and(|c| c.sensor));
        Ok(events)
    }
}

fn swept_region(from: &SceneCollider, to: &SceneCollider) -> Result<rg_core::Aabb, PhysicsError> {
    let bounds = to.shape.bounds(rg_core::Pose::IDENTITY)?;
    let radius = Vec3::splat(bounds.min().abs().max(bounds.max().abs()).length());
    let a = from.pose.position();
    let b = to.pose.position();
    rg_core::Aabb::new(a.min(b) - radius, a.max(b) + radius).ok_or(PhysicsError::InvalidInput)
}

fn crossing(
    a: &SceneCollider,
    b: &SceneCollider,
    c: &SceneCollider,
    d: &SceneCollider,
) -> Result<Option<f32>, PhysicsError> {
    let motion = |start: &SceneCollider, end: &SceneCollider| {
        let rotation = rotation_delta(start.pose, end.pose);
        NonlinearRigidMotion::new(
            isometry(start.pose),
            Point3::origin(),
            vector(end.pose.position() - start.pose.position()),
            vector(rotation),
        )
    };
    query::cast_shapes_nonlinear(
        &motion(a, b),
        &*b.shape.shape,
        &motion(c, d),
        &*d.shape.shape,
        0.0,
        1.0,
        true,
    )
    .map(|hit| hit.map(|hit| hit.time_of_impact))
    .map_err(|_| PhysicsError::UnsupportedShape)
}

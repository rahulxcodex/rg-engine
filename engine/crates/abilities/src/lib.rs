//! Optional fixed-step ability owner. A host supplies post-motion contacts and
//! applies committed effects in the following phase. IDs are catalog-local.
#![forbid(unsafe_code)]
pub mod progression;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
pub type Id = u32;
pub type Tick = u64;
/// Packed entity identity including generation.
pub type Handle = u64;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Owner,
    Surface {
        meters: f32,
    },
    Cone {
        meters: f32,
        degrees: f32,
        limit: u8,
    },
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Effect {
    Sound(f32),
    Modifier {
        attribute: Id,
        factor: f32,
        duration: Tick,
    },
    Interrupt {
        duration: Tick,
        resistance: Tick,
    },
}
#[derive(Clone, Debug)]
pub struct Action {
    pub shape: Shape,
    pub windup: Tick,
    pub recovery: Tick,
    pub cooldown: Tick,
    pub group: Id,
    pub shared: Tick,
    pub costs: BTreeMap<Id, u32>,
    pub required: u64,
    pub blocked: u64,
    pub effects: Vec<Effect>,
    pub cue: Id,
}
#[derive(Clone, Copy, Debug)]
pub struct Pool {
    pub cap: u32,
    pub initial: u32,
    pub delay: Tick,
    pub cadence: Option<Tick>,
}
pub struct Catalog {
    revision: Id,
    pools: BTreeMap<Id, Pool>,
    actions: BTreeMap<Id, Action>,
}
impl Catalog {
    pub fn new(
        revision: Id,
        pools: BTreeMap<Id, Pool>,
        actions: BTreeMap<Id, Action>,
    ) -> Result<Self, (Id, &'static str)> {
        for (&id, p) in &pools {
            if p.cap == 0 || p.initial > p.cap || p.cadence == Some(0) {
                return Err((id, "check pool cap, initial stock and cadence"));
            }
        }
        for (&id, a) in &actions {
            if a.cue == 0
                || a.required & a.blocked != 0
                || a.windup == 0
                || a.effects.is_empty()
                || a.effects.len() > 16
            {
                return Err((id, "check cue, tags, positive windup and 1..16 effects"));
            }
            for (key, cost) in &a.costs {
                if !pools.get(key).is_some_and(|p| *cost <= p.cap) {
                    return Err((id, "cost needs an existing pool with sufficient cap"));
                }
            }
            let positive = |v: f32| v.is_finite() && v > 0.;
            if !match a.shape {
                Shape::Owner => true,
                Shape::Surface { meters } => positive(meters),
                Shape::Cone {
                    meters,
                    degrees,
                    limit,
                } => positive(meters) && positive(degrees) && degrees <= 180. && limit > 0,
            } {
                return Err((id, "invalid shape range, half angle or limit"));
            }
            let mut lifetime = None;
            for effect in &a.effects {
                if let Effect::Modifier { duration, .. } = effect
                    && lifetime.replace(*duration).is_some_and(|d| d != *duration)
                {
                    return Err((id, "modifiers on the same action must share a lifetime"));
                }
                if !match *effect {
                    Effect::Sound(radius) => positive(radius),
                    Effect::Modifier {
                        factor, duration, ..
                    } => factor.is_finite() && factor >= 0. && duration > 0,
                    Effect::Interrupt {
                        duration,
                        resistance,
                    } => {
                        matches!(a.shape, Shape::Cone { .. })
                            && duration > 0
                            && resistance >= duration
                    }
                } {
                    return Err((id, "check effect magnitude, duration and recipient"));
                }
            }
        }
        Ok(Self {
            revision,
            pools,
            actions,
        })
    }
    pub fn action(&self, id: Id) -> Option<&Action> {
        self.actions.get(&id)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contact {
    pub entity: Handle,
    pub local_mm: [i32; 3],
}
/// Visibility, category and team filtering are owned by the scene. A surface
/// query must return the first hit only. A cone can include duplicate colliders.
pub struct Hit {
    pub contact: Contact,
    pub meters: f32,
    pub cosine: f32,
}
pub trait Scene {
    fn query(&self, shape: Shape, pinned: Option<Contact>) -> Vec<Hit>;
}
fn targets(
    scene: &impl Scene,
    shape: Shape,
    pinned: Option<Contact>,
) -> Result<Vec<Contact>, Reason> {
    let (range, cos, limit) = match shape {
        Shape::Owner => return Ok(vec![]),
        Shape::Surface { meters } => (meters, -1., 1),
        Shape::Cone {
            meters,
            degrees,
            limit,
        } => (meters, degrees.to_radians().cos(), limit as usize),
    };
    let mut hits = scene.query(shape, pinned);
    hits.retain(|h| {
        (0.0..=range).contains(&h.meters)
            && (cos..=1.).contains(&h.cosine)
            && pinned.is_none_or(|p| p == h.contact)
    });
    hits.sort_by_key(|h| {
        (
            (h.meters * 1000.).round() as u64,
            h.contact.entity,
            h.contact.local_mm,
        )
    });
    let mut seen = BTreeSet::new();
    let result: Vec<_> = hits
        .into_iter()
        .filter(|h| seen.insert(h.contact.entity))
        .take(limit)
        .map(|h| h.contact)
        .collect();
    if result.is_empty() {
        Err(Reason::Unavailable)
    } else {
        Ok(result)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub seq: u64,
    pub cast: Option<Id>,
    pub cancel: bool,
    /// Only legal gear requests, with their hand durations.
    pub reload: Option<Tick>,
    pub throw: Option<Tick>,
    pub fire: Option<Tick>,
    pub swap: Option<Tick>,
    pub disabled: bool,
    pub tags: u64,
    pub paused: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reason {
    Unknown,
    Disabled,
    Locked,
    Busy,
    Tags,
    Cooldown,
    Stock,
    Unavailable,
    Duplicate,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gear {
    Reload,
    Throw,
    Fire,
    Swap,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Start(Id),
    Reject(Reason),
    Cancel(Id),
    Gear(Gear),
    Commit {
        actor: Handle,
        epoch: u64,
        seq: u64,
        id: Id,
        targets: Vec<Contact>,
        cue: Id,
        effects: Vec<Effect>,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Cast {
    id: Id,
    due: Tick,
    seq: u64,
    pinned: Option<Contact>,
    held: BTreeMap<Id, u32>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Stock {
    current: u32,
    next: Option<Tick>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Actor {
    actor: Handle,
    epoch: u64,
    revision: Id,
    now: Tick,
    last: Option<u64>,
    sources: BTreeMap<Id, BTreeSet<Id>>,
    stock: BTreeMap<Id, Stock>,
    personal: BTreeMap<Id, Tick>,
    groups: BTreeMap<Id, Tick>,
    hands: Tick,
    cast: Option<Cast>,
    active: BTreeMap<Id, Tick>,
}
impl Actor {
    pub fn new(actor: Handle, c: &Catalog) -> Self {
        Self {
            actor,
            epoch: 0,
            revision: c.revision,
            now: 0,
            last: None,
            sources: BTreeMap::new(),
            stock: c
                .pools
                .iter()
                .map(|(&id, p)| {
                    (
                        id,
                        Stock {
                            current: p.initial,
                            next: None,
                        },
                    )
                })
                .collect(),
            personal: BTreeMap::new(),
            groups: BTreeMap::new(),
            hands: 0,
            cast: None,
            active: BTreeMap::new(),
        }
    }
    pub fn now(&self) -> Tick {
        self.now
    }
    pub fn identity(&self) -> (Handle, u64) {
        (self.actor, self.epoch)
    }
    pub fn grant(&mut self, id: Id, source: Id) {
        self.sources.entry(id).or_default().insert(source);
    }
    pub fn sources(&self) -> &BTreeMap<Id, BTreeSet<Id>> {
        &self.sources
    }
    pub fn revoke(&mut self, id: Id, source: Id) {
        if let Some(set) = self.sources.get_mut(&id) {
            set.remove(&source);
            if set.is_empty() {
                self.sources.remove(&id);
                self.active.remove(&id);
                if self.cast.as_ref().is_some_and(|a| a.id == id) {
                    self.cancel();
                }
            }
        }
    }
    pub fn cancel(&mut self) -> Option<Id> {
        self.cast.take().map(|a| a.id)
    }
    pub fn end(&mut self, id: Id) {
        self.active.remove(&id);
    }
    pub fn active(&self, id: Id) -> Tick {
        self.active
            .get(&id)
            .copied()
            .unwrap_or(0)
            .saturating_sub(self.now)
    }
    pub fn factor(&self, c: &Catalog, attribute: Id) -> f32 {
        self.factor_at(c, attribute, self.now)
    }
    /// Resolve sound and other phase-five modifiers at the tick just stepped.
    pub fn factor_at(&self, c: &Catalog, attribute: Id, tick: Tick) -> f32 {
        self.active
            .keys()
            .filter(|id| self.active[id] > tick)
            .flat_map(|id| &c.actions[id].effects)
            .filter_map(|e| match *e {
                Effect::Modifier {
                    attribute: k,
                    factor,
                    ..
                } if k == attribute => Some(factor),
                _ => None,
            })
            .product()
    }
    pub fn winding(&self) -> Option<(Id, Tick)> {
        self.cast.as_ref().map(|a| (a.id, a.due - self.now))
    }
    pub fn recovery(&self) -> Tick {
        self.hands.saturating_sub(self.now)
    }
    /// Current, held and ticks until the next credit.
    pub fn pool(&self, id: Id) -> Option<(u32, u32, Option<Tick>)> {
        let s = self.stock.get(&id)?;
        Some((
            s.current,
            self.cast
                .as_ref()
                .and_then(|a| a.held.get(&id))
                .copied()
                .unwrap_or(0),
            s.next.map(|t| t.saturating_sub(self.now)),
        ))
    }
    pub fn cooldown(&self, c: &Catalog, id: Id) -> Option<(Tick, Tick)> {
        let group = c.action(id)?.group;
        Some((
            self.personal
                .get(&id)
                .copied()
                .unwrap_or(0)
                .saturating_sub(self.now),
            self.groups
                .get(&group)
                .copied()
                .unwrap_or(0)
                .saturating_sub(self.now),
        ))
    }
    /// Preview never queries the scene or reveals hidden recipients.
    pub fn check(&self, c: &Catalog, id: Id, input: &Input) -> Result<(), Reason> {
        let a = c.action(id).ok_or(Reason::Unknown)?;
        if self.revision != c.revision || input.disabled || input.paused {
            return Err(Reason::Disabled);
        }
        if !self.sources.contains_key(&id) {
            return Err(Reason::Locked);
        }
        if self.cast.is_some() || self.recovery() > 0 {
            return Err(Reason::Busy);
        }
        if input.tags & a.required != a.required || input.tags & a.blocked != 0 {
            return Err(Reason::Tags);
        }
        if self.cooldown(c, id) != Some((0, 0)) || self.active(id) > 0 {
            return Err(Reason::Cooldown);
        }
        if a.costs
            .iter()
            .any(|(k, v)| self.stock.get(k).is_none_or(|pool| pool.current < *v))
        {
            return Err(Reason::Stock);
        }
        Ok(())
    }
    /// Validate a phase-six snapshot before exposing it to any commands.
    pub fn restore(&mut self, c: &Catalog) -> Result<(), Reason> {
        if self.revision != c.revision
            || self.now > u64::MAX / 2
            || self.cast.is_some()
            || self.stock.len() != c.pools.len()
            || self.sources.values().any(BTreeSet::is_empty)
            || self
                .sources
                .keys()
                .chain(self.personal.keys())
                .any(|id| c.action(*id).is_none())
            || self
                .groups
                .keys()
                .any(|group| !c.actions.values().any(|a| a.group == *group))
        {
            return Err(Reason::Unknown);
        }
        for (id, stock) in &self.stock {
            let pool = c.pools.get(id).ok_or(Reason::Unknown)?;
            if stock.current > pool.cap {
                return Err(Reason::Stock);
            }
            if let Some(due) = stock.next {
                let cadence = pool.cadence.ok_or(Reason::Stock)?;
                let remaining = due.checked_sub(self.now).ok_or(Reason::Stock)?;
                if stock.current == pool.cap || remaining > pool.delay.saturating_add(cadence) {
                    return Err(Reason::Stock);
                }
            } else if pool.cadence.is_some() && stock.current < pool.initial {
                return Err(Reason::Stock);
            }
        }
        for (&id, &until) in &self.active {
            let action = c.action(id).ok_or(Reason::Unknown)?;
            let remaining = until.checked_sub(self.now).ok_or(Reason::Unknown)?;
            let valid = action.effects.iter().any(
                |effect| matches!(effect,Effect::Modifier{duration,..} if remaining<=*duration),
            );
            if !self.sources.contains_key(&id) || !valid {
                return Err(Reason::Unknown);
            }
        }
        self.epoch = self.epoch.checked_add(1).ok_or(Reason::Unknown)?;
        self.last = None;
        Ok(())
    }
    /// Advance one active tick, including ticks without an input edge.
    pub fn step(&mut self, c: &Catalog, i: Input, scene: &impl Scene) -> Vec<Event> {
        if i.paused {
            return vec![];
        }
        if c.revision != self.revision
            || self.stock.keys().ne(c.pools.keys())
            || self
                .cast
                .as_ref()
                .is_some_and(|cast| c.action(cast.id).is_none())
        {
            self.cancel();
            return vec![Event::Reject(Reason::Unknown)];
        }
        let t = self.now;
        self.active.retain(|_, until| *until > t);
        for (&k, s) in &mut self.stock {
            if s.next == Some(t) {
                let p = c.pools[&k];
                s.current += 1;
                s.next = p
                    .cadence
                    .filter(|_| s.current < p.cap)
                    .map(|d| t.saturating_add(d));
            }
        }
        let edge = i.cast.is_some()
            || i.cancel
            || i.swap.is_some()
            || i.reload.is_some()
            || i.throw.is_some()
            || i.fire.is_some();
        let fresh = edge && self.last.is_none_or(|last| i.seq > last);
        let mut out = vec![];
        if fresh {
            self.last = Some(i.seq)
        } else if edge {
            out.push(Event::Reject(Reason::Duplicate))
        }
        let swap = fresh && i.swap.is_some() && !i.disabled && self.recovery() == 0;
        if (i.disabled || fresh && i.cancel || swap)
            && let Some(id) = self.cancel()
        {
            out.push(Event::Cancel(id))
        }
        if swap {
            self.hands = t.saturating_add(i.swap.unwrap());
            out.push(Event::Gear(Gear::Swap));
        } else if self.cast.as_ref().is_some_and(|a| a.due <= t) {
            let cast = self.cast.take().unwrap();
            let id = cast.id;
            let a = &c.actions[&id];
            let result = self
                .check(c, id, &i)
                .and_then(|_| targets(scene, a.shape, cast.pinned));
            if let Ok(targets) = result
                && cast.held == a.costs
            {
                for (&k, &cost) in &a.costs {
                    let s = self.stock.get_mut(&k).unwrap();
                    s.current -= cost;
                    let p = c.pools[&k];
                    if cost > 0 {
                        s.next = p
                            .cadence
                            .map(|d| t.saturating_add(p.delay).saturating_add(d))
                    }
                }
                self.hands = t.saturating_add(a.recovery);
                self.personal.insert(id, t.saturating_add(a.cooldown));
                self.groups.insert(a.group, t.saturating_add(a.shared));
                for e in &a.effects {
                    if let Effect::Modifier { duration, .. } = e {
                        self.active.insert(id, t.saturating_add(*duration));
                    }
                }
                out.push(Event::Commit {
                    actor: self.actor,
                    epoch: self.epoch,
                    seq: cast.seq,
                    id,
                    targets,
                    cue: a.cue,
                    effects: a.effects.clone(),
                });
            } else {
                out.push(Event::Cancel(id))
            }
        } else if fresh && !i.cancel {
            if i.disabled || self.cast.is_some() || self.recovery() > 0 {
                out.push(Event::Reject(if i.disabled {
                    Reason::Disabled
                } else {
                    Reason::Busy
                }));
            } else if let Some((kind, d)) = i
                .reload
                .map(|d| (Gear::Reload, d))
                .or(i.throw.map(|d| (Gear::Throw, d)))
            {
                self.hands = t.saturating_add(d);
                out.push(Event::Gear(kind))
            } else {
                if let Some(id) = i.cast {
                    match self
                        .check(c, id, &i)
                        .and_then(|_| targets(scene, c.actions[&id].shape, None))
                    {
                        Err(reason) => out.push(Event::Reject(reason)),
                        Ok(hits) => {
                            let a = &c.actions[&id];
                            self.cast = Some(Cast {
                                id,
                                due: t.saturating_add(a.windup),
                                seq: i.seq,
                                held: a.costs.clone(),
                                pinned: if matches!(a.shape, Shape::Surface { .. }) {
                                    Some(hits[0])
                                } else {
                                    None
                                },
                            });
                            out.push(Event::Start(id))
                        }
                    }
                }
                if self.cast.is_none()
                    && let Some(d) = i.fire
                {
                    self.hands = t.saturating_add(d);
                    out.push(Event::Gear(Gear::Fire))
                }
            }
        }
        self.now += 1;
        out
    }
}

//! Opt-in offline host for the West Road reference room. No wave state.
#![forbid(unsafe_code)]
pub mod atlas;
mod build;
pub mod contracts;
pub mod defense;
pub mod dialogue;
pub mod engine_bridge;
pub mod exploration;
pub mod fixtures;
pub mod gear;
mod loadout;
pub mod mission;
pub mod phase1;
pub mod phase2;
pub mod phase3;
pub mod registry;
pub mod runner;
pub mod save;
mod skills;
pub mod systems;
pub mod valley;
pub mod valley_bridge;
pub mod weapons;
pub use build::*;
use rg_abilities::{progression::*, *};
use serde::{Deserialize, Serialize};
pub use skills::*;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Walker {
    pub id: Handle,
    pub position: [f32; 2],
    pub walls: u8,
    pub sees: bool,
    pub contact: bool,
    pub eligible: bool,
    pub stagger: Tick,
    pub resistant: Tick,
    memory: Option<(Tick, [f32; 2])>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goal {
    Pursue,
    Investigate([f32; 2]),
    Idle,
}
impl Walker {
    pub fn goal(&self, now: Tick) -> Goal {
        if self.contact || self.sees {
            return Goal::Pursue;
        }
        if let Some((heard, point)) = self.memory
            && now > heard
            && now - heard < 720
        {
            return Goal::Investigate(point);
        }
        Goal::Idle
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct World {
    pub car: Handle,
    pub metal: bool,
    pub door_closed: bool,
    pub smoke: bool,
    pub rain: bool,
    pub point: [f32; 2],
    pub aim: [f32; 2],
    pub walkers: Vec<Walker>,
    pub hp: u8,
    #[serde(default)]
    pub defense: defense::Defense,
}
impl Default for World {
    fn default() -> Self {
        Self {
            car: 10,
            metal: true,
            door_closed: false,
            smoke: false,
            rain: false,
            point: [12., 0.],
            aim: [1., 0.],
            hp: 100,
            defense: Default::default(),
            walkers: [[3., 0.], [9., 3.], [14., -2.], [18., 0.]]
                .into_iter()
                .enumerate()
                .map(|(i, position)| Walker {
                    id: i as Handle + 20,
                    position,
                    walls: if i == 3 { 2 } else { 0 },
                    sees: i == 0,
                    contact: false,
                    eligible: true,
                    stagger: 0,
                    resistant: 0,
                    memory: None,
                })
                .collect(),
        }
    }
}
struct View<'a>(&'a World, Tick);
impl Scene for View<'_> {
    fn query(&self, shape: Shape, pinned: Option<Contact>) -> Vec<Hit> {
        let w = self.0;
        if w.smoke {
            return vec![];
        }
        let hit = |entity, [x, y]: [f32; 2]| {
            let meters = x.hypot(y);
            let [u, v] = w.aim;
            Hit {
                contact: Contact {
                    entity,
                    local_mm: [0; 3],
                },
                meters,
                cosine: ((x * u + y * v) / (meters * u.hypot(v))).clamp(-1., 1.),
            }
        };
        match shape {
            Shape::Surface { .. } if w.metal && !w.door_closed => {
                let h = hit(w.car, w.point);
                if pinned.is_some() || h.cosine >= 0.9999 {
                    vec![h]
                } else {
                    vec![]
                }
            }
            Shape::Cone { .. } => w
                .walkers
                .iter()
                .filter(|a| {
                    a.eligible
                        && a.walls == 0
                        && a.resistant <= self.1
                        && (!w.door_closed || a.position[0] < 6.)
                })
                .map(|a| hit(a.id, a.position))
                .collect(),
            _ => vec![],
        }
    }
}
impl World {
    pub fn sound(&mut self, t: Tick, point: [f32; 2], radius: f32) {
        for a in &mut self.walkers {
            let range =
                radius * if self.rain { 0.75 } else { 1. } * 0.5_f32.powi(i32::from(a.walls));
            if a.eligible
                && !a.contact
                && !a.sees
                && (a.position[0] - point[0]).hypot(a.position[1] - point[1]) <= range
            {
                a.memory = Some((t, point))
            }
        }
    }
}
pub struct Room {
    slot: Id,
    actor: Actor,
    catalog: Catalog,
    progress: Progress,
    loadout: loadout::Loadout,
    pub world: World,
    pub valley: systems::ValleyWorldState,
    skills: Skills,
}
#[derive(Default)]
pub struct Frame {
    pub input: Input,
    pub sprint: bool,
    pub injury: u8,
    pub step_m: Option<f32>,
    pub horn: bool,
}
impl Room {
    pub fn actor(&self) -> &Actor {
        &self.actor
    }
    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }
    pub fn tick(&mut self, mut f: Frame) -> Vec<Event> {
        if f.input.paused {
            return vec![];
        }
        let t = self.actor.now();
        if let Some((item, _)) = self.world.defense.treatment
            && (f.input.cancel
                || f.sprint
                || (f.step_m.is_some()
                    && !(matches!(item, defense::Treatment::Wrap) && self.walk_wrapping())))
        {
            self.world.defense.treatment = None;
        }
        f.input.disabled |= self.world.hp == 0 || self.world.defense.treatment.is_some();
        self.valley.secrets.cool_all_pa(1);
        self.loadout.prepare(t, &mut f.input);
        let reader = self.loadout.reader_kind();
        use gear::ResonanceReaderKind::*;
        let visible = self.world.metal && !self.world.smoke && !self.world.door_closed;
        let mark = self
            .loadout
            .reader
            .active_knock_mark(t, visible, self.world.door_closed);
        let aim = self.world.aim;
        if reader == Some(RainlineKnock)
            && f.input.cast == Some(KNOCK)
            && mark == Some(self.world.point)
        {
            self.world.aim = self.world.point;
        }
        let mut events = self
            .actor
            .step(&self.catalog, f.input, &View(&self.world, t));
        self.world.aim = aim;
        for event in &events {
            match event {
                Event::Gear(Gear::Swap) => self.loadout.swap(),
                Event::Gear(Gear::Reload) => self.loadout.reload(t),
                Event::Gear(Gear::Fire) => {
                    if let Some(shot) = self.loadout.fire(t) {
                        self.actor.end(HUSH);
                        self.world.sound(t, [0.; 2], shot.noise_m);
                        self.world
                            .hit(shot, t, self.loadout.reader.snowglass_leaf_folded);
                        let padded = self.equipped().handling_fitting.as_deref() == Some("IC45");
                        let factor = self
                            .loadout
                            .reader
                            .consume_kiln_bell_recovery_factor(t, padded);
                        // Sight recovery is independent of cycling, hand ownership and cooldowns.
                        self.world.defense.aim_ready = t.saturating_add((15. * factor) as Tick);
                    }
                }
                Event::Commit {
                    id,
                    targets,
                    effects,
                    ..
                } => {
                    if *id != HUSH {
                        self.actor.end(HUSH)
                    }
                    for effect in effects {
                        match *effect {
                            Effect::Sound(radius) => self.world.sound(
                                t,
                                if *id == KNOCK {
                                    self.world.point
                                } else {
                                    [0.; 2]
                                },
                                radius,
                            ),
                            Effect::Interrupt {
                                duration,
                                resistance,
                            } => {
                                if *id == RECOIL
                                    && !targets.is_empty()
                                    && reader == Some(KilnBellRecoil)
                                {
                                    self.loadout.reader.record_kiln_bell_stagger(t, false);
                                }
                                for a in &mut self.world.walkers {
                                    if targets.iter().any(|c| c.entity == a.id) {
                                        a.stagger = t + duration;
                                        a.resistant = t + resistance;
                                    }
                                }
                            }
                            Effect::Modifier { .. } => {}
                        }
                    }
                }
                _ => {}
            }
        }
        f.injury = f.injury.saturating_add(self.world.advance_defense(t));
        self.resolve_treatment(f.injury);
        if f.sprint || f.injury > 0 {
            self.actor.end(HUSH)
        }
        if self.world.hp == 0
            && let Some(id) = self.actor.cancel()
        {
            events.push(Event::Cancel(id));
        }
        self.loadout.reader.update_snowglass_leaf(
            self.loadout.reader_kind() == Some(SnowglassHush) && self.actor.active(HUSH) > 0,
            false,
            false,
            false,
        );
        self.resolve_skills(t);
        if f.horn
            && self.world.hp > 0
            && let systems::fleet::HornOutcome::Sounded { radius_m } =
                self.valley.west_road_car.press_horn()
        {
            self.world.sound(t, self.world.point, f32::from(radius_m))
        }
        if let Some(m) = f.step_m {
            self.world.defense.walking_until = t.saturating_add(30);
            self.world
                .sound(t, [0.; 2], m * self.actor.factor_at(&self.catalog, STEP, t))
        }
        events
    }
}

#[cfg(target_arch = "wasm32")]
mod browser;

//! Skill hooks consume confirmed facts from their respective gameplay owners.
use super::*;
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Skills {
    encounter: u64,
    rescued: bool,
    heal: bool,
    shove: bool,
    brace_ready: Tick,
    fixtures: Build,
    relays: BTreeMap<Id, Speaker>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Speaker {
    pub point: [f32; 2],
    pub wired: bool,
    pub radius: f32,
    ready: Tick,
    due: Option<Tick>,
}
impl Skills {
    pub fn pending(&self) -> bool {
        self.heal || self.relays.values().any(|s| s.due.is_some())
    }
}
impl Room {
    fn has(&self, id: Id) -> bool {
        self.progress.learned().contains(&id)
    }
    pub fn walk_wrapping(&self) -> bool {
        self.has(51)
    }
    pub fn ally_call(&self, reported: Option<[f32; 2]>) -> Option<[f32; 2]> {
        reported.filter(|_| self.has(52))
    }
    pub fn inspect_vehicle(&self, m: f32) -> bool {
        self.has(61) && (0.0..=5.).contains(&m)
    }
    pub fn dismantle_bonus(&mut self, fixture: Id) -> u8 {
        u8::from(self.skills.fixtures.insert(fixture) && self.has(62))
    }
    pub fn can_fit(&self, at_camp: bool, owns_part: bool) -> bool {
        self.has(63) && at_camp && owns_part
    }
    pub fn can_repair(&self, stalled: bool, owns_kit: bool) -> bool {
        self.has(64) && stalled && owns_kit
    }
    pub fn climb(&self, base: f32) -> f32 {
        if self.has(71) { base * 0.85 } else { base }
    }
    pub fn landing(&self, base: f32, dry: bool) -> f32 {
        if self.has(72) && dry {
            base * 0.75
        } else {
            base
        }
    }
    pub fn retain_cargo(&self, shallow: bool) -> bool {
        self.has(73) && shallow
    }
    pub fn encounter(&mut self, id: u64) {
        if id > self.skills.encounter {
            self.skills.encounter = id;
            self.skills.shove = false;
            self.skills.rescued = false;
        }
    }
    pub fn brace(&mut self) -> bool {
        if !self.has(74) || self.actor.now() < self.skills.brace_ready || self.skills.shove {
            return false;
        }
        self.skills.shove = true;
        self.skills.brace_ready = self.actor.now() + 1200;
        true
    }
    pub fn free_shove(&mut self, legal: bool) -> bool {
        legal && self.has(74) && std::mem::take(&mut self.skills.shove)
    }
    pub fn rescue(&mut self) -> bool {
        if self.skills.rescued || self.skills.heal || !self.has(54) {
            return false;
        }
        self.skills.rescued = true;
        self.skills.heal = true;
        true
    }
    pub fn speaker(&mut self, id: Id, point: [f32; 2], radius: f32, wired: bool) {
        self.skills.relays.entry(id).or_insert(Speaker {
            point,
            radius,
            wired,
            ready: 0,
            due: None,
        });
    }
    pub fn radius(&self, id: Id) -> Option<f32> {
        self.skills
            .relays
            .get(&id)
            .filter(|_| self.has(41))
            .map(|s| s.radius)
    }
    pub fn route(&self, id: Id, observed: &[[f32; 2]]) -> Option<Vec<[f32; 2]>> {
        let s = self.skills.relays.get(&id)?;
        self.has(42).then(|| {
            observed
                .iter()
                .copied()
                .filter(|p| (p[0] - s.point[0]).hypot(p[1] - s.point[1]) <= s.radius)
                .collect()
        })
    }
    pub fn diversion(&mut self, ids: &[Id], delay: bool, cells: &mut u8) -> bool {
        let now = self.actor.now();
        if !matches!(ids.len(), 1 | 2)
            || ids.len() == 2 && (ids[0] == ids[1] || !self.has(44))
            || delay && !self.has(43)
            || usize::from(*cells) < ids.len()
            || ids.iter().any(|id| {
                !self
                    .skills
                    .relays
                    .get(id)
                    .is_some_and(|s| s.wired && s.ready <= now && s.due.is_none())
            })
        {
            return false;
        }
        *cells -= ids.len() as u8;
        for id in ids {
            let s = self.skills.relays.get_mut(id).unwrap();
            let due = now + if delay { 300 } else { 0 };
            s.due = Some(due);
            s.ready = due + 2700;
        }
        true
    }
    pub(crate) fn resolve_skills(&mut self, t: Tick) {
        if std::mem::take(&mut self.skills.heal) && self.world.hp > 0 {
            self.world.hp = (self.world.hp + 10).min(100)
        }
        for s in self.skills.relays.values_mut() {
            if s.due == Some(t) {
                s.due = None;
                self.world.sound(t, s.point, s.radius)
            }
        }
    }
}

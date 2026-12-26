//! Optional West Road practice encounter. All distances are metres from the
//! clinic doorway. The shutter is six metres down the road.
use super::*;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Defense {
    pub started: bool,
    #[serde(default)]
    pub shield: u8,
    #[serde(default)]
    pub bleeding: bool,
    #[serde(default)]
    pub treatment: Option<(Treatment, Tick)>,
    health: BTreeMap<Handle, u16>,
    next_bite: Tick,
    pub aim_ready: Tick,
    pub walking_until: Tick,
}

impl World {
    pub fn start_defense(&mut self) {
        let shield = self.defense.shield;
        let (rain, point, car) = (self.rain, self.point, self.car);
        *self = Self {
            rain,
            point,
            car,
            ..Self::default()
        };
        self.defense.shield = shield;
        self.walkers.retain(|w| w.walls == 0);
        self.defense.started = true;
        for w in &self.walkers {
            self.defense.health.insert(w.id, 100);
        }
    }

    pub fn exposed(&self, w: &Walker) -> bool {
        !self.smoke && w.walls == 0 && (!self.door_closed || w.position[0] < 6.)
    }

    pub fn aim_at(&mut self, point: [f32; 2]) {
        if point[0].hypot(point[1]).is_normal() {
            self.aim = point;
        }
    }

    pub fn sight(&self, t: Tick, folded: bool) -> [f32; 2] {
        let [u, v] = self.aim;
        let rise = self.defense.aim_ready.saturating_sub(t).min(15) as f32 * 0.008;
        let walk = if self.defense.walking_until > t {
            ((t % 30) as f32 * std::f32::consts::TAU / 30.).sin()
                * if folded { 0.025 } else { 0.05 }
        } else {
            0.
        };
        [u - v * (rise + walk), v + u * (rise + walk)]
    }

    pub(crate) fn hit(&mut self, shot: weapons::ShotOutcome, t: Tick, folded: bool) {
        if !self.defense.started {
            return;
        }
        let [u, v] = self.sight(t, folded);
        let len = u.hypot(v);
        let first = self
            .walkers
            .iter()
            .filter(|w| self.exposed(w))
            .filter_map(|w| {
                let [x, y] = w.position;
                let d = x.hypot(y);
                (d <= shot.effective_range_m
                    && x * u + y * v > 0.
                    && (x * v - y * u).abs() <= 0.55 * len)
                    .then_some((d, w.id))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, id)) = first
            && let Some(hp) = self.defense.health.get_mut(&id)
        {
            let damage = shot
                .damage
                .saturating_mul(shot.pellets.into())
                .saturating_mul(shot.rounds_fired.into());
            *hp = hp.saturating_sub(damage);
            if *hp == 0 {
                self.defense.health.remove(&id);
                self.walkers.retain(|w| w.id != id);
            }
        }
    }

    pub(crate) fn advance_defense(&mut self, t: Tick) -> u8 {
        if !self.defense.started || self.hp == 0 {
            return 0;
        }
        let mut injury = 0;
        for w in &mut self.walkers {
            if w.stagger > t || w.walls > 0 || (self.door_closed && w.position[0] >= 6.) {
                continue;
            }
            let [x, y] = w.position;
            let distance = x.hypot(y);
            if distance < 5. && !self.smoke {
                w.sees = true;
            }
            let [tx, ty] = match w.goal(t) {
                Goal::Pursue => [0., 0.],
                Goal::Investigate(p) => p,
                Goal::Idle => continue,
            };
            if distance <= 0.85 {
                if t >= self.defense.next_bite {
                    injury = 20;
                    self.defense.next_bite = t.saturating_add(60);
                }
                continue;
            }
            let len = (tx - x).hypot(ty - y);
            if len > 0.03 {
                let step = 1.4 / 60. / len;
                w.position = [x + (tx - x) * step, y + (ty - y) * step];
            }
        }
        injury
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum Treatment {
    Medkit,
    Plate,
    Wrap,
}

impl Treatment {
    fn supply(self) -> (&'static str, Tick) {
        match self {
            Self::Medkit => ("IC02", 180),
            Self::Plate => ("IC03", 150),
            Self::Wrap => ("IC35", 120),
        }
    }
}

impl Room {
    pub fn treat(&mut self, item: Treatment) -> bool {
        let (id, duration) = item.supply();
        if self.world.hp == 0
            || self.actor.winding().is_some()
            || self.actor.recovery() > 0
            || self.world.defense.treatment.is_some()
            || self.loadout().count(id) == 0
            || match item {
                Treatment::Medkit => self.world.hp == 100,
                Treatment::Plate => self.world.defense.shield == 100,
                Treatment::Wrap => {
                    !self.world.defense.bleeding
                        || (self.actor.now() < self.world.defense.walking_until
                            && !self.walk_wrapping())
                }
            }
        {
            return false;
        }
        self.world.defense.treatment = Some((item, self.actor.now().saturating_add(duration)));
        true
    }

    pub(crate) fn resolve_treatment(&mut self, injury: u8) {
        let d = &mut self.world.defense;
        let absorbed = injury.min(d.shield);
        d.shield -= absorbed;
        self.world.hp = self.world.hp.saturating_sub(injury - absorbed);
        if injury > 0 {
            d.treatment = None;
            if d.started && injury > absorbed {
                d.bleeding = true;
            }
        }
        if let Some((item, due)) = d.treatment
            && self.actor.now() >= due
        {
            d.treatment = None;
            let (id, _) = item.supply();
            if self.loadout.inventory.use_consumable(id, false) == atlas::UseOutcome::Consumed {
                match item {
                    Treatment::Medkit => {
                        self.world.hp = self.world.hp.saturating_add(60).min(100);
                        self.progress.kits = self.progress.kits.saturating_sub(1);
                    }
                    Treatment::Plate => d.shield = d.shield.saturating_add(50).min(100),
                    Treatment::Wrap => d.bleeding = false,
                }
            }
        }
    }
}

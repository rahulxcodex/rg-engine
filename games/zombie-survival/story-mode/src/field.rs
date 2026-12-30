//! Feed actual valley observations into the campaign's ability and equipment owners.
use super::*;
use rg_core::EntityId;
use rg_equipment::attack::sample_pellet_direction;

#[derive(Default, Deserialize)]
#[serde(default)]
pub(crate) struct Observation {
    pub command: u32,
    pub aimed: bool,
    pub moving: bool,
    pub sprint: bool,
    pub hurt: bool,
    pub disabled: bool,
    // A stable entity ID, range and view dot product per unobstructed target.
    pub car: Option<(u32, f32, f32)>,
    pub walkers: Vec<(u32, f32, f32)>,
}

struct FieldView<'a>(&'a Observation);
impl Scene for FieldView<'_> {
    fn query(&self, shape: Shape, _: Option<Contact>) -> Vec<Hit> {
        let hits = match shape {
            Shape::Surface { .. } => self.0.car.as_slice(),
            Shape::Cone { .. } => self.0.walkers.as_slice(),
            Shape::Owner => &[],
        };
        hits.iter()
            .map(|&(id, meters, cosine)| Hit {
                contact: Contact {
                    entity: id.into(),
                    local_mm: [0; 3],
                },
                meters,
                cosine,
            })
            .collect()
    }
}

impl Room {
    pub(crate) fn field_step(&mut self, obs: Observation) -> String {
        let now = self.actor.now();
        let mut input = Input {
            seq: now,
            cast: (1..=3).contains(&obs.command).then_some(obs.command),
            fire: (obs.command == 4).then_some(1),
            reload: (obs.command == 5).then_some(1),
            disabled: obs.disabled,
            ..Input::default()
        };
        self.loadout.prepare(now, &mut input);
        self.valley.secrets.cool_all_pa(1);
        if obs.sprint || obs.hurt {
            self.actor.end(HUSH);
        }
        let mut fired = false;
        let mut power = 0_i32;
        let mut sound = 0.;
        let mut stun = 0;
        let mut resistance = 0;
        let mut ids = Vec::new();
        for event in self.actor.step(&self.catalog, input, &FieldView(&obs)) {
            match event {
                Event::Gear(Gear::Reload) => self.loadout.reload(now),
                Event::Gear(Gear::Fire) => {
                    if let Some(shot) = self.loadout.fire(now) {
                        fired = true;
                        sound = shot.noise_m;
                        self.actor.end(HUSH);
                    }
                }
                Event::Commit {
                    id,
                    targets,
                    effects,
                    ..
                } => {
                    power = id as i32;
                    if id != HUSH {
                        self.actor.end(HUSH);
                    }
                    ids = targets.iter().map(|t| t.entity).collect();
                    for e in effects {
                        match e {
                            Effect::Sound(r) => sound = r,
                            Effect::Interrupt {
                                duration,
                                resistance: r,
                            } => {
                                stun = duration;
                                resistance = r;
                            }
                            _ => {}
                        }
                    }
                }
                Event::Reject(_) | Event::Cancel(_) => power = -1,
                _ => {}
            }
        }
        let weapon = self.equipped();
        let def = weapon.def();
        let reload = match weapon.reload {
            weapons::ReloadState::Idle => 0,
            weapons::ReloadState::InProgress { end_tick, .. } => end_tick.saturating_sub(now),
        };
        let spread = if fired {
            let cone = match (obs.aimed, obs.moving) {
                (true, false) => 0.001,
                (true, true) => 0.007,
                (false, false) => 0.005,
                (false, true) => 0.02,
            };
            sample_pellet_direction(glam::Vec3::NEG_Z, cone, 71, EntityId::new(1, 1), now, 0)
        } else {
            glam::Vec3::NEG_Z
        };
        let (charge, held, _) = self.actor.pool(CHARGE).unwrap();
        let wait = [KNOCK, HUSH, RECOIL].map(|id| {
            let (a, b) = self.actor.cooldown(&self.catalog, id).unwrap();
            a.max(b)
        });
        serde_json::json!({
            "fired":fired,"spread":[spread.x,spread.y],"damage":def.damage,"noise":sound,
            "rounds":weapon.mag,"reserve":self.loadout.reserve().1,"reload":reload,
            "power":power,"targets":ids,"stun":stun,"resistance":resistance,
            "charge":charge-held,"hush":self.actor.active(HUSH),"wait":wait,
            "winding":self.actor.winding().map_or(0,|v|v.0),
        })
        .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn step(room: &mut Room, obs: Observation) -> serde_json::Value {
        serde_json::from_str(&room.field_step(obs)).unwrap()
    }
    #[test]
    fn field_firing_and_reload_use_campaign_inventory() {
        let mut r = Room::new(1);
        let fire = || Observation {
            command: 4,
            ..Default::default()
        };
        assert_eq!(step(&mut r, fire())["rounds"], 29);
        assert_eq!(step(&mut r, fire())["fired"], false);
        for _ in 0..6 {
            r.field_step(Observation::default());
        }
        r.field_step(Observation {
            command: 5,
            ..Default::default()
        });
        for _ in 0..90 {
            r.field_step(Observation::default());
        }
        assert_eq!(r.equipped().mag, 30);
        assert_eq!(r.loadout.reserve().1, 89);
    }
    #[test]
    fn field_casts_require_unlocks_and_revalidate_real_targets() {
        let mut r = Room::new(1);
        let cast = |command| Observation {
            command,
            car: Some((20, 4., 1.)),
            walkers: vec![(7, 2., 1.), (8, 2., -1.)],
            ..Default::default()
        };
        assert_eq!(step(&mut r, cast(HUSH))["power"], -1);
        for site in 1..=4 {
            assert!(r.discover(site));
        }
        r.field_step(cast(KNOCK));
        for _ in 0..5 {
            r.field_step(cast(0));
        }
        assert_eq!(step(&mut r, Observation::default())["power"], -1);
        r.field_step(cast(RECOIL));
        for _ in 0..17 {
            r.field_step(cast(0));
        }
        let result = step(&mut r, cast(0));
        assert_eq!(result["targets"], serde_json::json!([7]));
        assert_eq!(result["charge"], 40);
        assert_eq!(result["stun"], 60);
    }
}

//! Browser adapter. Only public observations cross this boundary.
use super::*;
use wasm_bindgen::prelude::*;
#[wasm_bindgen]
pub struct Clinic(Room);
#[wasm_bindgen]
impl Clinic {
    pub fn start() -> Self {
        let mut r = Room::new(1);
        r.complete(1);
        r.complete(2);
        Self(r)
    }
    pub fn load(bytes: &[u8]) -> Result<Clinic, JsValue> {
        Room::restore(1, bytes)
            .map(Self)
            .map_err(|_| JsValue::from_str("Incompatible checkpoint"))
    }
    pub fn save(&mut self) -> Result<Vec<u8>, JsValue> {
        self.0
            .checkpoint(false)
            .map_err(|_| JsValue::from_str("Wait for the cast or cancel it"))
    }
    pub fn bench(&mut self, levels: &[u8], confirm: bool) -> Result<String, JsValue> {
        let next = ranks(
            levels
                .try_into()
                .map_err(|_| JsValue::from_str("Expected seven ranks"))?,
        );
        let p = self
            .0
            .preview(next.clone(), true)
            .map_err(|e| JsValue::from_str(&format!("{e:?}")))?;
        let left = p.balances().unwrap();
        if confirm {
            self.0.refit(next, true).unwrap()
        }
        Ok(format!(
            "{} marks and {} facets left",
            left.get(&MARK).unwrap_or(&0),
            left.get(&FACET).unwrap_or(&0)
        ))
    }
    pub fn step(&mut self, command: &str) -> String {
        let r = &mut self.0;
        let mut f = Frame::default();
        f.input.seq = r.actor.now();
        let mut cue = "";
        match command {
            "activate" => f.input.cast = r.progress.selected(),
            "cancel" => f.input.cancel = true,
            "knock" => {
                r.select(KNOCK);
            }
            "hush" => {
                if !r.select(HUSH) {
                    cue = "Discover a second fragment first"
                }
            }
            "next" => {
                let next = r.progress.selected().unwrap_or_default() + 1;
                if !r.select(next) {
                    r.select(KNOCK);
                }
            }
            "fire" => {
                f.input.fire = Some(1);
                cue = "Weapon not ready";
            }
            "reload" => {
                f.input.reload = Some(1);
                cue = "Cannot reload";
            }
            "swap" => f.input.swap = Some(12),
            "horn" => {
                f.horn = true;
                cue = match r.valley.west_road_car.press_horn() {
                    systems::fleet::HornOutcome::FlatClick => "Battery disconnected",
                    _ => "Car horn",
                }
            }
            "door" => r.world.door_closed = !r.world.door_closed,
            "gutter" => {
                cue = if r.discover(2) {
                    "Gutter fragment · Hush learned"
                } else {
                    "Already collected"
                }
            }
            "sprint" => f.sprint = true,
            _ => {}
        }
        for e in r.tick(f) {
            cue = match e {
                Event::Commit { id: KNOCK, .. } => "~ Metal struck",
                Event::Commit { id: HUSH, .. } => "Quiet steps",
                Event::Commit { .. } => "Recoil",
                Event::Gear(Gear::Fire) => "Shot fired",
                Event::Gear(Gear::Reload) => "Reload started",
                Event::Gear(Gear::Swap) => "Weapon changed",
                Event::Cancel(_) => "Cast cancelled",
                Event::Reject(_) => "Unavailable",
                _ => cue,
            }
        }
        cue.to_owned()
    }
    pub fn view(&self) -> String {
        let r = &self.0;
        let id = r.progress.selected().unwrap_or(KNOCK);
        let a = r.catalog.action(id).unwrap();
        let (current, held, _) = r.actor.pool(CHARGE).unwrap();
        let (personal, group) = r.actor.cooldown(&r.catalog, id).unwrap();
        let now = r.actor.now();
        let visible: Vec<_> = r
            .world
            .walkers
            .iter()
            .filter(|w| w.walls == 0 && !r.world.smoke && !r.world.door_closed)
            .map(|w| {
                let label = if w.stagger > now {
                    "Staggered"
                } else {
                    match w.goal(now) {
                        Goal::Pursue => "Pursuing",
                        Goal::Investigate(_) => "Investigating",
                        Goal::Idle => "Idle",
                    }
                };
                (w.position, label)
            })
            .collect();
        let shape = match a.shape {
            Shape::Owner => "Self · 7 m steps become 2.8 m".to_owned(),
            Shape::Surface { meters } => {
                format!("Metal surface · {meters} m reach · 18 m hearing radius")
            }
            Shape::Cone {
                meters, degrees, ..
            } => format!("Cone · {meters} m reach · {} degrees", 2. * degrees),
        };
        let weapon = r.equipped();
        let (ammo, reserve) = r.loadout.reserve();
        serde_json::json!({
            "weapon":atlas::find_pickup(weapon.def().ic_id).map(|entry|entry.name),
            "magazine":weapon.mag,"reserve":ammo.map(|_|reserve),
            "reloading":weapon.reload != weapons::ReloadState::Idle,
            "name":(["Knock","Hush","Recoil"][id as usize-1]),"cost":a.costs[&CHARGE],"charge":current-held,
            "held":held,"cooldown":personal.max(group),"hush":r.actor.active(HUSH),
            "reason":r.actor.check(&r.catalog,id,&Input::default()).err().map(|e|format!("{e:?}")),
            "shape":shape,"walkers":visible,"car":r.world.point,"closed":r.world.door_closed,
            "levels":(1..=7).map(|track|r.progress.learned().iter().filter(|&&n|n/10==track).count()).collect::<Vec<_>>()
        }).to_string()
    }
}

/// Browser host adapter for loading and stepping any data-driven Second Bell mission.
#[wasm_bindgen]
pub struct MissionHost(crate::runner::MissionRunner);

#[wasm_bindgen]
impl MissionHost {
    /// Parses a validated [`MissionDef`] JSON payload and optional dialogue script JSON array.
    pub fn load(mission_json: &str, script_json: &str) -> Result<MissionHost, JsValue> {
        let def = crate::mission::MissionDef::from_json(mission_json)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        let script: Vec<crate::dialogue::DialogueLine> = if script_json.trim().is_empty() {
            Vec::new()
        } else {
            serde_json::from_str(script_json).map_err(|e| JsValue::from_str(&e.to_string()))?
        };
        Ok(Self(crate::runner::MissionRunner::new(
            def,
            script,
            crate::registry::CampaignFlags::default(),
        )))
    }

    /// Loads any mission already registered by `phase1`, `phase2`, or `phase3` by ID (e.g. `"M01"`).
    pub fn load_registered(code: &str) -> Result<MissionHost, JsValue> {
        let target = crate::registry::MissionId::parse(code)
            .ok_or_else(|| JsValue::from_str("Invalid mission ID"))?;
        let def = crate::phase1::missions()
            .into_iter()
            .chain(crate::phase2::missions())
            .chain(crate::phase3::missions())
            .find(|m| m.id == target)
            .ok_or_else(|| JsValue::from_str("Mission not yet registered by its phase module"))?;
        Ok(Self(crate::runner::MissionRunner::new(
            def,
            Vec::new(),
            crate::registry::CampaignFlags::default(),
        )))
    }

    /// Steps the loaded mission forward by one 60 Hz tick from a JSON [`RunnerInput`].
    pub fn step(&mut self, input_json: &str) -> Result<String, JsValue> {
        let input: crate::runner::RunnerInput = if input_json.trim().is_empty() {
            crate::runner::RunnerInput::default()
        } else {
            serde_json::from_str(input_json).map_err(|e| JsValue::from_str(&e.to_string()))?
        };
        let events = self.0.step(input);
        serde_json::to_string(&events).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    /// Returns a JSON snapshot of the loaded mission's current state and active subtitle cue.
    pub fn view(&self) -> String {
        serde_json::json!({
            "tick": self.0.tick,
            "mission": self.0.mission.id.code(),
            "title": self.0.mission.title,
            "beat_index": self.0.state.beat_index,
            "completed": self.0.completed,
            "last_checkpoint": self.0.state.last_checkpoint,
            "subtitle": self.0.dialogue.active.as_ref().map(crate::dialogue::DialogueLine::to_subtitle),
        })
        .to_string()
    }
}

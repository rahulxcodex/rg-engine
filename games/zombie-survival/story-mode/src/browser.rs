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
    /// Walkable gray-box Karst Valley sector view around `(east_km, north_km)`.
    pub fn valley_view(&self, east_km: f64, north_km: f64, vx: f64, vy: f64) -> String {
        let coord = valley::KmCoord {
            east: east_km.clamp(0.0, valley::VALLEY_WIDTH_KM),
            north: north_km.clamp(0.0, valley::VALLEY_HEIGHT_KM),
        };
        let district_id = coord.district().unwrap_or(valley::DistrictId::I);
        let d_spec = valley::atlas::district(district_id);
        let (live, preview) = valley::streaming::StreamingWindow::compute_window(coord, (vx, vy));
        let sector = valley::streaming::SectorCoord::from_km(coord);
        let landmarks: Vec<_> = valley::atlas::LANDMARKS
            .iter()
            .filter(|lm| lm.id.district == district_id)
            .map(|lm| {
                serde_json::json!({
                    "id": format!("{}{}", lm.id.district.code(), lm.id.number),
                    "source": lm.p7_source,
                    "east": lm.coord.east,
                    "north": lm.coord.north,
                    "distance_m": coord.distance_m(lm.coord).round(),
                    "refuge": lm.is_refuge,
                })
            })
            .collect();
        let homes: Vec<_> = valley::homes::homes_in_district(district_id)
            .map(|h| {
                serde_json::json!({
                    "id": h.id,
                    "household": h.household,
                    "condition": format!("{:?}", h.condition),
                    "distance_m": coord.distance_m(h.coord()).round(),
                })
            })
            .collect();
        serde_json::json!({
            "east_km": coord.east,
            "north_km": coord.north,
            "district": d_spec.id.code(),
            "district_name": d_spec.name,
            "sector": sector.map(|s| [s.col, s.row]),
            "live_sectors": live.iter().map(|s| [s.col, s.row]).collect::<Vec<_>>(),
            "preview_sectors": preview.iter().map(|s| [s.col, s.row]).collect::<Vec<_>>(),
            "landmarks": landmarks,
            "homes": homes,
            "cottage_rooms": valley::cottage::CottageRoom::ALL.len(),
            "live_area_km2": live.len() as f64 * 0.0625,
            "total_area_km2": valley::VALLEY_TOTAL_AREA_KM2,
        })
        .to_string()
    }
}

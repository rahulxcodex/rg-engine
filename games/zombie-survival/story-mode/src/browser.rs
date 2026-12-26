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
    /// Phase 1 inventory, crafting, trading, fitting, wearable, consumable, throwable, and tool actions.
    pub fn inv_action(&mut self, action: &str) -> String {
        let r = &mut self.0;
        let parts: Vec<&str> = action.split(':').collect();
        let res: Result<String, String> = match parts.as_slice() {
            ["pickup", id] => r
                .update_loadout(|inv, care| inv.pickup(id, 1, care))
                .map(|_| format!("Picked up {id}"))
                .map_err(|e| format!("{e:?}")),
            ["store", id] => r
                .update_loadout(|inv, _| inv.store_in_chest(id, 1))
                .map(|_| format!("Stored {id}"))
                .map_err(|e| format!("{e:?}")),
            ["withdraw", id] => r
                .update_loadout(|inv, care| inv.withdraw_from_chest(id, 1, care))
                .map(|_| format!("Withdrew {id}"))
                .map_err(|e| format!("{e:?}")),
            ["use", id] => r
                .update_loadout(|inv, _| Ok(inv.use_consumable(id, false)))
                .map(|out| format!("Use {id}: {out:?}"))
                .map_err(|e| format!("{e:?}")),
            ["use_interrupt", id] => r
                .update_loadout(|inv, _| Ok(inv.use_consumable(id, true)))
                .map(|out| format!("Interrupted {id}: {out:?}"))
                .map_err(|e| format!("{e:?}")),
            ["throw", id] => r
                .update_loadout(|inv, _| Ok(inv.throw_item(id, false, false)))
                .map(|out| format!("Throw {id}: {out:?}"))
                .map_err(|e| format!("{e:?}")),
            ["throw_cancel", id] => r
                .update_loadout(|inv, _| Ok(inv.throw_item(id, true, false)))
                .map(|out| format!("Canceled {id}: {out:?}"))
                .map_err(|e| format!("{e:?}")),
            ["throw_wall", id] => r
                .update_loadout(|inv, _| Ok(inv.throw_item(id, false, true)))
                .map(|out| format!("Wall blocked {id}: {out:?}"))
                .map_err(|e| format!("{e:?}")),
            ["craft", recipe] => {
                let id = match *recipe {
                    "wrap" => atlas::RecipeId::FieldWrap,
                    "decoy" => atlas::RecipeId::TinDecoy,
                    "coffee" => atlas::RecipeId::StoveCoffee,
                    "filter" => atlas::RecipeId::Filter,
                    "repair" => atlas::RecipeId::RepairTool,
                    "brace" => atlas::RecipeId::Brace,
                    "bolts" => atlas::RecipeId::Bolts,
                    "heat" => atlas::RecipeId::HeatingSachet,
                    _ => return "Unknown recipe".to_owned(),
                };
                r.update_loadout(|inv, care| inv.craft(id, care))
                    .map(|_| format!("Crafted {recipe}"))
                    .map_err(|e| format!("{e:?}"))
            }
            ["buy", item] => {
                let ti = match *item {
                    "ration" => atlas::TradeItem::Ration,
                    "wrap" => atlas::TradeItem::Wrap,
                    "ammo" => atlas::TradeItem::Ammo,
                    "fuel" => atlas::TradeItem::Fuel,
                    "plate" => atlas::TradeItem::Plate,
                    "kit" => atlas::TradeItem::Kit,
                    "optic" => atlas::TradeItem::Fitting(gear::FittingId::LowOptic),
                    _ => return "Unknown trade item".to_owned(),
                };
                r.update_loadout(|inv, care| inv.buy_from_depot(ti, care))
                    .map(|_| format!("Bought {item}"))
                    .map_err(|e| format!("{e:?}"))
            }
            ["sell", item] => {
                let ti = match *item {
                    "ration" => atlas::TradeItem::Ration,
                    "wrap" => atlas::TradeItem::Wrap,
                    "ammo" => atlas::TradeItem::Ammo,
                    "fuel" => atlas::TradeItem::Fuel,
                    "plate" => atlas::TradeItem::Plate,
                    "kit" => atlas::TradeItem::Kit,
                    _ => return "Unknown trade item".to_owned(),
                };
                r.update_loadout(|inv, _| inv.sell_to_depot(ti, false))
                    .map(|pay| format!("Sold {item} for {pay} tickets"))
                    .map_err(|e| format!("{e:?}"))
            }
            ["wear", ic] => {
                let w = match *ic {
                    "IC46" => gear::WearableId::RainShell,
                    "IC47" => gear::WearableId::QuiltedJacket,
                    "IC48" => gear::WearableId::QuietSoles,
                    "IC49" => gear::WearableId::WadingBoots,
                    "IC50" => gear::WearableId::MechanicGloves,
                    "IC51" => gear::WearableId::ClimberGloves,
                    _ => return "Unknown wearable".to_owned(),
                };
                r.update_loadout(|inv, _| {
                    inv.wearables.equip(w);
                    Ok(())
                })
                .map(|_| format!("Equipped {ic}"))
                .map_err(|e| format!("{e:?}"))
            }
            ["fit", ic] => {
                let Some(part) = gear::FittingId::from_ic_id(ic) else {
                    return "Unknown fitting".to_owned();
                };
                r.update_loadout(|inv, _| {
                    let target = inv.long_slots[0].as_mut().unwrap_or(&mut inv.p15);
                    if gear::fit_weapon_part(target, part) {
                        Ok(())
                    } else {
                        Err(atlas::InventoryError::LongSlotsFull)
                    }
                })
                .map(|_| format!("Fitted {ic}"))
                .map_err(|_| format!("Cannot fit {ic} on current slot 0"))
            }
            ["equip", weapon_id] => {
                let Some(inst) = weapons::WeaponInstance::loaded(weapon_id) else {
                    return "Unknown weapon".to_owned();
                };
                r.update_loadout(|inv, _| inv.equip_long_weapon(1, inst))
                    .map(|_| format!("Equipped {weapon_id} in long slot 2"))
                    .map_err(|e| format!("{e:?}"))
            }
            ["tickets", amt] => {
                let Ok(n) = amt.parse::<u32>() else {
                    return "Invalid tickets".to_owned();
                };
                r.update_loadout(|inv, _| {
                    inv.depot_tickets = inv.depot_tickets.saturating_add(n);
                    Ok(())
                })
                .map(|_| format!("Added {n} depot tickets"))
                .map_err(|e| format!("{e:?}"))
            }
            ["tool", mode] => r
                .update_loadout(|inv, _| {
                    let out = match *mode {
                        "swing" => inv.tool.swing_with_hit(0, false, true, 5),
                        "charge" => inv.tool.swing_with_hit(30, false, true, 8),
                        "miss" => inv.tool.swing_with_hit(0, false, false, 3),
                        "repair" => {
                            inv.tool.repair(40);
                            return Ok(format!("Tool repaired to {}", inv.tool.condition));
                        }
                        _ => return Ok("Unknown tool action".to_owned()),
                    };
                    Ok(format!(
                        "Tool {mode}: {} dmg, {} stam, {} tick recovery (cond {})",
                        out.damage, out.stamina_cost, out.recovery_ticks, inv.tool.condition
                    ))
                })
                .map_err(|e| format!("{e:?}")),
            _ => Err(format!("Unknown inventory action: {action}")),
        };
        match res {
            Ok(msg) | Err(msg) => msg,
        }
    }
    /// Full Phase 1 inventory JSON including all 65 subjects, mass, tickets, tool, and wearables.
    pub fn inv_view(&self) -> String {
        let r = &self.0;
        let care = r.progress.learned().contains(&53);
        let inv = r.loadout();
        let register = inv.register_snapshot(care);
        serde_json::json!({
            "subject_count": register.len(),
            "total_mass_kg": inv.total_mass_kg(),
            "depot_tickets": inv.depot_tickets,
            "olive_pack": inv.olive_pack,
            "tool": format!("{:?}", inv.tool.id),
            "tool_condition": inv.tool.condition,
            "wearables": {
                "coat": inv.wearables.coat.map(gear::WearableId::ic_id),
                "boots": inv.wearables.boots.map(gear::WearableId::ic_id),
                "hands": inv.wearables.hands.map(gear::WearableId::ic_id),
            },
            "long_slots": inv.long_slots.iter().map(|s| s.as_ref().map(|w| serde_json::json!({
                "id": w.def_id,
                "mag": w.mag,
                "sight": w.sight_fitting,
                "handling": w.handling_fitting,
                "reader": w.resonance_reader_fitted,
                "ads_raise_ticks": gear::ads_raise_ticks_for(w, 12),
                "zoom": gear::ads_zoom_for(w),
                "swap_ticks": gear::swap_ticks_for(w, 18),
            }))).collect::<Vec<_>>(),
            "register": register,
        })
        .to_string()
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

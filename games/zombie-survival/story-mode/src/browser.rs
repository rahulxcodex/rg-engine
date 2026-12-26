//! Browser adapter. Only public observations cross this boundary.
use super::*;
use crate::valley::{AnchorId, DistrictId};
use wasm_bindgen::prelude::*;

fn parse_district(code: &str) -> Option<DistrictId> {
    DistrictId::ALL
        .iter()
        .copied()
        .find(|d| d.code().eq_ignore_ascii_case(code.trim()))
}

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
        let left = p
            .balances()
            .map_err(|e| JsValue::from_str(&format!("{e:?}")))?;
        if confirm {
            self.0
                .refit(next, true)
                .map_err(|e| JsValue::from_str(&format!("{e:?}")))?
        }
        Ok(format!(
            "{} marks and {} facets left",
            left.get(&MARK).unwrap_or(&0),
            left.get(&FACET).unwrap_or(&0)
        ))
    }
    pub fn aim(&mut self, x: f32, y: f32) {
        self.0.world.aim_at([x, y]);
    }

    pub fn step(&mut self, command: &str) -> String {
        let r = &mut self.0;
        let mut f = Frame::default();
        f.input.seq = r.actor.now();
        let mut cue = "";
        match command {
            "defend" => {
                if !r.world.defense.started || r.world.hp == 0 || r.world.walkers.is_empty() {
                    r.world.start_defense();
                    cue = "Clear the three walkers";
                }
            }
            "medkit" | "plate" | "wrap" => {
                use defense::Treatment::*;
                let item = match command {
                    "medkit" => Medkit,
                    "plate" => Plate,
                    _ => Wrap,
                };
                cue = if r.treat(item) {
                    "Applying · stay safe"
                } else {
                    "Treatment unavailable"
                };
            }
            "walk" => f.step_m = Some(7.),
            "inspect" => {
                cue = if r.inspect_metal() {
                    "Metal marked for 3 seconds"
                } else {
                    "Aim Rainline with a reader at visible metal"
                };
            }
            "recoil" => {
                if !r.select(RECOIL) {
                    cue = "Discover four fragments first";
                }
            }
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
                cue = match r.valley.west_road_car.press_horn() {
                    systems::fleet::HornOutcome::FlatClick => "Battery disconnected",
                    _ => {
                        f.horn = true;
                        r.valley.wildlife.react_to_horn();
                        "Car horn"
                    }
                }
            }
            "door" => r.world.door_closed = !r.world.door_closed,
            "gutter" => {
                cue = if r.discover(2) {
                    if r.valley.fragments.collected.len() == 2 {
                        "Gutter fragment · Hush learned"
                    } else {
                        "Gutter fragment collected"
                    }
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
            .filter(|w| r.world.exposed(w))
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
            "aim":r.world.sight(now,r.reader_state().snowglass_leaf_folded),"hp":r.world.hp,"defense":r.world.defense.started,
            "shield":r.world.defense.shield, "bleeding":r.world.defense.bleeding,
            "treat":r.world.defense.treatment.map(|(item,due)|format!("{item:?} · {} ticks",due.saturating_sub(now))),
            "remaining":r.world.walkers.len(),"rain":r.world.rain,
            "recovering":now < r.world.defense.aim_ready,
            "bob":if now >= r.world.defense.walking_until {0.} else if r.reader_state().snowglass_leaf_folded {0.5} else {1.},
            "reader":r.loadout.reader_kind().map(|k|format!("{k:?}")),
            "marked":r.reader_state().knock_mark.is_some_and(|(_,until)|now<until),
            "notch":now<r.reader_state().kiln_bell_window_until,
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

    /// Dispatches interactive Phase 3 system actions so every atlas group is reachable in browser.
    pub fn systems_action(&mut self, action: &str, arg: &str) -> String {
        if action == "training" {
            for mission in 1..=37 {
                self.0.complete(mission);
            }
            let _ = self
                .0
                .update_loadout(|inv, care| inv.pickup("IC24", 12, care));
            return "Practice progression through M37 · 12 total marks".into();
        }
        let next_rain = !self.0.valley.water_weather.cosmetic_rain;
        if action == "weather_rain" {
            self.0.world.rain = next_rain;
            self.0
                .valley
                .water_weather
                .set_cosmetic_weather(self.0.valley.water_weather.look, next_rain);
            return if next_rain {
                "Cosmetic rain ON"
            } else {
                "Cosmetic rain OFF"
            }
            .into();
        }
        let v = &mut self.0.valley;
        match action {
            // Water & weather
            "weather_look" => {
                let look = match arg {
                    "dusk" => systems::water_weather::WeatherLook::Dusk,
                    "blackout" => systems::water_weather::WeatherLook::Blackout,
                    "cold" => systems::water_weather::WeatherLook::ColdMorning,
                    _ => systems::water_weather::WeatherLook::Overcast,
                };
                v.water_weather
                    .set_cosmetic_weather(look, v.water_weather.cosmetic_rain);
                format!("Look set to {look:?} (spill stage unchanged)")
            }
            "weather_rain" => unreachable!(),
            "water_vent_f3" => {
                v.water_weather.vent_f3_steam();
                "F3 steam vented".into()
            }
            "water_m11" => {
                v.water_weather.complete_m11_lock();
                v.wildlife.sync_water(&v.water_weather);
                "M11 lock lowered · L4 eel hides in deep pool".into()
            }
            "water_e4_step" => {
                let s = v.water_weather.step_e4_pump();
                format!("E4 pump stage {s}/3 · {s} stain bands visible")
            }
            "water_c3_drain" => {
                v.water_weather.drain_c3_hotel_pool();
                v.wildlife.sync_water(&v.water_weather);
                "C3 hotel pool drained · Lake Vela stays filled · 0 trout in pool".into()
            }
            "water_m24" => {
                v.water_weather.trigger_m24_spill_warning();
                "M24 Lake Vela spill warning active".into()
            }
            "water_m39" => {
                v.water_weather.complete_m39_still_lamps();
                "M39 spillway warning lamps OFF · spill stilled".into()
            }
            // Wildlife
            "wild_horn" => {
                v.wildlife.react_to_horn();
                "Horn sounded · B4 deer pair breaks uphill".into()
            }
            "wild_noise" => {
                let n = v.wildlife.react_to_noise(false);
                format!("Noise startled crows · {n}/3 airborne")
            }
            "wild_cup_rhythm" => {
                let n = v.wildlife.react_to_noise(true);
                format!("Cup rhythm ignored by crows · {n}/3 airborne")
            }
            "wild_s15" => {
                v.wildlife.s15_completed = true;
                "S15 done · RescueDog_E1 sits beside Kim".into()
            }
            "wild_skiff" => {
                v.wildlife.react_to_skiff(!v.wildlife.trout_darting);
                if v.wildlife.trout_darting {
                    "Trout dart away from skiff at C1"
                } else {
                    "Trout settle into 3 loops at C1"
                }
                .into()
            }
            // Fleet
            "car_key" => {
                v.west_road_car.has_key = true;
                "Duty key taken from coat".into()
            }
            "car_battery" => if v.west_road_car.battery == systems::fleet::BatteryLocation::InCar {
                v.west_road_car.move_battery_to_pa();
                "Battery moved to PA/shutters · horn now clicks"
            } else {
                v.west_road_car.install_battery_in_car();
                "Battery fitted back in hatchback"
            }
            .into(),
            "car_start" => match v.west_road_car.try_start() {
                Ok(()) => "Hatchback started".into(),
                Err(e) => format!("Start failed: {e:?}"),
            },
            "car_pry" => {
                let noise = v.west_road_car.pry_rear_hatch();
                format!("Rear hatch pried ({noise} m noise · lock broken)")
            }
            "car_glass" => if v.west_road_car.break_side_glass("driver_side") {
                "Driver side glass broken (once)"
            } else {
                "Glass already broken (no repeated reward)"
            }
            .into(),
            "car_drive" => {
                match v
                    .west_road_car
                    .drive_km(1.0, systems::fleet::RoadSurface::Mud)
                {
                    Ok(factor) => format!(
                        "Drove 1 km on mud (stop x{factor:.1}, fuel {:.1})",
                        v.west_road_car.fuel_units
                    ),
                    Err(e) => format!("Cannot drive: {e:?}"),
                }
            }
            "car_collision" => {
                v.west_road_car.apply_collision(40.0);
                format!(
                    "Collision absorbed · damage {:.0}%, heat {:.0}% (no explosion)",
                    v.west_road_car.chassis_damage, v.west_road_car.engine_heat
                )
            }
            "car_roll" => {
                v.west_road_car.roll_downhill();
                "Stalled car rolled downhill to marked stop".into()
            }
            "car_recover" => {
                let t = v.west_road_car.recover_to_turnout().to_string();
                format!("Recovered to turnout {t}")
            }
            "car_visor" => if v.west_road_car.take_visor_photo() {
                "Visor flipped · photograph taken"
            } else {
                "Visor photo already taken"
            }
            .into(),
            "car_glovebox" => {
                v.west_road_car.open_glovebox();
                "Glovebox opened · duty card read (address in I3)".into()
            }
            "car_headlights" => {
                if v.west_road_car.toggle_headlights() {
                    format!("Headlights ON (charge {:.0}%)", v.west_road_car.charge_pct)
                } else if v.west_road_car.battery == systems::fleet::BatteryLocation::InCar {
                    "Headlights OFF".into()
                } else {
                    "Headlights unavailable · battery disconnected".into()
                }
            }
            // Fragments R01-R09: route atomically through Room::discover so valley.fragments,
            // progress.sites, and progress.ledger can never desync.
            "frag_collect" => {
                let Ok(idx) = arg.parse::<u8>() else {
                    return "Invalid fragment id".into();
                };
                if !(1..=9).contains(&idx) {
                    return "Invalid fragment id".into();
                }
                if self.0.valley.fragments.is_empty_recess(idx) {
                    return format!("R{idx:02} empty recess (already collected)");
                }
                if self.0.discover(u32::from(idx)) {
                    format!(
                        "R{idx:02} collected · {}/{} facets total",
                        self.0.valley.fragments.facets_earned,
                        systems::fragments::MAX_FACETS
                    )
                } else {
                    format!("R{idx:02} unavailable (discover R01 first or frozen)")
                }
            }
            // PA speakers, secrets, easter eggs
            "pa_trigger" => {
                let Some(d) = parse_district(arg) else {
                    return "Unknown district".into();
                };
                let src = AnchorId::new(d, 1);
                let dst = AnchorId::new(d, 2);
                if v.secrets.trigger_pa(src, dst, 60) {
                    format!("PA {src:?} fired toward {dst:?} · needle warm")
                } else {
                    format!("PA {src:?} unavailable · needle still cooling")
                }
            }
            "pa_bell_reject" => {
                let allowed = systems::secrets::SecretsState::route_power_to_story_bell(
                    1,
                    AnchorId::new(DistrictId::D, 1),
                );
                format!("Route player power to story bell allowed: {allowed}")
            }
            "secret_solve" => {
                let Some(d) = parse_district(arg) else {
                    return "Unknown district".into();
                };
                if v.secrets.solve_secret(d) {
                    format!("Secret {} solved", d.code())
                } else if v.secrets.collect_secret(d) {
                    format!("Secret {} collected", d.code())
                } else {
                    format!("Secret {} already collected", d.code())
                }
            }
            "egg_step" => {
                let Some(d) = parse_district(arg) else {
                    return "Unknown district".into();
                };
                let st = v.secrets.advance_egg_step(d);
                let prog = v.secrets.egg_progress.get(&d).copied().unwrap_or(0);
                let need = systems::secrets::egg_required_steps(d);
                format!("Egg {} step {prog}/{need} · {st:?}", d.code())
            }
            "reward_card" => {
                let Some(d) = parse_district(arg) else {
                    return "Unknown district".into();
                };
                match systems::secrets::reward_card_for(d) {
                    Some(c) => format!(
                        "{} ({}x{} cm) · {}",
                        c.front_title, c.width_cm, c.height_cm, c.inspect_back_note
                    ),
                    None => "No reward card".into(),
                }
            }
            "next_visit" => {
                v.secrets.on_next_visit();
                if v.secrets.tavi_turned_boot_backward {
                    "Next visit · Tavi quietly turned one pair of boots backward".into()
                } else {
                    "Next visit applied".into()
                }
            }
            // Minigame 1: Two taps (I1)
            "tt_submit" => {
                use systems::minigames::TapSymbol::*;
                if v.two_taps.outcome().is_some() {
                    return "Replay to start again".into();
                }
                if !(2..=5).contains(&arg.len()) || !arg.bytes().all(|b| matches!(b, b'.' | b'-')) {
                    return "Enter two to five taps".into();
                }
                let input: Vec<_> = arg
                    .bytes()
                    .map(|b| if b == b'.' { Short } else { Long })
                    .collect();
                if v.two_taps.submit_round(v.two_taps.current_target(), &input) {
                    v.two_taps.onlooker_reaction().into()
                } else {
                    format!("Missed · {}/2 misses", v.two_taps.misses)
                }
            }
            "ft_step" => {
                let game = &mut v.float_test;
                if game.step >= 3 {
                    return "Replay to start again".into();
                }
                let i = usize::from(game.step);
                let label = game.float_slip_label(i).unwrap_or_default();
                let target = systems::minigames::FloatTestGame::TARGET_SLIPS[i];
                game.matched_floats +=
                    u8::from(label == systems::minigames::FLOAT_SLIP_LABELS[usize::from(target)]);
                game.step += 1;
                game.skiff_named |= game.step == 3 && game.matched_floats >= 2;
                format!("Float {} · {label}", game.step)
            }
            "tt_replay" => {
                v.two_taps.replay();
                "Two taps replayed · cup decoration kept".into()
            }
            // Minigame 2: Short line (K4)
            "sl_turn" => {
                let parts: Vec<usize> = arg.split(',').filter_map(|s| s.parse().ok()).collect();
                if parts.len() == 2 && v.short_line.play_turn(parts[0], parts[1]) {
                    format!(
                        "Turn played · moves {} · outcome {:?}",
                        v.short_line.moves,
                        v.short_line.outcome()
                    )
                } else {
                    "Tile unavailable or game over".into()
                }
            }
            "sl_replay" => {
                v.short_line.replay();
                "Short line reset".into()
            }
            // Minigame 3: Float test (L2)
            "ft_gate" => {
                if let Ok(g) = arg.parse::<usize>() {
                    v.float_test.toggle_gate(g);
                    format!("Gate {g} toggled · {:?}", v.float_test.gates)
                } else {
                    "Invalid gate".into()
                }
            }
            "ft_run" => {
                v.float_test.untimed_mode = true;
                let won = v.float_test.run_cycle();
                if won {
                    format!(
                        "Float test WON ({}/3) · skiff named {:?}",
                        v.float_test.matched_floats,
                        v.float_test.skiff_name()
                    )
                } else {
                    format!(
                        "Float test {}/3 matched (need 2)",
                        v.float_test.matched_floats
                    )
                }
            }
            "ft_replay" => {
                v.float_test.replay();
                "Float test reset · skiff name kept".into()
            }
            _ => "Unknown systems action".into(),
        }
    }

    /// Returns a JSON snapshot covering all Phase 3 systems for the browser panels.
    pub fn systems_view(&self) -> String {
        let v = &self.0.valley;
        let terrain: Vec<_> = DistrictId::ALL
            .iter()
            .map(|&d| {
                let e = systems::terrain::district_elevation(d);
                serde_json::json!({
                    "district": d.code(),
                    "low_m": e.low_m,
                    "high_m": e.high_m,
                    "notes": e.notes,
                })
            })
            .collect();
        let steep_links = systems::terrain::cross_district_grade_reports()
            .into_iter()
            .filter(|r| r.needs_viaduct_or_switchback)
            .count();
        let fragments: Vec<_> = systems::fragments::FRAGMENT_SITES
            .iter()
            .map(|s| {
                serde_json::json!({
                    "id": s.id,
                    "index": s.index,
                    "site": s.site,
                    "collected": v.fragments.is_empty_recess(s.index),
                    "facets": s.grants_facets,
                })
            })
            .collect();
        serde_json::json!({
            "terrain": {
                "datum_m": systems::terrain::DATUM_L2_TIDE_M,
                "rail_gauge_m": systems::terrain::RAIL_GAUGE_M,
                "steep_links_needing_viaduct": steep_links,
                "districts": terrain,
            },
            "water": {
                "look": format!("{:?}", v.water_weather.look),
                "rain": v.water_weather.cosmetic_rain,
                "spill_stage": format!("{:?}", v.water_weather.spill_stage),
                "f3_vented": v.water_weather.f3_steam_vented,
                "l_tide_low": v.water_weather.l_tide_low_m11,
                "e4_stage": v.water_weather.e4_pump_stage,
                "c3_pool_drained": v.water_weather.c3_pool_drained,
                "lake_vela_filled": v.water_weather.lake_vela_filled(),
                "d_lamps_on": v.water_weather.d_warning_lamps_on,
            },
            "wildlife": {
                "dog_stage": format!("{:?}", v.wildlife.rescue_dog_stage()),
                "deer_cleared": v.wildlife.deer_cleared_route(),
                "crows_airborne": v.wildlife.crows_airborne,
                "eel_stage": format!("{:?}", v.wildlife.eel_stage()),
                "trout_loops": v.wildlife.trout_active_loops(),
                "trout_darting": v.wildlife.trout_darting,
            },
            "fleet": {
                "count": systems::fleet::FLEET_ASSIGNMENTS.len(),
                "has_key": v.west_road_car.has_key,
                "battery": format!("{:?}", v.west_road_car.battery),
                "fuel": v.west_road_car.fuel_units,
                "damage": v.west_road_car.chassis_damage,
                "heat": v.west_road_car.engine_heat,
                "hatch_broken": v.west_road_car.hatch_latch_broken,
                "rolled": v.west_road_car.rolled_downhill_to_stop,
                "explosion": v.west_road_car.destroyed_by_explosion,
                "drivables": v.fleet.vehicles.len(),
            },
            "fragments": {
                "facets": v.fragments.facets_earned,
                "max_facets": systems::fragments::MAX_FACETS,
                "knock": v.fragments.knock_unlocked,
                "sites": fragments,
            },
            "secrets": {
                "pa_nodes": v.secrets.pa_nodes.len(),
                "i1_warm": v.secrets.pa_nodes.get("I1").is_some_and(|n| n.needle_warm),
                "i1_cooling_ticks": v.secrets.pa_nodes.get("I1").map_or(0, |n| n.cooling_ticks),
                "i1_last_crowd_dest": v.secrets.pa_nodes.get("I1").and_then(|n| n.last_crowd_destination).map(|a| format!("{}{}", a.district.code(), a.number)),
                "secrets_solved": v.secrets.secret_states.values().filter(|&&s| s == systems::secrets::ClueState::Solved).count(),
                "secrets_collected": v.secrets.secret_states.values().filter(|&&s| s == systems::secrets::ClueState::Collected).count(),
                "eggs_solved": v.secrets.egg_states.len(),
                "tavi_turned_boot_backward": v.secrets.tavi_turned_boot_backward,
            },
            "minigames": {
                "two_taps": {
                    "target":v.two_taps.current_target().iter().map(|t| if *t==systems::minigames::TapSymbol::Short {'.'} else {'-'}).collect::<String>(),
                    "outcome":v.two_taps.outcome(),
                    "wins": v.two_taps.wins,
                    "misses": v.two_taps.misses,
                    "cup_decorated": v.two_taps.cup_decorated,
                    "reaction": v.two_taps.onlooker_reaction(),
                },
                "short_line": {
                    "moves": v.short_line.moves,
                    "outcome": v.short_line.outcome().map(|o| format!("{o:?}")),
                    "stamped": v.short_line.practice_card_stamped,
                    "player_goes_first": v.short_line.player_goes_first,
                    "board": v.short_line.board.map(|row| row.map(|t| format!("{t:?}"))),
                },
                "float_test": {
                    "gates": v.float_test.gates,
                    "step": v.float_test.step,
                    "slip_labels": systems::minigames::FLOAT_SLIP_LABELS,
                    "matched": v.float_test.matched_floats,
                    "skiff_name": v.float_test.skiff_name(),
                },
            },
        })
        .to_string()
    }

    /// Walkable gray-box Karst Valley sector view around `(east_km, north_km)`.
    pub fn training_drill(&mut self, drill: &str) -> String {
        let r = &mut self.0;
        match drill {
            "dispatch" => {
                r.speaker(1, [12., 0.], 18., true);
                r.speaker(2, [8., 3.], 18., true);
                let points: Vec<_> = r
                    .world
                    .walkers
                    .iter()
                    .filter(|w| r.world.exposed(w) && !w.sees)
                    .map(|w| w.position)
                    .collect();
                let Some(radius) = r.radius(1) else {
                    return "Dispatch 1 required".into();
                };
                let route = r
                    .route(1, &points)
                    .map_or("Dispatch 2 to preview".to_owned(), |p| {
                        format!("{} listeners in range", p.len())
                    });
                format!("{radius} m · {route}")
            }
            "pair" | "delay" => {
                let mut cells = r.loadout().count("IC24").min(255) as u8;
                let ids: &[Id] = if drill == "pair" { &[1, 2] } else { &[1] };
                if r.diversion(ids, true, &mut cells) {
                    r.loadout
                        .inventory
                        .items
                        .insert("IC24".into(), cells.into());
                    "Diversion scheduled in five seconds".into()
                } else {
                    "Inspect horns, check Dispatch rank, cells and cooldown".into()
                }
            }
            "field" => format!(
                "Walking wrap {} · injured ally {:?} · kit limit {} · rescue heal queued {}",
                r.walk_wrapping(),
                r.ally_call(Some([4., 1.])),
                r.progress.capacity(),
                r.rescue()
            ),
            "workshop" => format!(
                "5 m inspection {} · extra scrap {} · camp fitting {} · field repair {}",
                r.inspect_vehicle(5.),
                r.dismantle_bonus(100),
                r.can_fit(true, true),
                r.can_repair(true, true)
            ),
            "footwork" => format!(
                "Climb {:.1}/100 · dry landing {:.1} m · shallow carry {} · brace and shove {}",
                r.climb(100.),
                r.landing(8., true),
                r.retain_cargo(true),
                r.brace() && r.free_shove(true)
            ),
            _ => "Unknown drill".into(),
        }
    }
    pub fn address_view(&self) -> String {
        let r = &self.0;
        let walk = &r.valley.walk;
        let here = walk.at;
        let code = |id: AnchorId| format!("{}{}", id.district.code(), id.number);
        let Some(lm) = valley::atlas::landmark(here) else {
            return "{}".into();
        };
        let homes=valley::homes::HOMES.iter().filter(|h|h.near==here).map(|h|serde_json::json!({
            "id":h.id,"name":h.household,"evidence":h.evidence,"interaction":h.interaction,"empty":walk.searched.contains(h.id)
        })).collect::<Vec<_>>();
        let shard=systems::fragments::FRAGMENT_SITES.iter().find(|f|f.anchor==here).map(|f|serde_json::json!({
            "id":f.index,"clue":f.clue,"action":f.action,"empty":r.valley.fragments.is_empty_recess(f.index),
            "hint":(r.actor.now().saturating_sub(walk.arrived)>=1800).then_some(f.return_route)
        }));
        serde_json::json!({"id":code(here),"name":valley::atlas::district(here.district).name,
            "action":lm.action,"east":lm.coord.east,"north":lm.coord.north,"homes":homes,"shard":shard,
            "time":walk.daylight_seconds,"exits":r.routes().into_iter().map(code).collect::<Vec<_>>(),
            "cottage":r.valley.cottage_i4.final_tableau()}).to_string()
    }

    pub fn visit(&mut self, action: &str, arg: &str) -> String {
        let r = &mut self.0;
        match action {
            "walk" => {
                let Some(dest) = r
                    .routes()
                    .into_iter()
                    .find(|a| format!("{}{}", a.district.code(), a.number) == arg)
                else {
                    return "Route unavailable".into();
                };
                match r.walk_to(dest) {
                    Ok(()) => format!("Reached {arg}"),
                    Err(_) => "Finish the encounter or action first".into(),
                }
            }
            "search" => match r.search_home(arg) {
                Ok(drop) => format!(
                    "Found {} × {}",
                    drop.qty,
                    atlas::find_pickup(drop.ic_id).map_or(drop.ic_id, |p| p.name)
                ),
                Err(e) => format!("Nothing taken · {e:?}"),
            },
            "inspect" => {
                let Some(site) = systems::fragments::FRAGMENT_SITES
                    .iter()
                    .find(|s| s.anchor == r.valley.walk.at)
                else {
                    return "No fragment here".into();
                };
                if r.discover(site.index.into()) {
                    format!("{} collected", site.id)
                } else {
                    "Empty recess".into()
                }
            }
            "cottage" if r.valley.walk.at == AnchorId::new(DistrictId::I, 4) => {
                use valley::cottage::CottageChoice::*;
                let choice = match arg {
                    "knock" => Porch { quiet_knock: true },
                    "force" => Porch { quiet_knock: false },
                    "lift" => Kitchen { quiet_ladle: true },
                    "pull" => Kitchen { quiet_ladle: false },
                    "lower" => SittingRoom { quiet_volume: true },
                    "decoy" => SittingRoom {
                        quiet_volume: false,
                    },
                    "avoid" => Stair { quiet_step: true },
                    "creak" => Stair { quiet_step: false },
                    "return" => Bedroom { return_meter: true },
                    "borrow" => Bedroom {
                        return_meter: false,
                    },
                    _ => return "Unknown choice".into(),
                };
                r.valley.cottage_i4.apply_choice(choice);
                format!("Cottage · {arg}")
            }
            _ => "Unavailable here".into(),
        }
    }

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
            ["reader", state @ ("on" | "off")] => {
                let id = r.equipped().def().id;
                use gear::ResonanceReaderKind::*;
                let Some(kind) = [RainlineKnock, SnowglassHush, KilnBellRecoil]
                    .into_iter()
                    .find(|k| k.weapon_id() == id)
                else {
                    return "Hold Rainline, Snowglass or Kiln Bell first".into();
                };
                let slot = r.loadout.selected;
                r.update_loadout(|inv, care| {
                    let w = inv
                        .long_slots
                        .get_mut(slot)
                        .and_then(Option::as_mut)
                        .ok_or(atlas::InventoryError::UnknownItem)?;
                    if *state == "off" {
                        gear::remove_resonance_reader(w);
                    } else if let Some(part) = gear::fit_resonance_reader(w, kind, true, false, 0)
                        .map_err(|_| atlas::InventoryError::UnknownItem)?
                    {
                        inv.pickup(&part, 1, care)?;
                    }
                    Ok(())
                })
                .map(|_| format!("Reader {state}"))
                .map_err(|e| format!("{e:?}"))
            }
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
            "weapons":weapons::WEAPONS.iter().filter(|w|w.occupies_long_slot).map(|w| (w.id,atlas::find_pickup(w.ic_id).map(|p|p.name))).collect::<Vec<_>>(),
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

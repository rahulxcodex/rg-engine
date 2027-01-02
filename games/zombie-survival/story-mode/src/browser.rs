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
pub struct Clinic(Room, crate::save::CampaignSaveData);
#[wasm_bindgen]
impl Clinic {
    pub fn field_tick(&mut self, observations: &str) -> Result<String, JsValue> {
        let input = serde_json::from_str(observations)
            .map_err(|_| JsValue::from_str("Invalid field observation"))?;
        Ok(self.0.field_step(input))
    }
    pub fn new_story() -> Self {
        Self(Room::new(1), Default::default())
    }
    pub fn finish_dispatch(&mut self) {
        self.0.valley.travel.opening.dispatch_seen = true;
    }
    pub fn save_encounter(&mut self, json: &str) -> bool {
        if json.len() > 65536 {
            return false;
        }
        let Ok(value) = serde_json::from_str(json) else {
            return false;
        };
        self.0.valley.travel.opening.encounter = Some(value);
        true
    }
    pub fn field_transfer(&mut self, destination: &str, pursuit: bool) -> bool {
        let completed = (1..=40)
            .take_while(|&m| self.0.progress().missions_contains(m))
            .count() as u8;
        self.0
            .valley
            .field_transfer(destination, completed, pursuit)
    }

    pub fn recover_crossing(&mut self) -> bool {
        let completed = (1..=40)
            .take_while(|&m| self.0.progress().missions_contains(m))
            .count() as u8;
        self.0.valley.recover_crossing(completed)
    }

    pub fn recover_beached_skiff(&mut self) -> Option<String> {
        let completed = (1..=40)
            .take_while(|&m| self.0.progress().missions_contains(m))
            .count() as u8;
        self.0
            .valley
            .recover_beached_skiff(completed)
            .map(String::from)
    }

    pub fn phase1_job(&mut self, id: &str, alt: bool) -> bool {
        let completed = (1..=40)
            .take_while(|&m| self.0.progress().missions_contains(m))
            .count();
        let t = &mut self.0.valley.travel;
        let advanced = t.occupied.is_none()
            && systems::opening::job_action(
                &mut t.opening,
                &mut self.1.flags,
                completed as u8,
                t.player,
                id,
                alt,
            );
        if advanced {
            self.boss_checkpoint(id, alt);
        }
        advanced
    }
    pub fn phase4_action(&mut self, id: &str, alt: bool, resolution: &str) -> bool {
        use crate::contracts::BossResolution;
        let t = &mut self.0.valley.travel;
        if t.occupied.is_some() {
            return false;
        }
        let res = match resolution {
            "defeated" => Some(BossResolution::Defeated),
            "evaded" => Some(BossResolution::Evaded),
            "contained" => Some(BossResolution::Contained),
            _ => None,
        };
        let state = self.1.phase4.get_or_insert_with(Default::default);
        let Some(end) = state.interact(t.player, id, alt, &mut self.1.flags, res) else {
            return false;
        };
        if id == "r04_drum" {
            self.0.discover(4);
        }
        if end {
            let branch = if self.1.flags.decision(crate::registry::DecisionFlag::Names)
                == Some(crate::registry::DecisionBranch::B)
            {
                "B"
            } else {
                "A"
            };
            let _ = self.advance_beat_phase45(13..=16, branch);
        }
        true
    }
    pub fn phase4_job(&mut self, id: &str, alt: bool) -> bool {
        let completed = (1..=40)
            .take_while(|&m| self.0.progress().missions_contains(m))
            .count();
        let t = &mut self.0.valley.travel;
        if t.occupied.is_some() {
            return false;
        }
        let state = self.1.phase4.get_or_insert_with(Default::default);
        state.job_action(&mut self.1.flags, completed as u8, t.player, id, alt)
    }
    pub fn phase5_action(&mut self, id: &str, alt: bool, resolution: &str) -> bool {
        use crate::contracts::BossResolution;
        let t = &mut self.0.valley.travel;
        if t.occupied.is_some() {
            return false;
        }
        let res = match resolution {
            "defeated" => Some(BossResolution::Defeated),
            "evaded" => Some(BossResolution::Evaded),
            "contained" => Some(BossResolution::Contained),
            _ => None,
        };
        let state = self.1.phase5.get_or_insert_with(Default::default);
        let Some(end) = state.interact(t.player, id, alt, res) else {
            return false;
        };
        if id == "miner_niche" || id == "rigger_boss" {
            state.check_s15(&self.1.flags);
        }
        if id == "r05_rim" {
            self.0.discover(5);
        }
        if end {
            let _ = self.advance_beat_phase45(17..=20, "A");
        }
        true
    }
    pub fn phase5_job(&mut self, id: &str, alt: bool, resolution: &str) -> bool {
        use crate::contracts::BossResolution;
        let completed = (1..=40)
            .take_while(|&m| self.0.progress().missions_contains(m))
            .count();
        let t = &mut self.0.valley.travel;
        if t.occupied.is_some() {
            return false;
        }
        let res = match resolution {
            "defeated" => Some(BossResolution::Defeated),
            "evaded" => Some(BossResolution::Evaded),
            "contained" => Some(BossResolution::Contained),
            _ => None,
        };
        let state = self.1.phase5.get_or_insert_with(Default::default);
        let ok = state.job_action(&mut self.1.flags, completed as u8, t.player, id, alt, res);
        if ok
            && id.starts_with("S15-")
            && let Some(s15) = crate::registry::SideStoryId::new(15)
            && matches!(
                self.1.flags.side_outcome(s15),
                crate::registry::SideOutcome::ChoiceA
                    | crate::registry::SideOutcome::ChoiceB
                    | crate::registry::SideOutcome::LateTurnIn(_)
            )
        {
            self.0.valley.wildlife.s15_completed = true;
        }
        ok
    }
    pub fn phase6_action(&mut self, id: &str, alt: bool, resolution: &str) -> bool {
        use crate::contracts::BossResolution;
        let t = &mut self.0.valley.travel;
        if t.occupied.is_some() {
            return false;
        }
        let res = match resolution {
            "defeated" => Some(BossResolution::Defeated),
            "evaded" => Some(BossResolution::Evaded),
            "contained" => Some(BossResolution::Contained),
            _ => None,
        };
        let state = self.1.phase6.get_or_insert_with(Default::default);
        let Some(end) = state.interact(t.player, id, alt, &mut self.1.flags, res) else {
            return false;
        };
        if id == "r06_chair" {
            self.0.discover(6);
        }
        if id == "bathers_boss" {
            self.0.valley.water_weather.drain_c3_hotel_pool();
        }
        if id == "model_town" {
            self.0.valley.water_weather.trigger_m24_spill_warning();
        }
        if end {
            let branch = if self.1.flags.decision(crate::registry::DecisionFlag::Voice)
                == Some(crate::registry::DecisionBranch::B)
            {
                "B"
            } else {
                "A"
            };
            let _ = self.advance_beat_phase45(21..=24, branch);
        }
        true
    }
    pub fn phase6_job(&mut self, id: &str, alt: bool) -> bool {
        let completed = (1..=40)
            .take_while(|&m| self.0.progress().missions_contains(m))
            .count();
        let t = &mut self.0.valley.travel;
        if t.occupied.is_some() {
            return false;
        }
        let state = self.1.phase6.get_or_insert_with(Default::default);
        state.job_action(&mut self.1.flags, completed as u8, t.player, id, alt)
    }
    pub fn phase7_action(&mut self, id: &str, alt: bool, resolution: &str) -> bool {
        use crate::contracts::BossResolution;
        let t = &mut self.0.valley.travel;
        if t.occupied.is_some() {
            return false;
        }
        let res = match resolution {
            "defeated" => Some(BossResolution::Defeated),
            "evaded" => Some(BossResolution::Evaded),
            "contained" => Some(BossResolution::Contained),
            _ => None,
        };
        let state = self.1.phase7.get_or_insert_with(Default::default);
        let Some(end) = state.interact(t.player, id, alt, &mut self.1.flags, res) else {
            return false;
        };
        if id == "r07_flag" {
            self.0.discover(7);
        }
        if end {
            let branch = if self.1.flags.decision(crate::registry::DecisionFlag::Crew)
                == Some(crate::registry::DecisionBranch::B)
            {
                "B"
            } else {
                "A"
            };
            let _ = self.advance_beat_phase45(25..=28, branch);
        }
        true
    }
    pub fn phase7_job(&mut self, id: &str, alt: bool) -> bool {
        let completed = (1..=40)
            .take_while(|&m| self.0.progress().missions_contains(m))
            .count();
        let t = &mut self.0.valley.travel;
        if t.occupied.is_some() {
            return false;
        }
        let state = self.1.phase7.get_or_insert_with(Default::default);
        state.job_action(&mut self.1.flags, completed as u8, t.player, id, alt)
    }
    pub fn phase8_action(&mut self, id: &str, alt: bool, resolution: &str) -> bool {
        use crate::contracts::BossResolution;
        let t = &mut self.0.valley.travel;
        if t.occupied.is_some() {
            return false;
        }
        let res = match resolution {
            "defeated" => Some(BossResolution::Defeated),
            "evaded" => Some(BossResolution::Evaded),
            "contained" => Some(BossResolution::Contained),
            _ => None,
        };
        let state = self.1.phase8.get_or_insert_with(Default::default);
        let Some(end) = state.interact(t.player, id, alt, &mut self.1.flags, res) else {
            return false;
        };
        if id == "r08_balconies" {
            self.0.discover(8);
        }
        if end {
            let branch = match id {
                "tag_choice" | "chair_choice" if alt => "B",
                _ => "A",
            };
            let _ = self.advance_beat_phase45(29..=32, branch);
        }
        true
    }
    pub fn phase9_action(&mut self, id: &str, alt: bool) -> bool {
        let t = &mut self.0.valley.travel;
        if t.occupied.is_some() {
            return false;
        }
        let workers_remain = self
            .1
            .phase5
            .as_ref()
            .is_some_and(|p5| p5.workers_upstairs_unlocked);
        let state = self.1.phase9.get_or_insert_with(Default::default);
        let Some(end) = state.interact(t.player, id, alt, &mut self.1.flags) else {
            return false;
        };
        if id == "steward_choice" {
            state.assign_rear_guard(workers_remain, &self.1.flags);
        }
        if id == "three_horns_r09" {
            self.0.discover(9);
        }
        if end {
            let branch = match id {
                "steward_choice" if alt => "B",
                "count_twenty_four"
                    if self.1.flags.decision(crate::registry::DecisionFlag::Scout)
                        == Some(crate::registry::DecisionBranch::B) =>
                {
                    "B"
                }
                _ => "A",
            };
            let _ = self.advance_beat_phase45(33..=36, branch);
        }
        true
    }
    pub fn phase10_action(&mut self, id: &str, alt: bool, resolution: &str) -> bool {
        use crate::contracts::BossResolution;
        let t = &mut self.0.valley.travel;
        if t.occupied.is_some() {
            return false;
        }
        let player = t.player;
        let res = match resolution {
            "defeated" => Some(BossResolution::Defeated),
            "evaded" => Some(BossResolution::Evaded),
            "contained" => Some(BossResolution::Contained),
            _ => None,
        };
        let m35_diversion_earned = self
            .1
            .phase9
            .as_ref()
            .is_some_and(|p9| p9.m39_diversion_earned);
        // Capture pre-M39 protected return snapshot BEFORE mutating M38D state!
        let pre_m38_return = if id == "muster_plan_commit" && !alt {
            match self
                .0
                .checkpoint_v2(false, self.1.clone(), Some(self.0.valley.clone()))
            {
                Ok(bytes) => Some(bytes),
                Err(_) if self.1.protected_m38_return.is_none() => return false,
                Err(_) => None,
            }
        } else {
            None
        };
        let state = self.1.phase10.get_or_insert_with(Default::default);
        let Some(end) = state.interact(
            player,
            id,
            alt,
            &mut self.1.flags,
            res,
            m35_diversion_earned,
        ) else {
            return false;
        };
        if let Some(bytes) = pre_m38_return
            && self.1.protected_m38_return.is_none()
        {
            self.1.protected_m38_return = Some(bytes);
        }
        if end {
            let _ = self.advance_beat_phase45(37..=40, "A");
        }
        true
    }
    pub fn phase10_select_departure(&mut self, raw_branch: &str) -> Result<bool, JsValue> {
        let branch = crate::phase10::DepartureBranch::parse(raw_branch)
            .ok_or_else(|| JsValue::from_str("Unknown departure branch"))?;
        let state = self.1.phase10.get_or_insert_with(Default::default);
        state
            .select_departure(branch, &self.1.flags)
            .map(|()| true)
            .map_err(|e| JsValue::from_str(&e))
    }
    pub fn phase10_cancel_departure(&mut self) -> bool {
        self.1
            .phase10
            .as_mut()
            .is_some_and(crate::phase10::Phase10State::cancel_departure_before_stamp)
    }
    pub fn phase10_certificate_board(&self) -> String {
        serde_json::to_string(&crate::phase10::evaluate_certificate_board(&self.1.flags))
            .unwrap_or_default()
    }
    pub fn phase10_muster_plan(&self) -> String {
        let collected: std::collections::BTreeSet<u8> = self
            .0
            .valley
            .fragments
            .collected
            .iter()
            .filter_map(|v| u8::try_from(*v).ok())
            .collect();
        serde_json::to_string(&crate::phase10::build_muster_plan(
            &self.1.flags,
            &collected,
        ))
        .unwrap_or_default()
    }
    pub fn phase10_protected_return(&self) -> Option<Vec<u8>> {
        self.1.protected_m38_return.clone()
    }
    pub fn phase10_ending_album(&self) -> String {
        let album = self
            .1
            .phase10
            .as_ref()
            .and_then(|p| p.ending_album.as_ref());
        serde_json::to_string(&album).unwrap_or_else(|_| "null".into())
    }
    pub fn phase10_dock_cable_load(&mut self, load_id: u8) -> Result<String, JsValue> {
        let state = self.1.phase10.get_or_insert_with(Default::default);
        state
            .dock_cable_load(load_id)
            .map(|docked| {
                serde_json::json!({
                    "docked": docked,
                    "clinic_power_off": state.clinic_power_off,
                    "return_handle_hesitation": state.return_handle_hesitation,
                    "arrival_bell_rung": state.arrival_bell_rung,
                })
                .to_string()
            })
            .map_err(|e| JsValue::from_str(&e))
    }
    pub fn phase10_choir_waypoints(&self) -> String {
        serde_json::to_string(&crate::phase10::choir_gantry_waypoints()).unwrap_or_default()
    }
    pub fn phase10_board_state(&self) -> String {
        let board = self
            .1
            .phase10
            .as_ref()
            .map(|p| &p.departure_board)
            .cloned()
            .unwrap_or_default();
        serde_json::to_string(&board).unwrap_or_default()
    }
    pub fn phase10_errand_step(&mut self, step_id: &str) -> Result<String, JsValue> {
        let state = self.1.phase10.get_or_insert_with(Default::default);
        state
            .complete_errand_step(step_id)
            .map(|count| {
                serde_json::json!({
                    "completed_count": count,
                    "all_done": state.all_errand_steps_done(),
                })
                .to_string()
            })
            .map_err(|e| JsValue::from_str(&e))
    }
    pub fn phase10_closing_step(&mut self, delta_ticks: u32, tap_action: &str) -> Result<String, JsValue> {
        let flags = self.1.flags.clone();
        let state = self.1.phase10.get_or_insert_with(Default::default);
        let timeline = state.start_closing_timeline(&flags);
        if delta_ticks > 0 {
            timeline.advance(delta_ticks);
        }
        if !tap_action.is_empty() {
            timeline
                .apply_tap_action(tap_action)
                .map_err(|e| JsValue::from_str(&e))?;
        }
        Ok(serde_json::to_string(timeline).unwrap_or_default())
    }
    pub fn phase10_ending_albums(&self) -> String {
        let albums = self
            .1
            .phase10
            .as_ref()
            .map(|p| &p.ending_albums)
            .cloned()
            .unwrap_or_default();
        serde_json::to_string(&albums).unwrap_or_else(|_| "{}".into())
    }
    pub fn boss_encounter_checkpoint(
        &mut self,
        code: &str,
        phase: u8,
        objective_state: &str,
        kit_stock: u16,
        cache: u16,
        tick: u64,
    ) -> bool {
        use crate::contracts::{BossContractState, BossPhaseCheckpoint};
        use crate::registry::BossId;
        let num: u8 = match code {
            "B01" => 1,
            "B02" => 2,
            "B03" => 3,
            "B04" => 4,
            "B05" => 5,
            "B06" => 6,
            "B07" => 7,
            "B08" => 8,
            "B09" => 9,
            "B10" => 10,
            _ => return false,
        };
        let Some(id) = BossId::new(num) else {
            return false;
        };
        let boss = match code {
            "B03" => self
                .1
                .phase4
                .get_or_insert_with(Default::default)
                .usher
                .get_or_insert_with(|| BossContractState::new(id, false)),
            "B04" => self
                .1
                .phase5
                .get_or_insert_with(Default::default)
                .rigger
                .get_or_insert_with(|| BossContractState::new(id, false)),
            "B05" => self
                .1
                .phase6
                .get_or_insert_with(Default::default)
                .bathers
                .get_or_insert_with(|| BossContractState::new(id, false)),
            "B06" => self
                .1
                .phase7
                .get_or_insert_with(Default::default)
                .apron
                .get_or_insert_with(|| BossContractState::new(id, false)),
            "B07" => self
                .1
                .phase8
                .get_or_insert_with(Default::default)
                .coupled
                .get_or_insert_with(|| BossContractState::new(id, false)),
            "B08" => self
                .1
                .phase10
                .get_or_insert_with(Default::default)
                .choir
                .get_or_insert_with(|| BossContractState::new(id, false)),
            "B09" => self
                .1
                .phase5
                .get_or_insert_with(Default::default)
                .white_dog
                .get_or_insert_with(|| BossContractState::new(id, false)),
            _ => {
                if self.1.active_boss.as_ref().is_none_or(|b| b.boss != id) {
                    self.1.active_boss = Some(BossContractState::new(id, false));
                }
                match self.1.active_boss.as_mut() {
                    Some(b) => b,
                    None => return false,
                }
            }
        };
        boss.checkpoint_phase(BossPhaseCheckpoint {
            boss: id,
            phase,
            objective_state: objective_state.into(),
            kit_stock,
            remaining_cache: cache,
            tick,
        });
        true
    }
    /// Records a failed boss attempt and returns tell diagram / slower telegraph hints per common contract.
    pub fn boss_fail_hint(&mut self, code: &str) -> String {
        use crate::contracts::BossContractState;
        use crate::registry::BossId;
        let boss = match code {
            "B01" => {
                let Some(id) = BossId::new(1) else {
                    return String::new();
                };
                if self.1.active_boss.as_ref().is_none_or(|b| b.boss != id) {
                    self.1.active_boss = Some(BossContractState::new(id, false));
                }
                match self.1.active_boss.as_mut() {
                    Some(b) => b,
                    None => return String::new(),
                }
            }
            "B02" => {
                let Some(id) = BossId::new(2) else {
                    return String::new();
                };
                if self.1.active_boss.as_ref().is_none_or(|b| b.boss != id) {
                    self.1.active_boss = Some(BossContractState::new(id, false));
                }
                match self.1.active_boss.as_mut() {
                    Some(b) => b,
                    None => return String::new(),
                }
            }
            "B10" => {
                let Some(id) = BossId::new(10) else {
                    return String::new();
                };
                if self.1.active_boss.as_ref().is_none_or(|b| b.boss != id) {
                    self.1.active_boss = Some(BossContractState::new(id, false));
                }
                match self.1.active_boss.as_mut() {
                    Some(b) => b,
                    None => return String::new(),
                }
            }
            "B03" => {
                let Some(id) = BossId::new(3) else {
                    return String::new();
                };
                let s = self.1.phase4.get_or_insert_with(Default::default);
                s.usher
                    .get_or_insert_with(|| BossContractState::new(id, false))
            }
            "B04" => {
                let Some(id) = BossId::new(4) else {
                    return String::new();
                };
                let s = self.1.phase5.get_or_insert_with(Default::default);
                s.rigger
                    .get_or_insert_with(|| BossContractState::new(id, false))
            }
            "B05" => {
                let Some(id) = BossId::new(5) else {
                    return String::new();
                };
                let s = self.1.phase6.get_or_insert_with(Default::default);
                s.bathers
                    .get_or_insert_with(|| BossContractState::new(id, false))
            }
            "B06" => {
                let Some(id) = BossId::new(6) else {
                    return String::new();
                };
                let s = self.1.phase7.get_or_insert_with(Default::default);
                s.apron
                    .get_or_insert_with(|| BossContractState::new(id, false))
            }
            "B07" => {
                let Some(id) = BossId::new(7) else {
                    return String::new();
                };
                let s = self.1.phase8.get_or_insert_with(Default::default);
                s.coupled
                    .get_or_insert_with(|| BossContractState::new(id, false))
            }
            "B08" => {
                let Some(id) = BossId::new(8) else {
                    return String::new();
                };
                let s = self.1.phase10.get_or_insert_with(Default::default);
                s.choir
                    .get_or_insert_with(|| BossContractState::new(id, false))
            }
            "B09" => {
                let Some(id) = BossId::new(9) else {
                    return String::new();
                };
                let s = self.1.phase5.get_or_insert_with(Default::default);
                s.white_dog
                    .get_or_insert_with(|| BossContractState::new(id, false))
            }
            _ => return String::new(),
        };
        boss.record_failure();
        let diagram = match code {
            "B01" => "B01 Conductor: Lantern up (1.6 s) → step off stripe. Carriage loop, throw opposite lever, second charge, shut cage (or 240 dmg harness).",
            "B02" => "B02 Net Mother: Bubbles rising (1.3 s) → step to white ring. Pull port and starboard handles, cut net (or 2×90 float knots).",
            "B03" => crate::phase4::B03_TELL_DIAGRAM,
            "B04" => crate::phase5::B04_TELL_DIAGRAM,
            "B05" => crate::phase6::B05_TELL_DIAGRAM,
            "B06" => crate::phase7::B06_TELL_DIAGRAM,
            "B07" => crate::phase8::B07_TELL_DIAGRAM,
            "B08" => crate::phase10::B08_TELL_DIAGRAM,
            "B10" => "B10 Wax Keeper: Vermilion sleeve up (1.4 s) → clear tray. Place docket after missed stamp (or hunt/defeat).",
            _ => crate::phase5::B09_TELL_DIAGRAM,
        };
        serde_json::json!({
            "attempts": boss.failed_attempts,
            "show_tell_diagram": boss.show_tell_diagram(),
            "offer_slower_telegraphs": boss.offer_slower_telegraphs(),
            "diagram": if boss.show_tell_diagram() { Some(diagram) } else { None },
        })
        .to_string()
    }
    fn advance_beat_phase45(
        &mut self,
        mut range: std::ops::RangeInclusive<u32>,
        branch: &str,
    ) -> bool {
        use crate::registry::{DecisionBranch, DecisionFlag, MissionId};
        let Some(number) = range.find(|&id| !self.0.progress().missions_contains(id)) else {
            return false;
        };
        let Some(mission_id) = MissionId::new(number as u8) else {
            return false;
        };
        let beat = self.1.active_mission.as_ref().map_or(0, |m| m.beat_index);
        if beat == 3 {
            if let Some(flag) = DecisionFlag::ALL
                .into_iter()
                .find(|f| f.mission() == mission_id)
            {
                let d = if branch == "B" {
                    DecisionBranch::B
                } else {
                    DecisionBranch::A
                };
                self.1.flags.set_decision(flag, d);
            }
            self.1.active_mission = None;
            return self.0.complete(number);
        }
        let state =
            self.1
                .active_mission
                .get_or_insert_with(|| crate::mission::ActiveMissionState {
                    mission_id,
                    beat_index: 0,
                    completed_beats: Default::default(),
                    objective_counts: Default::default(),
                    choices_made: Default::default(),
                    last_checkpoint: None,
                    recovery_count: 0,
                });
        let key = format!("{}{}", mission_id.code(), ['A', 'B', 'C', 'D'][beat]);
        state.completed_beats.insert(key.clone());
        state.last_checkpoint = Some(key);
        state.beat_index += 1;
        true
    }
    pub fn opening_action(&mut self, id: &str, alt: bool, failed: bool) -> bool {
        let travel = &mut self.0.valley.travel;
        if travel.occupied.is_some() {
            return false;
        }
        let mut next = travel.opening.clone();
        let Some(end) = next.interact(travel.player, id, alt, failed) else {
            return false;
        };
        let branch = if next.alternate("key") { "B" } else { "A" };
        if end && !self.advance_beat(branch, true) {
            return false;
        }
        if id == "power" {
            use crate::registry::{DecisionBranch, DecisionFlag};
            self.1.flags.set_decision(
                DecisionFlag::Power,
                if alt {
                    DecisionBranch::B
                } else {
                    DecisionBranch::A
                },
            );
        }
        match (id, alt) {
            ("band", _) => {
                self.0.discover(1);
            }
            ("elbow", false) => {
                self.0.discover(2);
            }
            ("drawer", false) => {
                self.0.discover(3);
            }
            ("drum", _) => self.1.flags.storm = crate::registry::StormStage::Rising,
            ("section1" | "section2" | "port", _) => {
                if let Some(s07) = crate::registry::SideStoryId::new(7) {
                    next.s07_checked = Some(format!("{:?}", self.1.flags.side_outcome(s07)));
                }
            }
            _ => {}
        }
        use crate::contracts::{CompanionCommand, CompanionState, NpcAvailability, NpcState};
        const INEZ: &str = "CAST_Inez_Tal";
        const DENI: &str = "CAST_Deni_Vale";
        let field = NpcAvailability::FieldStation;
        let station = match id {
            "shutter" => Some((INEZ, 1, field)),
            "hatch" => {
                self.1.companion = Some(CompanionState {
                    id: INEZ.into(),
                    command: CompanionCommand::Come,
                    rally_anchor: None,
                    route_blocked: false,
                    injured: false,
                    recovering: false,
                });
                None
            }
            "pad" => {
                self.1.companion = None;
                Some((INEZ, 2, field))
            }
            "board" => Some((DENI, 2, field)),
            "west" => Some(("WITNESS_Ladder", 4, field)),
            "garden" if next.stranded => Some((DENI, 4, NpcAvailability::RemotePhone)),
            "garden" | "attic" | "loop" => Some((DENI, 4, field)),
            _ => None,
        };
        if let Some((name, number, availability)) = station {
            self.1.npcs.insert(
                name.into(),
                NpcState {
                    id: name.into(),
                    anchor: AnchorId::new(DistrictId::I, number),
                    availability,
                    resume_key: next.stranded.then(|| "attic".into()),
                    injured: false,
                    helped_when_injured: false,
                },
            );
        }
        self.0.valley.travel.opening = next;
        if id == "span" {
            self.0.valley.field_transfer("H1", 12, false);
        }
        self.boss_checkpoint(id, alt);
        true
    }
    pub fn start() -> Self {
        let mut r = Room::new(1);
        r.complete(1);
        r.complete(2);
        r.valley.travel.opening.dispatch_seen = true;
        r.valley.travel.opening.step = 20;
        Self(r, Default::default())
    }
    pub fn start_after_phase(after_phase: u8) -> Self {
        let fx = crate::fixtures::fixture_after_phase(
            1,
            after_phase,
            crate::fixtures::FixtureOptions::default(),
        );
        let mut room = fx.room;
        if after_phase >= 1 {
            room.valley.travel.opening.dispatch_seen = true;
            room.valley.travel.opening.step = systems::opening::stops().len();
        }
        let campaign = crate::save::CampaignSaveData {
            flags: fx.flags,
            phase4: (after_phase >= 3).then(Default::default),
            phase5: (after_phase >= 4).then(Default::default),
            phase6: (after_phase >= 5).then(Default::default),
            phase7: (after_phase >= 6).then(Default::default),
            phase8: (after_phase >= 7).then(Default::default),
            phase9: (after_phase >= 8).then(Default::default),
            phase10: (after_phase >= 9).then(Default::default),
            ..Default::default()
        };
        Self(room, campaign)
    }
    pub fn load(bytes: &[u8]) -> Result<Clinic, JsValue> {
        Room::restore_v2(1, bytes)
            .and_then(|(mut room, mut campaign, _, _)| {
                let beat = campaign.active_mission.as_ref().map_or(0, |m| m.beat_index);
                let done = (1..=12)
                    .take_while(|&m| room.progress().missions_contains(m))
                    .count();
                let expected = if done == 12 { 48 } else { done * 4 + beat };
                let done_all = (1..=24)
                    .take_while(|&m| room.progress().missions_contains(m))
                    .count();
                if done >= 8 && campaign.flags.storm == crate::registry::StormStage::Dry {
                    campaign.flags.storm = crate::registry::StormStage::Rising;
                }
                if done_all >= 24 {
                    campaign.flags.storm = crate::registry::StormStage::SpillWarning;
                    room.valley.water_weather.trigger_m24_spill_warning();
                }
                let opening = &mut room.valley.travel.opening;
                let route = systems::opening::route();
                // Legacy journals stopped recording field stops at the M02 handoff.
                if done >= 2
                    && (opening.step == 0
                        || (expected > 8 && opening.step == 20)
                        || (expected > 16 && opening.step == systems::opening::stops().len()))
                {
                    opening.dispatch_seen = true;
                    opening.step = route
                        .iter()
                        .enumerate()
                        .filter(|(_, q)| q.end)
                        .nth(expected - 1)
                        .map_or(route.len(), |(i, _)| i + 1);
                }
                let bad_p4 = campaign.phase4.as_ref().is_some_and(|p4| {
                    p4.step > crate::phase4::stops().len()
                        || crate::phase4::jobs()
                            .iter()
                            .zip(p4.jobs)
                            .any(|(job, n)| n > job.tasks.len())
                });
                let bad_p5 = campaign.phase5.as_ref().is_some_and(|p5| {
                    p5.step > crate::phase5::stops().len()
                        || crate::phase5::jobs()
                            .iter()
                            .zip(p5.jobs)
                            .any(|(job, n)| n > job.tasks.len())
                });
                let bad_p6 = campaign.phase6.as_ref().is_some_and(|p6| {
                    p6.step > crate::phase6::stops().len()
                        || crate::phase6::jobs()
                            .iter()
                            .zip(p6.jobs)
                            .any(|(job, n)| n > job.tasks.len())
                });
                let bad_p7 = campaign.phase7.as_ref().is_some_and(|p7| {
                    p7.step > crate::phase7::stops().len()
                        || crate::phase7::jobs()
                            .iter()
                            .zip(p7.jobs)
                            .any(|(job, n)| n > job.tasks.len())
                });
                let bad_p8 = campaign
                    .phase8
                    .as_ref()
                    .is_some_and(|p8| p8.step > crate::phase8::stops().len());
                let bad_p9 = campaign
                    .phase9
                    .as_ref()
                    .is_some_and(|p9| p9.step > crate::phase9::stops().len());
                let bad_p10 = campaign
                    .phase10
                    .as_ref()
                    .is_some_and(|p10| p10.step > crate::phase10::stops().len());
                for (i, job) in systems::opening::jobs().iter().enumerate() {
                    if let Some(side) = crate::registry::SideStoryId::new((i + 1) as u8)
                        && campaign.flags.side_outcome(side).is_resolved()
                    {
                        opening.jobs[i] = job.tasks.len();
                    }
                }
                let inconsistent = route.iter().take(opening.step).filter(|q| q.end).count()
                    != expected
                    || systems::opening::jobs()
                        .iter()
                        .zip(opening.jobs)
                        .any(|(job, n)| n > job.tasks.len())
                    || bad_p4
                    || bad_p5
                    || bad_p6
                    || bad_p7
                    || bad_p8
                    || bad_p9
                    || bad_p10;
                if inconsistent
                    || !room.valley.travel.valid()
                    || campaign
                        .active_mission
                        .as_ref()
                        .is_some_and(|m| m.beat_index >= 4)
                {
                    return Err(Failure::Invalid);
                }
                Ok(Self(room, campaign))
            })
            .map_err(|_| JsValue::from_str("Incompatible checkpoint"))
    }
    pub fn save(&mut self) -> Result<Vec<u8>, JsValue> {
        self.0
            .checkpoint_v2(false, self.1.clone(), None)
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
                cue = match r.valley.west_road_car.press_horn() {
                    systems::fleet::HornOutcome::FlatClick => "Battery disconnected",
                    systems::fleet::HornOutcome::Sounded { .. } => {
                        f.horn = true;
                        r.valley.wildlife.react_to_horn();
                        "Car horn"
                    }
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

    /// Dispatches interactive Phase 3 system actions so every atlas group is reachable in browser.
    pub fn systems_action(&mut self, action: &str, arg: &str) -> String {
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
            "water_vent_f3" => {
                v.water_weather.vent_f3_steam();
                "F3 steam vented".into()
            }
            "water_spill_release" => {
                v.water_weather.trigger_spill_release();
                "Spill released (independent of cosmetic weather)".into()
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
            "wild_settle_crows" => {
                v.wildlife.settle_crows();
                "Crows resettled on K2/H1/F4 perches · 0/3 airborne".into()
            }
            "wild_e3_bark" => {
                v.wildlife.dog_heard_at_e3 = true;
                "Distant bark heard above E3".into()
            }
            "wild_m35" => {
                v.wildlife.m35_started = true;
                "M35 started · B4 deer pair clears route".into()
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
            "car_door" => if v.west_road_car.toggle_door() {
                "Driver door opened"
            } else {
                "Driver door closed"
            }
            .into(),
            "car_hood" => if v.west_road_car.toggle_hood() {
                "Hood propped open"
            } else {
                "Hood closed"
            }
            .into(),
            "car_hazards" => if v.west_road_car.toggle_hazards() {
                "Hazards ON"
            } else if v.west_road_car.battery == systems::fleet::BatteryLocation::InCar {
                "Hazards OFF"
            } else {
                "Hazards unavailable · battery disconnected"
            }
            .into(),
            "car_wipers" => if v.west_road_car.toggle_wipers() {
                "Wipers ON"
            } else if v.west_road_car.battery == systems::fleet::BatteryLocation::InCar {
                "Wipers OFF"
            } else {
                "Wipers unavailable · battery disconnected"
            }
            .into(),
            "car_headlights" => {
                if v.west_road_car.toggle_headlights() {
                    format!("Headlights ON (charge {:.0}%)", v.west_road_car.charge_pct)
                } else if v.west_road_car.battery == systems::fleet::BatteryLocation::InCar {
                    "Headlights OFF".into()
                } else {
                    "Headlights unavailable · battery disconnected".into()
                }
            }
            "car_reverse" => {
                let next = !v.west_road_car.reverse_lamps_on;
                v.west_road_car.set_reverse(next);
                if v.west_road_car.reverse_lamps_on {
                    "Reverse lamps ON".into()
                } else {
                    "Reverse lamps OFF".into()
                }
            }
            "car_flat" => {
                let side = if arg == "right" { "right" } else { "left" };
                v.west_road_car.set_flat_tire(Some(side));
                format!("Flat tire set on {side} side (pull tuning unspecified)")
            }
            "car_repair_flat" => if v.west_road_car.repair_flat_tire() {
                "Flat tire repaired"
            } else {
                "No flat tire to repair"
            }
            .into(),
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
                let trimmed = arg.trim();
                let (d_str, num) = if trimmed.len() >= 2 {
                    let (a, b) = trimmed.split_at(1);
                    (
                        a,
                        b.parse::<u8>()
                            .ok()
                            .filter(|n| (1..=4).contains(n))
                            .unwrap_or(1),
                    )
                } else {
                    (trimmed, 1)
                };
                let Some(d) = parse_district(d_str) else {
                    return "Unknown district".into();
                };
                let src = AnchorId::new(d, num);
                let dst = AnchorId::new(d, (num % 4) + 1);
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
                let status = match v.secrets.secret_state(d) {
                    systems::secrets::ClueState::Untouched => "unsolved",
                    systems::secrets::ClueState::Solved => "solved",
                    systems::secrets::ClueState::Collected => "collected",
                };
                match systems::secrets::reward_card_for(d) {
                    Some(c) => format!(
                        "{} [{status}] ({}x{} cm) · {}",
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
            "tt_match" => {
                let target = v.two_taps.current_target().to_vec();
                v.two_taps.submit_round(&target, &target);
                v.two_taps.onlooker_reaction().into()
            }
            "tt_miss" => {
                let target = v.two_taps.current_target().to_vec();
                v.two_taps
                    .submit_round(&target, &[systems::minigames::TapSymbol::Short]);
                format!("Missed · {}/2 misses", v.two_taps.misses)
            }
            "tt_symbol_mode" => {
                v.two_taps.symbol_mode = !v.two_taps.symbol_mode;
                if v.two_taps.symbol_mode {
                    "Two taps symbol mode ON"
                } else {
                    "Two taps symbol mode OFF (timing mode)"
                }
                .into()
            }
            "tt_custom" => {
                use systems::minigames::TapSymbol;
                let parsed: Option<Vec<TapSymbol>> = arg
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(|tok| match tok.to_ascii_lowercase().as_str() {
                        "s" | "short" | "." => Some(TapSymbol::Short),
                        "l" | "long" | "-" => Some(TapSymbol::Long),
                        _ => None,
                    })
                    .collect();
                let Some(input) = parsed else {
                    return "Invalid tap sequence (use S/L or short/long separated by commas)"
                        .into();
                };
                if !systems::minigames::TwoTapsGame::is_valid_sequence(&input) {
                    return "Enter 2 to 5 taps".into();
                }
                let target = v.two_taps.current_target().to_vec();
                if v.two_taps.submit_round(&target, &input) {
                    v.two_taps.onlooker_reaction().into()
                } else {
                    format!("Missed · {}/2 misses", v.two_taps.misses)
                }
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
            "ft_untimed" => {
                v.float_test.untimed_mode = !v.float_test.untimed_mode;
                if v.float_test.untimed_mode {
                    "Float test untimed mode ON"
                } else {
                    "Float test timed mode ON"
                }
                .into()
            }
            "ft_run" => {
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
        let site_statuses: Vec<_> = [
            systems::water_weather::WaterSiteId::IFPuddles,
            systems::water_weather::WaterSiteId::LDelta,
            systems::water_weather::WaterSiteId::E4Sump,
            systems::water_weather::WaterSiteId::CLakeAndPool,
            systems::water_weather::WaterSiteId::DSpillway,
        ]
        .into_iter()
        .map(|site| v.water_weather.site_status(site))
        .collect();
        let pa_status: std::collections::BTreeMap<_, _> = v
            .secrets
            .pa_nodes
            .iter()
            .map(|(k, n)| {
                (
                    k.as_str(),
                    serde_json::json!({
                        "warm": n.needle_warm,
                        "cooling_ticks": n.cooling_ticks,
                        "dest": n.last_crowd_destination.map(|a| format!("{}{}", a.district.code(), a.number)),
                        "wired_to": n.wired_to.map(|a| format!("{}{}", a.district.code(), a.number)),
                    }),
                )
            })
            .collect();
        let secret_states: std::collections::BTreeMap<_, _> = DistrictId::ALL
            .into_iter()
            .map(|d| (d.code(), format!("{:?}", v.secrets.secret_state(d))))
            .collect();
        let tt_target: Vec<&str> = v
            .two_taps
            .current_target()
            .iter()
            .map(|t| match t {
                systems::minigames::TapSymbol::Short => "S",
                systems::minigames::TapSymbol::Long => "L",
            })
            .collect();
        serde_json::json!({
            "terrain": {
                "datum_m": systems::terrain::DATUM_L2_TIDE_M,
                "rail_gauge_m": systems::terrain::RAIL_GAUGE_M,
                "steep_links_needing_viaduct": steep_links,
                "assets": systems::terrain::TERRAIN_ASSETS.iter().map(|a| a.asset_id).collect::<Vec<_>>(),
                "grass": {
                    "bend_near_feet_only": systems::terrain::GRASS_INTERACTION.bend_near_feet_only,
                    "bend_radius_m": systems::terrain::GRASS_INTERACTION.bend_radius_m,
                    "disable_distant_response": systems::terrain::GRASS_INTERACTION.disable_distant_response,
                },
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
                "site_statuses": site_statuses,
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
                "door_open": v.west_road_car.door_open,
                "hood_open": v.west_road_car.hood_open,
                "headlights_on": v.west_road_car.headlights_on,
                "hazards_on": v.west_road_car.hazards_on,
                "wipers_on": v.west_road_car.wipers_on,
                "reverse_lamps_on": v.west_road_car.reverse_lamps_on,
                "flat_tire_side": v.west_road_car.flat_tire_side,
                "cargo_secured": v.west_road_car.cargo_secured(),
                "odometer_km": v.west_road_car.odometer_km,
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
                "pa_status": pa_status,
                "secret_states": secret_states,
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
                    "wins": v.two_taps.wins,
                    "misses": v.two_taps.misses,
                    "symbol_mode": v.two_taps.symbol_mode,
                    "target": tt_target,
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
                    "untimed_mode": v.float_test.untimed_mode,
                    "step": v.float_test.step,
                    "slip_labels": systems::minigames::FLOAT_SLIP_LABELS,
                    "matched": v.float_test.matched_floats,
                    "skiff_name": v.float_test.skiff_name(),
                },
            },
        })
        .to_string()
    }

    /// Field journal confirmations are explicit and require arrival at the authored route.
    pub fn confirm_beat(&mut self, branch: &str) -> bool {
        self.advance_beat(branch, false)
    }
}

impl Clinic {
    fn boss_checkpoint(&mut self, id: &str, alt: bool) {
        use crate::{
            contracts::{BossContractState, BossPhaseCheckpoint, BossResolution},
            registry::BossId,
        };
        let (number, phase) = match id {
            "points" => (1, 1),
            "door" => (1, 2),
            "lever" => (1, 3),
            "section2" => (2, 1),
            "port" => (2, 2),
            "starboard" => (2, 3),
            "S08-2" => (10, 1),
            "S08-3" => (10, 2),
            "cage" | "net" | "S08-5" => {
                if let Some(active) = self.1.active_boss.as_mut() {
                    active.resolve(if alt {
                        BossResolution::Defeated
                    } else {
                        BossResolution::Contained
                    });
                }
                return;
            }
            _ => return,
        };
        let Some(boss) = BossId::new(number) else {
            return;
        };
        let mut active = BossContractState::new(boss, false);
        active.checkpoint_phase(BossPhaseCheckpoint {
            boss,
            phase,
            objective_state: id.into(),
            kit_stock: u16::from(self.0.equipped().mag),
            remaining_cache: 0,
            tick: self.0.actor.now(),
        });
        self.1.active_boss = Some(active);
    }

    fn advance_beat(&mut self, branch: &str, opening: bool) -> bool {
        use crate::registry::{DecisionBranch, DecisionFlag, MissionId};
        let Some(number) = (1..=40).find(|&id| !self.0.progress().missions_contains(id)) else {
            return false;
        };
        if opening != (number <= 12) {
            return false;
        }
        let Some(mission_id) = MissionId::new(number as u8) else {
            return false;
        };
        let beat = self.1.active_mission.as_ref().map_or(0, |m| m.beat_index);
        if beat >= 4
            || self.0.valley.travel.occupied.is_some()
            || self
                .1
                .active_mission
                .as_ref()
                .is_some_and(|m| m.mission_id != mission_id)
        {
            return false;
        }
        let Some(route) = include_str!("../plan/master/Critical-path.csv")
            .lines()
            .nth(number as usize)
            .and_then(|row| row.split(',').nth(3))
        else {
            return false;
        };
        let stops: Vec<_> = route.split('–').collect();
        let target = stops[(beat * (stops.len() - 1) + 1) / 3];
        let p = self.0.valley.travel.player;
        if !opening
            && !valley::atlas::LANDMARKS.iter().any(|l| {
                format!("{}{}", l.id.district.code(), l.id.number) == target
                    && (p.x - 1000. * l.coord.east).hypot(p.z - 1000. * l.coord.north) <= 26.
            })
        {
            return false;
        }
        if beat == 3 {
            if let Some(flag) = DecisionFlag::ALL
                .into_iter()
                .find(|f| f.mission() == mission_id)
            {
                let decision = match branch {
                    "A" => DecisionBranch::A,
                    "B" => DecisionBranch::B,
                    _ => return false,
                };
                self.1.flags.set_decision(flag, decision);
            }
            self.1.active_mission = None;
            return self.0.complete(number);
        }
        let state =
            self.1
                .active_mission
                .get_or_insert_with(|| crate::mission::ActiveMissionState {
                    mission_id,
                    beat_index: 0,
                    completed_beats: Default::default(),
                    objective_counts: Default::default(),
                    choices_made: Default::default(),
                    last_checkpoint: None,
                    recovery_count: 0,
                });
        let key = format!("{}{}", mission_id.code(), ['A', 'B', 'C', 'D'][beat]);
        state.completed_beats.insert(key.clone());
        state.last_checkpoint = Some(key);
        state.beat_index += 1;
        true
    }
}
#[wasm_bindgen]
impl Clinic {
    pub fn travel_state(&mut self) -> String {
        let mission = (1..=40).find(|&id| !self.0.progress().missions_contains(id));
        let v = &mut self.0.valley;
        let vehicles: Vec<_> = (0..3)
            .filter_map(|i| {
                let car = v.road_vehicle(i)?;
                Some(serde_json::json!({
                    "id": car.vehicle_id,
                    "key": car.has_key,
                    "fuel": car.fuel_units,
                    "damage": car.chassis_damage,
                    "heat": car.engine_heat,
                    "km": car.odometer_km,
                    "max": systems::fleet::DRIVABLE_STATS[i].max_speed_kmh,
                }))
            })
            .collect();
        serde_json::json!({
            "beat": self.1.active_mission.as_ref().map_or(0, |m| m.beat_index),
            "choices": self.1.flags.decisions,
            "side": self.1.flags.side_outcomes,
            "storm":self.1.flags.storm,
            "certificates":self.1.flags.certificates,
            "favor": self.1.flags.favor,
            "duplicate_cert_tickets": self.1.flags.duplicate_cert_tickets,
            "phase4": self.1.phase4,
            "phase5": self.1.phase5,
            "phase6": self.1.phase6,
            "phase7": self.1.phase7,
            "phase8": self.1.phase8,
            "phase9": self.1.phase9,
            "phase10": self.1.phase10,
            "protected_m38_return_saved": self.1.protected_m38_return.is_some(),
            "departure_committed": self.1.flags.departure_committed,
            "travel": v.travel,
            "vehicles": vehicles,
            "fragments": v.fragments.collected,
            "mission": mission,
            "cottage": v.cottage_i4,
            "world_deltas": v.world_deltas,
        })
        .to_string()
    }

    pub fn travel_move(
        &mut self,
        x: f64,
        z: f64,
        yaw: f64,
        upstairs: bool,
        reverse: bool,
        impact: f64,
    ) -> Result<(), JsValue> {
        self.0
            .valley
            .travel_step(
                systems::travel::Pose { x, z, yaw },
                upstairs,
                reverse,
                impact,
            )
            .map_err(|e| JsValue::from_str(&e))
    }

    pub fn board(&mut self, i: usize) -> String {
        self.0.valley.board(i).map_or_else(|e| e, String::from)
    }

    pub fn leave_car(&mut self, x: f64, z: f64, yaw: f64) -> bool {
        self.0.valley.leave_car(systems::travel::Pose { x, z, yaw })
    }

    pub fn inspect_site(&mut self, id: &str) -> String {
        use systems::fragments::{FRAGMENT_SITES, INSPECT_REACH_M};
        let v = &mut self.0.valley;
        let p = v.travel.player;
        let distance = |c: valley::KmCoord| (p.x - c.east * 1000.).hypot(p.z - c.north * 1000.);
        if v.travel.occupied.is_some() {
            return "Park and exit first".into();
        }
        if let Some(h) = valley::homes::home(id) {
            if distance(h.coord()) <= 3. {
                v.travel.inspected.insert(id.into());
                return format!("{} · {}", h.evidence, h.interaction);
            }
        }
        if !v.fragments.collected.contains(&1) {
            return "Follow the wristband at intake".into();
        }
        for f in FRAGMENT_SITES {
            if f.id != id {
                continue;
            }
            if let Some(l) = valley::atlas::landmark(f.anchor) {
                let mut c = l.coord;
                c.north -= 0.012;
                if distance(c) <= INSPECT_REACH_M {
                    return if self.0.discover(u32::from(f.index)) {
                        format!("{} recovered", f.id)
                    } else {
                        "Empty recess".into()
                    };
                }
            }
        }
        "Move closer".into()
    }

    pub fn cottage_action(&mut self, i: usize, quiet: bool) -> bool {
        use valley::cottage::CottageChoice::*;
        let v = &mut self.0.valley;
        let Some(home) = valley::homes::home("I01") else {
            return false;
        };
        let p = v.travel.player;
        let x = p.x - home.coord().east * 1000.;
        let z = p.z - home.coord().north * 1000.;
        let here = match i {
            0 => x.abs() < 1.8 && (-8.0..-5.0).contains(&z),
            1 => x < -0.3 && z < 2.2 && z > -3.1,
            2 => x > -0.3 && z > -3.1,
            3 => (x - 2.15).abs() < 1. && (z + 1.35).abs() < 1.6,
            4 => v.travel.upstairs,
            _ => false,
        };
        if !here
            || x.abs() > 5.
            || z > 6.
            || v.travel.occupied.is_some()
            || v.travel.upstairs != (i == 4)
            || v.travel.decisions[i].is_some()
        {
            return false;
        }
        v.travel.decisions[i] = Some(quiet);
        v.cottage_i4.apply_choice(
            [
                Porch { quiet_knock: quiet },
                Kitchen { quiet_ladle: quiet },
                SittingRoom {
                    quiet_volume: quiet,
                },
                Stair { quiet_step: quiet },
                Bedroom {
                    return_meter: quiet,
                },
            ][i],
        );
        true
    }

    /// Static survey data, sampled once when the 3D walk opens. All units are metres.
    pub fn valley_scene(&self) -> String {
        use valley::{KmCoord, VALLEY_HEIGHT_KM, VALLEY_WIDTH_KM};
        let step = 50;
        let cols = (VALLEY_WIDTH_KM * 1000.0) as usize / step + 1;
        let rows = (VALLEY_HEIGHT_KM * 1000.0) as usize / step + 1;
        let heights: Vec<_> = (0..rows * cols)
            .map(|i| {
                systems::terrain::elevation_at(KmCoord {
                    east: (i % cols * step) as f64 / 1000.0,
                    north: (i / cols * step) as f64 / 1000.0,
                }) as f32
            })
            .collect();
        let mut sites = Vec::new();
        let mut site = |id: String, kind: &str, name: &str, coord: KmCoord, detail: &str| {
            sites.push(serde_json::json!({
                "id": id, "kind": kind, "name": name, "detail": detail,
                "x": coord.east * 1000.0, "z": coord.north * 1000.0
            }));
        };
        let code = |a: AnchorId| format!("{}{}", a.district.code(), a.number);
        for l in valley::atlas::LANDMARKS {
            site(code(l.id), "anchor", l.p7_source, l.coord, l.access);
        }
        for o in valley::atlas::OUTPOSTS {
            site(code(o.id), "outpost", o.name, o.coord(), o.feature);
        }
        for h in valley::homes::HOMES {
            site(h.id.into(), "home", h.household, h.coord(), h.evidence);
        }
        let homes: std::collections::BTreeMap<_, _> = valley::homes::HOMES
            .iter()
            .map(|h| (h.id, h.catalog_name()))
            .collect();
        let fragments:Vec<_>=systems::fragments::FRAGMENT_SITES.iter().map(|f|serde_json::json!({"anchor":code(f.anchor),"id":f.id,"site":f.site,"action":f.action,"index":f.index})).collect();
        let roads: Vec<_> = valley::routes::all_cross_district_edges()
            .map(|e| serde_json::json!([code(e.from), code(e.to), e.unlock_mission]))
            .collect();
        serde_json::json!({
            "homes": homes,"fragments":fragments,"roads":roads,
            "step": step, "cols": cols, "rows": rows, "heights": heights, "sites": sites
        })
        .to_string()
    }

    /// Applies a persistent Phase 02 world delta (corpse, moved item, broken surface, interactable).
    pub fn world_delta_apply(&mut self, id: &str, delta_json: &str) -> bool {
        let Ok(delta) = serde_json::from_str::<systems::world_p02::WorldDelta>(delta_json) else {
            return false;
        };
        self.0.valley.world_deltas.apply(id, delta)
    }

    /// Uses a tagged interactive object (drawer/switch/door/loot) exactly once through reload.
    pub fn world_delta_use_once(&mut self, id: &str, tag: &str) -> bool {
        use systems::world_p02::InteractableTag;
        let kind = match tag {
            "drawer" => InteractableTag::Drawer,
            "switch" => InteractableTag::Switch,
            "door" => InteractableTag::Door,
            "loot" => InteractableTag::LootSocket,
            _ => return false,
        };
        self.0.valley.world_deltas.use_once(id, kind)
    }

    /// Advances a destructible surface (glass/fence/furniture) and returns the new state name.
    pub fn world_delta_damage_surface(
        &mut self,
        id: &str,
        material: &str,
        high_force: bool,
        opening_w_m: f64,
        opening_h_m: f64,
    ) -> String {
        use systems::world_p02::BreakableMaterial;
        let mat = match material {
            "glass" => BreakableMaterial::Glass,
            "fence" => BreakableMaterial::Fence,
            "furniture" => BreakableMaterial::Furniture,
            _ => return String::new(),
        };
        self.0
            .valley
            .world_deltas
            .damage_surface(id, mat, high_force, opening_w_m, opening_h_m)
            .map(|s| format!("{s:?}"))
            .unwrap_or_default()
    }

    /// Returns the deterministic hash of persisted world deltas (excluding wall-clock/render data).
    pub fn world_delta_hash(&self) -> String {
        self.0.valley.world_deltas.state_hash()
    }

    /// Returns the unified 768-cell (250 m) manifest metadata for streaming art and collision together.
    pub fn world_cell_manifest(&self) -> String {
        let cells = systems::world_p02::build_cell_manifest();
        let max_border_err_m = systems::world_p02::max_cell_border_height_error_m(&cells);
        serde_json::json!({
            "cell_size_m": valley::streaming::SECTOR_SIZE_M,
            "cols": valley::streaming::SECTOR_COLS,
            "rows": valley::streaming::SECTOR_ROWS,
            "max_border_err_m": max_border_err_m,
            "cells": cells,
        })
        .to_string()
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

    /// Loads any mission already registered by `phase1`–`phase10` by ID (e.g. `"M01"`, `"M33"`, `"M40"`).
    pub fn load_registered(code: &str) -> Result<MissionHost, JsValue> {
        let target = crate::registry::MissionId::parse(code)
            .ok_or_else(|| JsValue::from_str("Invalid mission ID"))?;
        let def = crate::phase1::missions()
            .into_iter()
            .chain(crate::phase2::missions())
            .chain(crate::phase3::missions())
            .chain(crate::phase4::missions())
            .chain(crate::phase5::missions())
            .chain(crate::phase6::missions())
            .chain(crate::phase7::missions())
            .chain(crate::phase8::missions())
            .chain(crate::phase9::missions())
            .chain(crate::phase10::missions())
            .find(|m| m.id == target)
            .ok_or_else(|| JsValue::from_str("Mission not yet registered by its phase module"))?;
        let script = match target.phase() {
            4 => crate::phase4::dialogue_script(),
            5 => crate::phase5::dialogue_script(),
            6 => crate::phase6::dialogue_script(),
            7 => crate::phase7::dialogue_script(),
            8 => crate::phase8::dialogue_script(),
            9 => crate::phase9::dialogue_script(),
            10 => crate::phase10::dialogue_script(),
            _ => systems::opening::script(&def),
        };
        Ok(Self(crate::runner::MissionRunner::new(
            def,
            script,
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

//! Phase 7 — The price of current (M25–M28, S23–S24, R07, B06).
//!
//! Covers the dam crest & contrary flag R07 (C4–D1–D2), penstock descent &
//! Bell Carrier / Shadow debuts (D2–D3–H4), foundry repair crews & CREW
//! decision (H4–H2–H3), and casting floor + B06 Apron + coil carbine (H3–H1).

use crate::contracts::{BossContractState, BossPhaseCheckpoint, BossResolution, EnemyKind};
use crate::dialogue::{DeliveryChannel, DialogueLine, DialogueTrigger};
use crate::mission::{
    BeatDef, CheckpointDef, ChoiceDef, ChoiceOptionDef, FailureRecoveryDef, JoinPolicy, MissionDef,
    ObjectiveDef,
};
use crate::registry::{
    BossId, CampaignFlags, DecisionBranch, DecisionFlag, FavorFaction, FragmentId, MissionId,
    SideOutcome, SideStoryId,
};
use crate::systems::travel::Pose;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::sync::OnceLock;

/// Enemies debuting in Phase 7 (`M26`).
pub const PHASE7_ENEMY_DEBUTS: [EnemyKind; 2] = [EnemyKind::BellCarrier, EnemyKind::Shadow];

/// Reach distance (metres) for field interactions, matching Phase 1/4/5/6.
pub const INTERACT_REACH_M: f64 = 1.85;

/// Diagram shown on the second failed attempt of B06 (common boss contract).
pub const B06_TELL_DIAGRAM: &str = "Orange floor reflection (1.7 s sweep) -> lead onto cooling grate -> release coolant curtain (track boot scrape in steam) -> close opposite bay gate or break rivet clusters (260 dmg).";

/// Optional coordinate override for alternate routes.
#[derive(Clone, Debug, Deserialize)]
pub struct AltLocation {
    /// East coordinate (metres).
    pub x: f64,
    /// North coordinate (metres).
    pub z: f64,
    /// Display label when on alternate route.
    pub label: Option<String>,
}

/// One authored field stop inside `phase7-stops.json`.
#[derive(Clone, Debug, Deserialize)]
pub struct RouteStop {
    /// Stable stop ID.
    pub id: String,
    /// East coordinate (metres).
    pub x: f64,
    /// North coordinate (metres).
    pub z: f64,
    /// Primary action prompt.
    pub label: String,
    /// Optional alternate action prompt.
    pub alt: Option<String>,
    /// Optional alternate location.
    pub other: Option<AltLocation>,
    /// Beat ID (`M25A`..`M28D`).
    pub beat: String,
    /// Owning mission number (`25`..`28`).
    pub mission: u8,
    /// Anchor landmark label (`C4`..`H1`).
    pub anchor: String,
    /// Optional fragment collected at this stop (`"R07"`).
    pub fragment: Option<String>,
    /// Optional boss encountered at this stop (`"B06"`).
    pub boss: Option<String>,
    /// Optional decision flag committed at this stop (`"CREW"`).
    pub decision: Option<String>,
    /// Primary spoken cue text.
    pub line: Option<String>,
    /// Alternate spoken cue text.
    #[serde(rename = "altLine")]
    pub alt_line: Option<String>,
    /// True if this stop ends its beat.
    #[serde(default)]
    pub end: bool,
}

/// One authored side-story task inside `phase7-jobs.json`.
#[derive(Clone, Debug, Deserialize)]
pub struct JobTask {
    /// Stable task ID (e.g. `"S23-0"`).
    pub id: String,
    /// East coordinate (metres).
    pub x: f64,
    /// North coordinate (metres).
    pub z: f64,
    /// Prompt label.
    pub label: String,
    /// Optional offer line shown on first task.
    pub offer: Option<String>,
    /// Optional alternate choice label.
    pub alt: Option<String>,
    /// Optional spoken line.
    pub line: Option<String>,
    /// Optional alternate spoken line.
    #[serde(rename = "altLine")]
    pub alt_line: Option<String>,
    /// True if this task completes the side story.
    #[serde(default)]
    pub end: bool,
}

/// One authored Phase 7 side story (`S23`–`S24`).
#[derive(Clone, Debug, Deserialize)]
pub struct SideJobDef {
    /// Canonical code (`"S23"`..`"S24"`).
    pub id: String,
    /// Numeric side-story ID (`23`..`24`).
    #[serde(rename = "sideId")]
    pub side_id: u8,
    /// Title.
    pub title: String,
    /// Giver name.
    pub giver: String,
    /// Faction granting Favor on completion.
    pub faction: String,
    /// Mission after which this job opens.
    #[serde(rename = "opensAfter")]
    pub opens_after: u8,
    /// Main mission that checks this job's outcome.
    #[serde(rename = "targetMission")]
    pub target_mission: u8,
    /// Ordered field tasks.
    pub tasks: Vec<JobTask>,
}

/// Loads all Phase 7 route stops from `phase7-stops.json`.
pub fn stops() -> &'static [RouteStop] {
    static STOPS: OnceLock<Vec<RouteStop>> = OnceLock::new();
    STOPS.get_or_init(|| {
        serde_json::from_str(include_str!("../../phase7-stops.json")).unwrap_or_default()
    })
}

/// Loads all Phase 7 side jobs (`S23`–`S24`) from `phase7-jobs.json`.
pub fn jobs() -> &'static [SideJobDef] {
    static JOBS: OnceLock<Vec<SideJobDef>> = OnceLock::new();
    JOBS.get_or_init(|| {
        serde_json::from_str(include_str!("../../phase7-jobs.json")).unwrap_or_default()
    })
}

/// Persisted Phase 7 field progression state stored inside `CampaignSaveData`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Phase7State {
    /// Index of the next stop in [`stops`].
    pub step: usize,
    /// Per-side-story task index (`S23`..`S24`).
    pub jobs: [usize; 2],
    /// Completed stop IDs.
    pub completed_stops: BTreeSet<String>,
    /// Stop IDs resolved via their alternate option (`Q`).
    pub choices: Vec<String>,
    /// Evidence and tools collected during Phase 7.
    pub inventory: Vec<String>,
    /// True if bypass was sealed via quiet remote gates (`M25C` alt).
    pub bypass_quiet: bool,
    /// True if penstock descent used the inspection basket (`M26B` alt).
    pub basket_used: bool,
    /// True if the Bell Carrier's chime strap was severed (`M26C` alt).
    pub bell_strap_cut: bool,
    /// True if foundry crew crossed via cold conveyor (`M27C` alt).
    pub cold_conveyor_used: bool,
    /// True if CREW selected quiet hand brake (`A`), false if powered switch (`B`).
    pub hand_brake_crew: Option<bool>,
    /// True if coupling dropped and rolled to catch rail (`M28B` alt).
    pub catch_rail_used: bool,
    /// True once S09 crane high cover was checked before M28 staging.
    pub s09_crane_checked: bool,
    /// True once S10 lighting/coat state was checked before M27 staging.
    pub s10_coats_checked: bool,
    /// True once the coil carbine case opens (`M28D`).
    pub coil_carbine_unlocked: bool,
    /// True once Saye's private telephone is revealed (`M28D`).
    pub saye_phone_revealed: bool,
    /// Active/resolved common boss contract state for `B06` (The Apron).
    pub apron: Option<BossContractState>,
    /// M25: Crest travel unlocked.
    #[serde(default)]
    pub crest_travel_unlocked: bool,
    /// M25: Sealed bypass drew sleepers out of the valve hall.
    #[serde(default)]
    pub valve_hall_sleepers_drawn: bool,
    /// M25: Failed wheel broke free and opened lower controls.
    #[serde(default)]
    pub failed_wheel_lower_controls_open: bool,
    /// M26: Temporary railway feed secured.
    #[serde(default)]
    pub temporary_rail_feed_secured: bool,
    /// M26: Falling behind the shadow triggered a short running fight.
    #[serde(default)]
    pub shadow_running_fight_triggered: bool,
    /// M26: Bela requested reserving the clinic's battery if the cable is run.
    #[serde(default)]
    pub bela_clinic_battery_reserved: bool,
    /// M27: Exact S10 outcome checked before staging M27.
    #[serde(default)]
    pub s10_outcome: Option<String>,
    /// M27: Foundry office access granted.
    #[serde(default)]
    pub foundry_office_unlocked: bool,
    /// M27: Panicked worker behind heat shield recovered or signaled safe.
    #[serde(default)]
    pub panicked_worker_heat_shield_saved: bool,
    /// M28: Exact S09 outcome checked before staging M28.
    #[serde(default)]
    pub s09_outcome: Option<String>,
    /// M28: Hot shop unlocked and traversable.
    #[serde(default)]
    pub hot_shop_traversable: bool,
}

impl Phase7State {
    /// Returns true if `stop_id` should use its alternate coordinate.
    pub fn uses_alternate(&self, stop_id: &str) -> bool {
        self.choices.iter().any(|c| c == stop_id)
    }

    /// Creates a practice copy of B06 that yields zero campaign supplies.
    pub fn new_b06_practice() -> Option<BossContractState> {
        let b06 = BossId::new(6)?;
        let mut contract = BossContractState::new(b06, true);
        contract.checkpoint_phase(BossPhaseCheckpoint {
            boss: b06,
            phase: 1,
            objective_state: "orange_reflection_sweep".into(),
            kit_stock: 2,
            remaining_cache: 0,
            tick: 0,
        });
        Some(contract)
    }

    /// Advances the active Phase 7 field stop after checking position and prerequisites.
    ///
    /// Returns `Some(beat_ended)` on success.
    pub fn interact(
        &mut self,
        player: Pose,
        id: &str,
        alt: bool,
        flags: &mut CampaignFlags,
        boss_resolution: Option<BossResolution>,
    ) -> Option<bool> {
        let stop = stops().get(self.step)?;
        if stop.id != id
            || alt && stop.alt.is_none()
            || !(player.x.is_finite() && player.z.is_finite())
        {
            return None;
        }
        let (tx, tz) = if alt || self.uses_alternate(id) {
            if let Some(other) = &stop.other {
                (other.x, other.z)
            } else {
                (stop.x, stop.z)
            }
        } else {
            (stop.x, stop.z)
        };
        if (player.x - tx).hypot(player.z - tz) > INTERACT_REACH_M
            && (player.x - stop.x).hypot(player.z - stop.z) > INTERACT_REACH_M
        {
            return None;
        }
        if alt {
            self.choices.push(id.into());
        }
        self.completed_stops.insert(id.into());
        match id {
            "pressure_flags" => self.inventory.push("Pressure flag count".into()),
            "slack_counterweight" => self.inventory.push("Slack stroke timing".into()),
            "r07_flag" => self.inventory.push("R07".into()),
            "seal_bypass" => {
                self.bypass_quiet = alt;
                self.valve_hall_sleepers_drawn = alt;
                self.failed_wheel_lower_controls_open = !alt;
                self.inventory.push("Sealed bypass".into());
                if !alt {
                    self.inventory.push("Lower controls opened".into());
                }
            }
            "backup_bus_test" => {
                self.crest_travel_unlocked = true;
                self.inventory.push("Crest travel access".into());
            }
            "portable_meter" => self.inventory.push("Portable meter".into()),
            "penstock_descent" => self.basket_used = alt,
            "warehouse_lights" => {
                self.bell_strap_cut = alt;
                if alt {
                    self.inventory.push("Severed chime strap".into());
                } else {
                    self.shadow_running_fight_triggered = true;
                    self.inventory.push("Shadow running fight".into());
                }
            }
            "stolen_winding" => {
                self.temporary_rail_feed_secured = true;
                self.bela_clinic_battery_reserved = true;
                self.inventory.push("Temporary railway feed".into());
                self.inventory
                    .push("Clinic battery reserve requested (Bela)".into());
            }
            "shared_meal" => {
                if let Some(s10) = SideStoryId::new(10) {
                    let outcome = flags.side_outcome(s10);
                    self.s10_outcome = Some(format!("{outcome:?}"));
                    self.s10_coats_checked = matches!(
                        outcome,
                        SideOutcome::ChoiceA | SideOutcome::ChoiceB | SideOutcome::LateTurnIn(_)
                    );
                }
                self.inventory.push("Vik’s soup break".into());
            }
            "timecards_cage" => self.inventory.push("Three punched timecards".into()),
            "furnace_islands" => {
                self.cold_conveyor_used = alt;
                self.panicked_worker_heat_shield_saved = true;
                self.inventory.push(
                    if alt {
                        "Worker recovered at heat shield"
                    } else {
                        "Safe signal sent to heat shield"
                    }
                    .into(),
                );
                self.inventory.push("Rescued foundry crew".into());
            }
            "crew_choice" => {
                self.hand_brake_crew = Some(!alt);
                self.foundry_office_unlocked = true;
                flags.set_decision(
                    DecisionFlag::Crew,
                    if alt {
                        DecisionBranch::B
                    } else {
                        DecisionBranch::A
                    },
                );
                self.inventory.push("Foundry office access".into());
                self.inventory.push(if alt {
                    "Powered switch hardware".into()
                } else {
                    "Manual hand brake handles".into()
                });
            }
            "lock_crane" => {
                if let Some(s09) = SideStoryId::new(9) {
                    let outcome = flags.side_outcome(s09);
                    self.s09_outcome = Some(format!("{outcome:?}"));
                    self.s09_crane_checked = matches!(
                        outcome,
                        SideOutcome::ChoiceA | SideOutcome::ChoiceB | SideOutcome::LateTurnIn(_)
                    );
                }
                self.inventory.push("Chalk-marked rail coupling".into());
            }
            "casting_pit" => self.catch_rail_used = alt,
            "apron_boss" => {
                let res = boss_resolution.unwrap_or(if alt {
                    BossResolution::Defeated
                } else {
                    BossResolution::Contained
                });
                let b06 = BossId::new(6)?;
                let boss = self
                    .apron
                    .get_or_insert_with(|| BossContractState::new(b06, false));
                boss.checkpoint_phase(BossPhaseCheckpoint {
                    boss: b06,
                    phase: 2,
                    objective_state: "first_coolant_curtain".into(),
                    kit_stock: self.inventory.len() as u16,
                    remaining_cache: 1,
                    tick: 0,
                });
                if boss.resolve(res) {
                    self.inventory.push("Rail coupling".into());
                }
            }
            "deliver_coupling" => {
                self.hot_shop_traversable = true;
                self.coil_carbine_unlocked = true;
                self.saye_phone_revealed = true;
                self.inventory.push("Hot shop unlocked".into());
                self.inventory.push("Coil carbine".into());
                self.inventory.push("Saye’s private telephone".into());
            }
            _ => {}
        }
        self.step += 1;
        Some(stop.end)
    }

    /// Resolves one field task for Phase 7 side stories (`S23`–`S24`).
    pub fn job_action(
        &mut self,
        flags: &mut CampaignFlags,
        completed_mission: u8,
        player: Pose,
        task_id: &str,
        alt: bool,
    ) -> bool {
        for (idx, job) in jobs().iter().enumerate() {
            let Some(side) = SideStoryId::new(job.side_id) else {
                continue;
            };
            let Some(step) = self.jobs.get_mut(idx) else {
                continue;
            };
            let Some(task) = job.tasks.get(*step) else {
                continue;
            };
            if task.id != task_id {
                continue;
            }
            if completed_mission < side.opens_after().number()
                || flags.side_outcome(side).is_resolved()
                || !(player.x.is_finite() && player.z.is_finite())
                || (player.x - task.x).hypot(player.z - task.z) > INTERACT_REACH_M
            {
                return false;
            }
            if alt && *step == 0 {
                return flags.record_side_outcome(side, SideOutcome::Deferred);
            }
            if alt && !task.end {
                return false;
            }
            if task.end {
                let outcome = if completed_mission >= side.target_beat_mission().number() {
                    SideOutcome::LateTurnIn(if alt {
                        DecisionBranch::B
                    } else {
                        DecisionBranch::A
                    })
                } else if alt {
                    SideOutcome::ChoiceB
                } else {
                    SideOutcome::ChoiceA
                };
                if !flags.record_side_outcome(side, outcome) {
                    return false;
                }
                let faction = match job.faction.as_str() {
                    "Clinic" => FavorFaction::Clinic,
                    "Dock" => FavorFaction::Dock,
                    "Ridge" => FavorFaction::Ridge,
                    _ => FavorFaction::Rail,
                };
                flags.add_favor(faction, 1);
            }
            *step += 1;
            return true;
        }
        false
    }
}

/// Returns all Phase 7 mission definitions (`M25`–`M28`).
pub fn missions() -> Vec<MissionDef> {
    type MissionSpec = (
        u8,
        &'static str,
        &'static [&'static str],
        [u16; 4],
        &'static str,
    );
    let specs: [MissionSpec; 4] = [
        (
            25,
            "Thin blue line",
            &["C4", "D1", "D2"],
            [15, 15, 20, 10],
            "crest_travel",
        ),
        (
            26,
            "Borrowed current",
            &["D2", "D3", "H4"],
            [10, 15, 20, 10],
            "temporary_rail_feed",
        ),
        (
            27,
            "Work to rule",
            &["H4", "H2", "H3"],
            [15, 15, 20, 15],
            "foundry_office",
        ),
        (
            28,
            "Pouring floor",
            &["H3", "H1"],
            [10, 15, 25, 10],
            "coil_carbine",
        ),
    ];
    let recoveries: [(u8, &str, &str, &str); 4] = [
        (
            25,
            "failed_wheel",
            "M25C_entry",
            "A failed bypass wheel breaks free and opens the lower controls.",
        ),
        (
            26,
            "shadow_ambush",
            "M26C_entry",
            "Falling behind the moving shadow triggers a short running fight.",
        ),
        (
            27,
            "panicked_worker",
            "M27C_entry",
            "A panicked worker waits behind a marked heat shield for recovery or exit signal.",
        ),
        (
            28,
            "dropped_coupling",
            "M28B_entry",
            "A dropped rail coupling rolls to the nearest catch rail.",
        ),
    ];

    specs
        .into_iter()
        .filter_map(|(num, title, route, mins, reward)| {
            let id = MissionId::new(num)?;
            let mut beats = Vec::new();
            let mut checkpoints = Vec::new();
            for (bi, ch) in ['A', 'B', 'C', 'D'].into_iter().enumerate() {
                let beat_id = format!("{}{}", id.code(), ch);
                let matching: Vec<_> = stops().iter().filter(|s| s.beat == beat_id).collect();
                let anchor = matching
                    .first()
                    .map_or(route[0].to_string(), |s| s.anchor.clone());
                let objectives: Vec<_> = matching
                    .iter()
                    .enumerate()
                    .map(|(oi, s)| ObjectiveDef {
                        id: s.id.clone(),
                        fact_class: 100 * u16::from(num) + 10 * bi as u16 + oi as u16,
                        threshold: 1,
                        label: s.label.clone(),
                    })
                    .collect();
                checkpoints.push(CheckpointDef {
                    id: format!("{beat_id}_entry"),
                    beat_id: beat_id.clone(),
                    anchor,
                    preserve_props: true,
                });
                beats.push(BeatDef {
                    id: beat_id,
                    target_minutes: mins[bi],
                    summary: objectives
                        .iter()
                        .map(|o| o.label.as_str())
                        .collect::<Vec<_>>()
                        .join(" · "),
                    objectives,
                    join: JoinPolicy::All,
                });
            }
            let choices = if num == 27 {
                vec![ChoiceDef {
                    id: "CREW".into(),
                    beat_id: "M27D".into(),
                    flag: Some(DecisionFlag::Crew),
                    prompt: "Assign the foundry crew to which rail lock?".into(),
                    options: vec![
                        ChoiceOptionDef {
                            id: "A".into(),
                            label: "Quiet hand brake".into(),
                            branch: Some(DecisionBranch::A),
                            consequence_preview:
                                "No motor noise during B07; work two separate locks.".into(),
                        },
                        ChoiceOptionDef {
                            id: "B".into(),
                            label: "Powered switch".into(),
                            branch: Some(DecisionBranch::B),
                            consequence_preview:
                                "One lever sets both locks; draws a second pair of runners.".into(),
                        },
                    ],
                }]
            } else {
                vec![]
            };
            let failure_recovery = recoveries
                .iter()
                .filter(|(m, _, _, _)| *m == num)
                .map(|(_, trig, fb, desc)| FailureRecoveryDef {
                    trigger_id: (*trig).into(),
                    fallback_target: (*fb).into(),
                    description: (*desc).into(),
                })
                .collect();
            Some(MissionDef {
                id,
                title: title.into(),
                route: route.iter().map(|s| (*s).into()).collect(),
                target_minutes: mins.iter().sum(),
                beats,
                choices,
                checkpoints,
                failure_recovery,
                prerequisites: MissionId::new(num - 1).into_iter().collect(),
                reward_id: Some(reward.into()),
            })
        })
        .collect()
}

fn line(
    id: &str,
    speaker: &str,
    text: &str,
    trigger: DialogueTrigger,
    location: &str,
    acting_note: Option<&str>,
) -> DialogueLine {
    let channel = if speaker.contains("radio")
        || speaker.contains("telephone")
        || speaker.contains("phone")
    {
        DeliveryChannel::Radio
    } else if speaker.contains("PA") || speaker.contains("Tape") {
        DeliveryChannel::Pa
    } else {
        DeliveryChannel::InPerson
    };
    let clean_speaker = speaker.split(',').next().unwrap_or(speaker).trim();
    DialogueLine {
        id: id.into(),
        speaker: clean_speaker.into(),
        channel,
        location: Some(location.into()),
        text: text.into(),
        subtitle: None,
        acting_note: acting_note.map(String::from),
        trigger,
        once_only: true,
    }
}

/// Complete sanitized dialogue script for Phase 7 (`M25`–`M28`, `R07`, `B06`).
pub fn dialogue_script() -> Vec<DialogueLine> {
    let mut out = vec![
        line(
            "M25A_RAFI",
            "Rafi",
            "Count the flags going down.",
            DialogueTrigger::OnBeatStart("M25A".into()),
            "Crest house",
            None,
        ),
        line(
            "M25A_LEV",
            "Lev",
            "What about the one going up?",
            DialogueTrigger::OnBeatStart("M25A".into()),
            "Crest house",
            None,
        ),
        line(
            "M25B_LEV",
            "Lev",
            "I can feel the weight through my teeth.",
            DialogueTrigger::OnBeatStart("M25B".into()),
            "Counterweight hall",
            None,
        ),
        line(
            "M25B_RAFI",
            "Rafi",
            "Can you hold it up for three trips of eight?",
            DialogueTrigger::OnBeatStart("M25B".into()),
            "Counterweight hall",
            None,
        ),
        line(
            "M25C_RAFI",
            "Rafi",
            "Local wheel will wake the next valley. There’s a gate at either end if you’ve got the legs.",
            DialogueTrigger::OnBeatStart("M25C".into()),
            "Counterweight hall",
            None,
        ),
        line(
            "M25D_RAFI",
            "Rafi",
            "One departure. Then you’ll owe the clinic a generator if we run the cable.",
            DialogueTrigger::OnBeatStart("M25D".into()),
            "Counterweight hall",
            None,
        ),
        line(
            "M26A_RAFI",
            "Rafi",
            "Meter comes with you. Don’t trust the pretty lamps.",
            DialogueTrigger::OnBeatStart("M26A".into()),
            "Counterweight hall",
            None,
        ),
        line(
            "M26B_LEV",
            "Lev",
            "Basket’s swaying.",
            DialogueTrigger::OnBeatStart("M26B".into()),
            "Penstock stairs",
            None,
        ),
        line(
            "M26B_RAFI",
            "Rafi",
            "Stairs don’t. Pick your fear.",
            DialogueTrigger::OnBeatStart("M26B".into()),
            "Penstock stairs",
            None,
        ),
        line(
            "M26C_LEV",
            "Lev",
            "Row goes bright and something moves with it.",
            DialogueTrigger::OnBeatStart("M26C".into()),
            "Coil store",
            None,
        ),
        line(
            "M26C_BELA",
            "Bela",
            "Shine across it. Look at the wall.",
            DialogueTrigger::OnBeatStart("M26C".into()),
            "Coil store",
            None,
        ),
        line(
            "M26D_BELA",
            "Bela",
            "I took the winding. That pump was keeping my crew above water.",
            DialogueTrigger::OnBeatStart("M26D".into()),
            "Coil store",
            None,
        ),
        line(
            "M27A_VIK",
            "Vik",
            "Sit. You can argue when you’ve both had soup.",
            DialogueTrigger::OnBeatStart("M27A".into()),
            "Coil store",
            None,
        ),
        line(
            "M27B_BELA",
            "Bela",
            "Three cards still punched in. All three keys in the cage.",
            DialogueTrigger::OnBeatStart("M27B".into()),
            "Paper press",
            None,
        ),
        line(
            "M27C_LEV",
            "Lev",
            "Watch my sleeve. When it goes down, follow.",
            DialogueTrigger::OnBeatStart("M27C".into()),
            "Casting floor",
            None,
        ),
        line(
            "M27D_BO",
            "Bo",
            "Give me a motor and I can work both locks.",
            DialogueTrigger::OnBeatStart("M27D".into()),
            "Casting floor",
            None,
        ),
        line(
            "M27D_BELA",
            "Bela",
            "Give him a handle and they won’t hear us coming.",
            DialogueTrigger::OnBeatStart("M27D".into()),
            "Casting floor",
            None,
        ),
        line(
            "M27D_CREW_A",
            "Lev",
            "Give Bo the handles.",
            DialogueTrigger::OnChoice("A".into()),
            "Casting floor",
            Some("Bo sets two separate locks"),
        ),
        line(
            "M27D_CREW_B",
            "Lev",
            "Join them to the motor.",
            DialogueTrigger::OnChoice("B".into()),
            "Casting floor",
            Some("Bela clears the runner lane"),
        ),
        line(
            "M28A_BELA",
            "Bela",
            "Hook’s still. The coupling’s the one with a chalk cross.",
            DialogueTrigger::OnBeatStart("M28A".into()),
            "Casting floor",
            None,
        ),
        line(
            "M28B_VIK",
            "Vik",
            "Get your head below the rim!",
            DialogueTrigger::OnBeatStart("M28B".into()),
            "Casting floor",
            None,
        ),
        line(
            "M28C_BELA",
            "Bela",
            "Watch the orange on the floor. First shower only slows him.",
            DialogueTrigger::OnBeatStart("M28C".into()),
            "Casting floor",
            None,
        ),
        line(
            "M28D_MIN",
            "Min, radio",
            "Someone’s using your call sign. Two homes at once.",
            DialogueTrigger::OnBeatStart("M28D".into()),
            "Convoy gate",
            None,
        ),
    ];
    if let Some(r07) = FragmentId::new(7) {
        out.insert(
            4,
            line(
                "R07_LEV",
                "Lev",
                "The flag’s going the wrong way. There you are.",
                DialogueTrigger::OnFragment(r07),
                "Counterweight hall",
                None,
            ),
        );
    }
    if let Some(b06) = BossId::new(6) {
        out.insert(
            22,
            line(
                "B06_P1_BELA",
                "Bela",
                "First shower only slows him. Open the other bay!",
                DialogueTrigger::OnBossPhase {
                    boss: b06,
                    phase: 1,
                },
                "Casting floor",
                None,
            ),
        );
    }
    out
}

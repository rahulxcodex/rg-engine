//! Phase 4 — A name on the wall (M13–M16, S09–S14, R04, B03).
//!
//! Covers East Works paper mill (H1–H2), exchange routing (H3–G1–G2),
//! shelter hotel & 49th tag (G2–F1–F2), and the public hearing + B03 Usher (F2–F4).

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

/// Canonical 24 gallery workers (`W01`–`W24`) read by Ana in M16D (and counted at M19 dinner).
pub const WORKER_ROLL: [&str; 24] = [
    "Alma Venn",
    "Daro Kite",
    "Pia Lorn",
    "Ben Orel",
    "Sena Fox",
    "Teo Grant",
    "Lia Voss",
    "Abel Hart",
    "Mira Dane",
    "Ruy Mossel",
    "Ivo Kelm",
    "Sofi Bell",
    "Arlo Kai",
    "Mae Stone",
    "Jules Orr",
    "Nia Oat",
    "Oli March",
    "Tara Wynn",
    "San Birch",
    "Mikel Rain",
    "Bea Frost",
    "Leon Wood",
    "Eve Noon",
    "Ana Orra",
];

/// Enemy debuting in Phase 4 (`M13`).
pub const PHASE4_ENEMY_DEBUT: EnemyKind = EnemyKind::Listener;

/// Reach distance (metres) for field interactions, matching Phase 1.
pub const INTERACT_REACH_M: f64 = 1.85;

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

/// One authored field stop inside `phase4-stops.json`.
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
    /// Beat ID (`M13A`..`M16D`).
    pub beat: String,
    /// Owning mission number (`13`..`16`).
    pub mission: u8,
    /// Anchor landmark label (`H1`..`F4`).
    pub anchor: String,
    /// Optional fragment collected at this stop (`"R04"`).
    pub fragment: Option<String>,
    /// Optional boss encountered at this stop (`"B03"`).
    pub boss: Option<String>,
    /// Optional decision flag committed at this stop (`"NAMES"`).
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

/// One authored side-story task inside `phase4-jobs.json`.
#[derive(Clone, Debug, Deserialize)]
pub struct JobTask {
    /// Stable task ID (e.g. `"S09-0"`).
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

/// One authored Phase 4 side story (`S09`–`S14`).
#[derive(Clone, Debug, Deserialize)]
pub struct SideJobDef {
    /// Canonical code (`"S09"`..`"S14"`).
    pub id: String,
    /// Numeric side-story ID (`9`..`14`).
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

/// Loads all Phase 4 route stops from `phase4-stops.json`.
pub fn stops() -> &'static [RouteStop] {
    static STOPS: OnceLock<Vec<RouteStop>> = OnceLock::new();
    STOPS.get_or_init(|| {
        serde_json::from_str(include_str!("../../phase4-stops.json")).unwrap_or_default()
    })
}

/// Loads all Phase 4 side jobs (`S09`–`S14`) from `phase4-jobs.json`.
pub fn jobs() -> &'static [SideJobDef] {
    static JOBS: OnceLock<Vec<SideJobDef>> = OnceLock::new();
    JOBS.get_or_init(|| {
        serde_json::from_str(include_str!("../../phase4-jobs.json")).unwrap_or_default()
    })
}

/// Boss tell diagram & environmental answer for `B03` (The Usher).
pub const B03_TELL_DIAGRAM: &str = "B03 Usher: cane strike → 1.0 s aisle dash (guide into free-standing rail). Move live mic between stations to clear walkers; trip both stage catches behind the curtain or break 2 rope buckles (100 each).";

/// Persistent runtime field state for Phase 4 (`M13`–`M16`, `S09`–`S14`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Phase4State {
    /// Current stop index inside [`stops`].
    pub step: usize,
    /// Per-job task progress index for `S09`–`S14` (6 jobs).
    pub jobs: [usize; 6],
    /// Alternate route choices taken by stop ID.
    pub choices: Vec<String>,
    /// Collected Phase 4 items/evidence.
    pub inventory: Vec<String>,
    /// True when paper press rollers at H2 are stopped.
    pub press_stopped: bool,
    /// True if Lev placed the bent tray on the lectern in M16D (false if concealed).
    pub tray_shown: bool,
    /// True when the dining room crate was confiscated and receipt proved the point.
    pub confiscation_receipt: bool,
    /// Completed stop IDs for duplicate prevention.
    pub completed_stops: BTreeSet<String>,
    /// Common boss contract state for `B03` (The Usher).
    pub usher: Option<BossContractState>,
    /// True once Ana's 24-worker roll call has been delivered.
    pub roll_call_heard: bool,
    /// M13: Carbon copies evidence system unlocked.
    #[serde(default)]
    pub carbon_copies_unlocked: bool,
    /// M13: Jammed press yielded a readable negative on its pad.
    #[serde(default)]
    pub jammed_press_negative: bool,
    /// M13: Supervisor Bela recognized Ana's countermark.
    #[serde(default)]
    pub bela_countermark_recognized: bool,
    /// M14: Remote routing between discovered PA pairs granted.
    #[serde(default)]
    pub remote_pa_routing_unlocked: bool,
    /// M14: Dropped call resumed from stored exchange spool.
    #[serde(default)]
    pub dropped_call_spool_used: bool,
    /// M14: Lev confirmed Ana is alive.
    #[serde(default)]
    pub ana_confirmed_alive: bool,
    /// M15: S04 outcome checked prior to staging (`ChoiceA` / `ChoiceB` / `LateTurnIn` / `Skipped`).
    #[serde(default)]
    pub s04_check: Option<String>,
    /// M15: Public seat board unlocked.
    #[serde(default)]
    pub public_seat_board_unlocked: bool,
    /// M16: S13 outcome checked prior to staging.
    #[serde(default)]
    pub s13_check: Option<String>,
    /// M16: Preserved witness statements for hearing restart recovery.
    #[serde(default)]
    pub witness_statements: Vec<String>,
    /// M16: Hearing restarted from last witness without losing statements.
    #[serde(default)]
    pub hearing_restarted_from_last_witness: bool,
    /// M16: Crowd response (`handwritten_signs` or `suspicious_silence`).
    #[serde(default)]
    pub crowd_response: Option<String>,
    /// M16: Service rifle unlocked.
    #[serde(default)]
    pub service_rifle_unlocked: bool,
    /// M16: Gallery access plan secured.
    #[serde(default)]
    pub gallery_access_plan_unlocked: bool,
}

impl Phase4State {
    /// Returns true if `stop_id` follows an alternate route committed earlier.
    pub fn uses_alternate(&self, stop_id: &str) -> bool {
        let source = match stop_id {
            "tag_crate" => "min_access",
            _ => return false,
        };
        self.choices.iter().any(|c| c == source)
    }

    /// Initializes the `B03` Usher boss contract (supports practice copies).
    pub fn start_usher(&mut self, is_practice: bool) -> Option<&mut BossContractState> {
        let id = BossId::new(3)?;
        Some(self.usher.insert(BossContractState::new(id, is_practice)))
    }

    /// Records a checkpoint for `B03` before advancing to `phase`.
    pub fn checkpoint_usher(
        &mut self,
        phase: u8,
        objective_state: &str,
        kit_stock: u16,
        cache: u16,
        tick: u64,
    ) {
        if let (Some(id), Some(boss)) = (BossId::new(3), self.usher.as_mut()) {
            boss.checkpoint_phase(BossPhaseCheckpoint {
                boss: id,
                phase,
                objective_state: objective_state.into(),
                kit_stock,
                remaining_cache: cache,
                tick,
            });
        }
    }

    /// Advances the active Phase 4 field stop after checking position and prerequisites.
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
            "lamp_socket" => self.inventory.push("Stamped truck lamp match".into()),
            "press_wheel" => {
                self.press_stopped = !alt;
                if alt {
                    self.jammed_press_negative = true;
                    self.inventory.push("Readable press negative".into());
                }
            }
            "r04_drum" => self.inventory.push("R04".into()),
            "clean_strip" => {
                self.carbon_copies_unlocked = true;
                self.bela_countermark_recognized = true;
                self.inventory.push("Carbon copies".into());
                self.inventory
                    .push("Ana’s countermark recognized by Bela".into());
            }
            "min_access" if alt => self.inventory.push("Min’s umbrella".into()),
            "ana_call" => {
                self.remote_pa_routing_unlocked = true;
                self.ana_confirmed_alive = true;
                if alt {
                    self.dropped_call_spool_used = true;
                    self.inventory.push("Exchange spool resume".into());
                }
                self.inventory.push("Remote PA routing".into());
            }
            "hotel_lobby" => {
                if let Some(s04) = SideStoryId::new(4) {
                    self.s04_check = Some(format!("{:?}", flags.side_outcome(s04)));
                }
            }
            "tag_crate" if alt => {
                self.confiscation_receipt = true;
                self.inventory.push("Confiscation receipt".into());
            }
            "forty_ninth_tag" => {
                self.public_seat_board_unlocked = true;
                self.inventory.push("Public seat board".into());
            }
            "hall_chairs" => {
                if let Some(s13) = SideStoryId::new(13) {
                    self.s13_check = Some(format!("{:?}", flags.side_outcome(s13)));
                }
            }
            "read_manifests" => {
                for stmt in ["Seat manifest (48 residents)", "Transfer receipt (24 workers)"] {
                    if !self.witness_statements.iter().any(|s| s == stmt) {
                        self.witness_statements.push(stmt.into());
                    }
                }
            }
            "usher_boss" => {
                if alt {
                    self.hearing_restarted_from_last_witness = true;
                }
                let res = boss_resolution.unwrap_or(if alt {
                    BossResolution::Defeated
                } else {
                    BossResolution::Contained
                });
                let b03 = BossId::new(3)?;
                let boss = self
                    .usher
                    .get_or_insert_with(|| BossContractState::new(b03, false));
                if boss.resolve(res) {
                    self.inventory.push("Usher cane on memorial chair".into());
                }
            }
            "bent_tray" => self.tray_shown = !alt,
            "names_choice" => {
                self.roll_call_heard = true;
                self.service_rifle_unlocked = true;
                self.gallery_access_plan_unlocked = true;
                self.crowd_response = Some(
                    if alt {
                        "suspicious_silence"
                    } else {
                        "handwritten_signs"
                    }
                    .into(),
                );
                flags.set_decision(
                    DecisionFlag::Names,
                    if alt {
                        DecisionBranch::B
                    } else {
                        DecisionBranch::A
                    },
                );
                self.inventory.push(if alt {
                    "Sealed family envelopes".into()
                } else {
                    "Published station memorial".into()
                });
                self.inventory.push("Service rifle & gallery plan".into());
            }
            _ => {}
        }
        self.step += 1;
        Some(stop.end)
    }

    /// Resolves one field task for Phase 4 side stories (`S09`–`S14`).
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

/// Returns all Phase 4 mission definitions (`M13`–`M16`).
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
            13,
            "Paper mill",
            &["H1", "H2"],
            [10, 15, 15, 10],
            "carbon_copies",
        ),
        (
            14,
            "Call waiting",
            &["H3", "G1", "G2"],
            [15, 15, 20, 15],
            "remote_pa_routing",
        ),
        (
            15,
            "Forty-eight hooks",
            &["G2", "F1", "F2"],
            [10, 15, 20, 10],
            "public_seat_board",
        ),
        (
            16,
            "Public hearing",
            &["F2", "F4"],
            [15, 15, 25, 15],
            "service_rifle_gallery_plan",
        ),
    ];
    let recoveries: [(u8, &str, &str, &str); 4] = [
        (
            13,
            "jammed_press",
            "M13C_entry",
            "A jammed press yields a readable negative on its pad.",
        ),
        (
            14,
            "dropped_call",
            "M14D_entry",
            "A dropped call resumes from a stored exchange spool.",
        ),
        (
            15,
            "dining_room_stopped",
            "M15D_entry",
            "Surrender the crate and receive a signed confiscation receipt proving the same point.",
        ),
        (
            16,
            "hearing_restart",
            "M16C_entry",
            "Restart the hearing from the last witness, preserving every statement.",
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
                let matching: Vec<_> = stops()
                    .iter()
                    .filter(|s| s.beat == beat_id)
                    .collect();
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
            let choices = if num == 16 {
                vec![
                    ChoiceDef {
                        id: "TRAY".into(),
                        beat_id: "M16D".into(),
                        flag: None,
                        prompt: "Show them what your hand does.".into(),
                        options: vec![
                            ChoiceOptionDef {
                                id: "SHOW".into(),
                                label: "Show the bent tray".into(),
                                branch: None,
                                consequence_preview: "Place the dented tray on the lectern; crowd falls still.".into(),
                            },
                            ChoiceOptionDef {
                                id: "CONCEAL".into(),
                                label: "Conceal the tray".into(),
                                branch: None,
                                consequence_preview: "Inez covers it with the roster.".into(),
                            },
                        ],
                    },
                    ChoiceDef {
                        id: "NAMES".into(),
                        beat_id: "M16D".into(),
                        flag: Some(DecisionFlag::Names),
                        prompt: "What happens to the 24 underground names?".into(),
                        options: vec![
                            ChoiceOptionDef {
                                id: "A".into(),
                                label: "Publish the names".into(),
                                branch: Some(DecisionBranch::A),
                                consequence_preview: "Public memorial at F4; crowd asks to escort workers at M36.".into(),
                            },
                            ChoiceOptionDef {
                                id: "B".into(),
                                label: "Seal the names for now".into(),
                                branch: Some(DecisionBranch::B),
                                consequence_preview: "Quiet M36 staging room; hand copies to families at M38.".into(),
                            },
                        ],
                    },
                ]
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

/// Complete Phase 4 dialogue script with acting notes kept off subtitles.
pub fn dialogue_script() -> Vec<DialogueLine> {
    let line = |id: &str,
                speaker: &str,
                text: &str,
                trigger: DialogueTrigger,
                loc: &str,
                note: Option<&str>| DialogueLine {
        id: id.into(),
        speaker: speaker.into(),
        text: text.into(),
        subtitle: None,
        trigger,
        once_only: true,
        channel: DeliveryChannel::InPerson,
        location: Some(loc.into()),
        acting_note: note.map(String::from),
    };
    let mut out = vec![
        line(
            "M13A_BELA",
            "Bela",
            "Most people come here for copper.",
            DialogueTrigger::OnBeatStart("M13A".into()),
            "Convoy gate",
            None,
        ),
        line(
            "M13A_LEV",
            "Lev",
            "I want the truck with one eye.",
            DialogueTrigger::OnBeatStart("M13A".into()),
            "Convoy gate",
            None,
        ),
        line(
            "M13B_BELA",
            "Bela",
            "Follow the bad paper. Somebody ran half the valley through here.",
            DialogueTrigger::OnBeatStart("M13B".into()),
            "Paper press",
            None,
        ),
        line(
            "M13C_LEV",
            "Lev",
            "Bare feet. They stop when the drum stops.",
            DialogueTrigger::OnBeatStart("M13C".into()),
            "Paper press",
            Some("keep voice steady near listeners"),
        ),
        line(
            "M13C_BELA",
            "Bela",
            "Take the wheel outside.",
            DialogueTrigger::OnBeatStart("M13C".into()),
            "Paper press",
            None,
        ),
        line(
            "M13D_BELA",
            "Bela",
            "That stamp takes two hands. Ask who was holding the paper.",
            DialogueTrigger::OnBeatStart("M13D".into()),
            "Paper press",
            None,
        ),
        line(
            "M14A_MIN",
            "Min, radio",
            "Cable at your shoulder. Follow it until you see my umbrella.",
            DialogueTrigger::OnBeatStart("M14A".into()),
            "Casting floor",
            None,
        ),
        line(
            "M14B_MIN",
            "Min",
            "Leave the receiver off the hook and we’ll talk.",
            DialogueTrigger::OnBeatStart("M14B".into()),
            "Exchange lift",
            None,
        ),
        line(
            "M14C_MIN",
            "Min",
            "Mill. Exchange. Ridge. Say them back between rings.",
            DialogueTrigger::OnBeatStart("M14C".into()),
            "Phone bank",
            None,
        ),
        line(
            "M14D_LEV",
            "Lev, telephone",
            "What did Mum keep in the sugar tin?",
            DialogueTrigger::OnBeatStart("M14D".into()),
            "Phone bank",
            None,
        ),
        line(
            "M14D_ANA",
            "Ana, telephone",
            "Rent. You got us evicted looking for sweets.",
            DialogueTrigger::OnBeatStart("M14D".into()),
            "Phone bank",
            Some("Min turns chair away"),
        ),
        line(
            "M14D_ANA2",
            "Ana, telephone",
            "Your birthday is on the wrong day again.",
            DialogueTrigger::OnBeatStart("M14D".into()),
            "Phone bank",
            Some("childhood check phrase"),
        ),
        line(
            "M15A_SAYE",
            "Saye",
            "You’re dripping on someone’s bedroom.",
            DialogueTrigger::OnBeatStart("M15A".into()),
            "Shelter hotel",
            None,
        ),
        line(
            "M15B_PAVEL",
            "Pavel",
            "Check his hook.",
            DialogueTrigger::OnBeatStart("M15B".into()),
            "Shelter hotel",
            None,
        ),
        line(
            "M15D_SAYE",
            "Saye",
            "Take it down before somebody believes it.",
            DialogueTrigger::OnBeatStart("M15D".into()),
            "Registry",
            None,
        ),
        line(
            "M16A_SAL",
            "Sal",
            "Face the chairs across the aisle. Leave the back one for the clerk.",
            DialogueTrigger::OnBeatStart("M16A".into()),
            "Hearing hall",
            None,
        ),
        line(
            "M16B_LEV",
            "Lev",
            "Twenty-four registered underground. Read the dates.",
            DialogueTrigger::OnBeatStart("M16B".into()),
            "Hearing hall",
            None,
        ),
        line(
            "M16D_ANA_OPEN",
            "Ana, PA",
            "I’m reading them once. If I get a name wrong, the owner will correct me.",
            DialogueTrigger::OnBeatStart("M16D".into()),
            "Hearing hall",
            None,
        ),
        line(
            "M16D_ROLL_1",
            "Ana, PA",
            "Alma Venn. Daro Kite. Pia Lorn. Ben Orel. Sena Fox. Teo Grant. Lia Voss. Abel Hart. Eight.",
            DialogueTrigger::OnBeatStart("M16D".into()),
            "Hearing hall",
            Some("cut to empty hooks"),
        ),
        line(
            "M16D_ROLL_2",
            "Ana, PA",
            "Mira Dane. Ruy Mossel. Ivo Kelm.",
            DialogueTrigger::OnBeatStart("M16D".into()),
            "Hearing hall",
            None,
        ),
        line(
            "M16D_IVO",
            "Ivo, faintly",
            "Ee-vo.",
            DialogueTrigger::OnBeatStart("M16D".into()),
            "Hearing hall",
            Some("worker in red cap corrects vowel"),
        ),
        line(
            "M16D_ROLL_2B",
            "Ana, PA",
            "Ee-vo Kelm. Sofi Bell. Arlo Kai. Mae Stone. Jules Orr. Nia Oat. Sixteen.",
            DialogueTrigger::OnBeatStart("M16D".into()),
            "Hearing hall",
            None,
        ),
        line(
            "M16D_ROLL_3",
            "Ana, PA",
            "Oli March. Tara Wynn. San Birch. Mikel Rain. Bea Frost. Leon Wood. Eve Noon. Ana Orra. Twenty-four. I’m here too.",
            DialogueTrigger::OnBeatStart("M16D".into()),
            "Hearing hall",
            None,
        ),
        line(
            "M16D_PUBLISH",
            "Lev",
            "Write them where the station can see.",
            DialogueTrigger::OnChoice("A".into()),
            "Hearing hall",
            Some("Sal pins the strip"),
        ),
        line(
            "M16D_SEAL",
            "Lev",
            "Copies to the families first.",
            DialogueTrigger::OnChoice("B".into()),
            "Hearing hall",
            Some("Sal hands out envelopes"),
        ),
    ];
    if let Some(r04) = FragmentId::new(4) {
        out.insert(
            5,
            line(
                "R04_LEV",
                "Lev",
                "The paper’s clean. The dent goes through every sheet.",
                DialogueTrigger::OnFragment(r04),
                "Paper press",
                None,
            ),
        );
    }
    if let Some(b03) = BossId::new(3) {
        out.insert(
            18,
            line(
                "B03_P1_SAL",
                "Sal",
                "Loop’s feeding back through the stalls!",
                DialogueTrigger::OnBossPhase {
                    boss: b03,
                    phase: 1,
                },
                "Hearing hall",
                None,
            ),
        );
    }
    out
}

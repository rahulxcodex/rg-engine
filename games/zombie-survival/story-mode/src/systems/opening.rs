//! On-foot objectives and side stories from West Road through Reed Port.
use super::travel::Pose;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Opening {
    pub step: usize,
    #[serde(default, deserialize_with = "read_jobs")]
    pub jobs: [usize; 8],
    pub choices: Vec<String>,
    pub inventory: Vec<String>,
    pub stranded: bool,
    pub dispatch_seen: bool,
    pub encounter: Option<serde_json::Value>,
    #[serde(default)]
    pub horn_crowd_pos: Option<[f64; 2]>,
    #[serde(default)]
    pub repair_lesson_heard: bool,
    #[serde(default)]
    pub first_tap_answered: bool,
    #[serde(default)]
    pub lever_positions: std::collections::BTreeMap<String, bool>,
    #[serde(default)]
    pub engine_room_recovery: bool,
    #[serde(default)]
    pub s07_checked: Option<String>,
}

#[derive(Deserialize)]
struct Location {
    x: f64,
    z: f64,
}
#[derive(Deserialize)]
pub struct Stop {
    pub id: String,
    pub label: String,
    line: Option<String>,
    x: f64,
    z: f64,
    alt: Option<String>,
    #[serde(alias = "via")]
    pharmacy: Option<Location>,
    #[serde(default)]
    grant: Vec<String>,
    other: Option<Location>,
    copy: Option<Location>,
    #[serde(default)]
    pub end: bool,
}

// Schema 2 journals written before Rail End have just four job cursors.
fn read_jobs<'de, D: serde::Deserializer<'de>>(d: D) -> Result<[usize; 8], D::Error> {
    let old = Vec::<usize>::deserialize(d)?;
    if !matches!(old.len(), 4 | 8) {
        return Err(serde::de::Error::custom("invalid side story count"));
    }
    let mut jobs = [0; 8];
    jobs[..old.len()].copy_from_slice(&old);
    Ok(jobs)
}

pub fn stops() -> &'static [Stop] {
    static STOPS: std::sync::OnceLock<Vec<Stop>> = std::sync::OnceLock::new();
    STOPS.get_or_init(|| {
        serde_json::from_str(include_str!("../../opening.json")).unwrap_or_default()
    })
}

pub fn route() -> &'static [Stop] {
    static ALL: std::sync::OnceLock<Vec<Stop>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        load_parts([
            include_str!("../../opening.json"),
            crate::phase2::ROUTE,
            crate::phase3::ROUTE,
        ])
    })
}

fn load_parts<T: serde::de::DeserializeOwned>(parts: [&str; 3]) -> Vec<T> {
    let mut all = vec![];
    for json in parts {
        let Ok(mut part) = serde_json::from_str::<Vec<T>>(json) else {
            return vec![];
        };
        all.append(&mut part);
    }
    all
}

#[derive(Deserialize)]
pub struct Job {
    pub tasks: Vec<Stop>,
}

pub fn jobs() -> &'static [Job] {
    static JOBS: std::sync::OnceLock<Vec<Job>> = std::sync::OnceLock::new();
    JOBS.get_or_init(|| {
        load_parts([
            include_str!("../../phase1-jobs.json"),
            crate::phase2::JOBS,
            crate::phase3::JOBS,
        ])
    })
}

impl Opening {
    pub fn alternate(&self, id: &str) -> bool {
        let source = match id {
            "ledger" => "freezer",
            "fuse" => "crossing",
            "key" => "power",
            _ => return false,
        };
        self.choices.iter().any(|c| c == source)
    }

    pub fn interact(&mut self, p: Pose, id: &str, alt: bool, failed: bool) -> Option<bool> {
        let stop = route().get(self.step)?;
        let (x, z) = match (&stop.pharmacy, alt) {
            (Some(q), true) => (q.x, q.z),
            _ if self.alternate(id) => {
                let q = stop.other.as_ref()?;
                (q.x, q.z)
            }
            _ => (stop.x, stop.z),
        };
        let at_copy = !alt
            && stop
                .copy
                .as_ref()
                .is_some_and(|q| (p.x - q.x).hypot(p.z - q.z) <= 1.85);
        if !self.dispatch_seen
            || stop.id != id
            || alt && (stop.alt.is_none() || id == "band")
            || !(p.x.is_finite() && p.z.is_finite())
            || (!at_copy && (p.x - x).hypot(p.z - z) > 1.85)
        {
            return None;
        }
        if alt {
            self.choices.push(id.into());
        }
        self.inventory.extend(stop.grant.iter().cloned());
        if id == "courier" && failed && !alt {
            self.inventory.push("Dropped route punch".into());
        }
        if id == "horn" || (id == "car" && !alt) {
            self.horn_crowd_pos = Some([x, z]);
        }
        let ledger_via_till = id == "ledger" && self.alternate("ledger");
        match id {
            "pack" => self.inventory.extend(["Pack".into(), "Badge".into()]),
            "case" => self.inventory.push("Medical case".into()),
            "slide" => self.inventory.retain(|i| i != "Medical case"),
            "shutter" if !alt => self.inventory.push("Chalk map".into()),
            "band" => self.inventory.push("Knock".into()),
            "badge" => self
                .inventory
                .extend(["Pocket receiver".into(), "Dry cot".into()]),
            "west" => self.inventory.push("West plate".into()),
            "garden" => self.stranded = alt || failed,
            "east" => self.inventory.push("East plate".into()),
            "attic" => self.stranded = false,
            "freezer" if alt => {
                if !self.inventory.iter().any(|i| i == "Shutter cover") {
                    self.inventory.push("Shutter cover".into());
                }
            }
            "ledger" => {
                if ledger_via_till {
                    self.inventory
                        .extend(["Cool room exit".into(), "Ledger from till".into()]);
                }
                self.inventory.push("Ration ledger".into());
            }
            "meal" => self
                .inventory
                .extend(["Communal pantry".into(), "Field cooking".into()]),
            "crossing" if alt => self.inventory.push("Laundry drop recovery".into()),
            "key" => self.inventory.push("Workshop key".into()),
            "loop" => {
                self.repair_lesson_heard = true;
                self.inventory.extend([
                    "Repair lesson (radio)".into(),
                    "Two-channel patch lead".into(),
                ]);
            }
            "pipe" if alt => self.inventory.push("Ticket office ladder".into()),
            "token" => {
                self.first_tap_answered = true;
                self.inventory.push("First tap answered".into());
            }
            "coach" if alt => self.inventory.push("North loop tug".into()),
            "racks" => self.inventory.push("Empty car sockets evidence".into()),
            "call" => self.inventory.push(
                if alt {
                    "Seat refused (dial tone)"
                } else {
                    "Seat refused (Lev)"
                }
                .into(),
            ),
            "points" | "lever" => {
                self.lever_positions.insert(id.into(), alt);
            }
            "dial" if alt => self.inventory.push("Broken float read from stairs".into()),
            "section2" if alt => self.inventory.push("Inspection walkway used".into()),
            _ => {}
        }
        if id == "tin1" && alt {
            self.step += 3;
            return Some(true);
        }
        self.step += if id == "east" && !self.stranded { 2 } else { 1 };
        Some(stop.end)
    }
}

/// Resolve in the field only. The caller supplies the last committed mission.
pub fn job_action(
    opening: &mut Opening,
    flags: &mut crate::registry::CampaignFlags,
    completed: u8,
    player: Pose,
    id: &str,
    alt: bool,
) -> bool {
    use crate::registry::{DecisionBranch, FavorFaction, SideOutcome, SideStoryId};
    for (index, job) in jobs().iter().enumerate() {
        let Some(side) = SideStoryId::new((index + 1) as u8) else {
            continue;
        };
        let Some(step) = opening.jobs.get_mut(index) else {
            continue;
        };
        let Some(task) = job.tasks.get(*step) else {
            continue;
        };
        if task.id != id {
            continue;
        }
        if completed < side.opens_after().number()
            || flags.side_outcome(side).is_resolved()
            || !player.x.is_finite()
            || !player.z.is_finite()
            || (player.x - task.x).hypot(player.z - task.z) > 1.85
        {
            return false;
        }
        if alt && *step == 0 {
            return flags.record_side_outcome(side, SideOutcome::Deferred);
        }
        if alt && !task.end && task.alt.is_none() {
            return false;
        }
        if task.end {
            let outcome = if completed >= side.target_beat_mission().number() {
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
            flags.add_favor(
                if index < 2 {
                    FavorFaction::Clinic
                } else if index >= 6 {
                    FavorFaction::Dock
                } else {
                    FavorFaction::Rail
                },
                1,
            );
        }
        if task.id == "S08-5" {
            if !opening.inventory.iter().any(|i| i == "Wax witness seal") {
                opening.inventory.push("Wax witness seal".into());
            }
            if alt && !opening.choices.iter().any(|c| c == id) {
                opening.choices.push(id.into());
            }
        }
        if task.end {
            let prop = match (side.number(), alt) {
                (1, false) => "Last medicine jar (Inez patient)",
                (1, true) => "Last medicine jar (volunteer treated)",
                (2, false) => "Loft key (roof crossing)",
                (2, true) => "Loft key (garden cleared)",
                (3, false) => "Date-wheel tins (shared early)",
                (3, true) => "Date-wheel tins (porters)",
                (4, false) => "Census sheet (posted)",
                (4, true) => "Laundry key (Pavel vouch)",
                (5, false) => "Certified brake (cable cradle)",
                (5, true) => "Certified brake (test train)",
                (6, false) => "Signal flags (high)",
                (6, true) => "Signal flags (low)",
                (7, false) => "Eel net (pontoon barrier)",
                (7, true) => "Eel net (rescue lines)",
                (8, false) => "Witness chain (Yara countersigned)",
                (8, true) => "Dock ribbon (ferry night crew)",
                _ => "",
            };
            if !prop.is_empty() && !opening.inventory.iter().any(|i| i == prop) {
                opening.inventory.push(prop.into());
            }
            let choice_key = format!("{}:{}", side.code(), if alt { "B" } else { "A" });
            if !opening.choices.iter().any(|c| c == &choice_key) {
                opening.choices.push(choice_key);
            }
        }
        *step += 1;
        return true;
    }
    false
}

// Keep the runner and the on-foot journal on the same objective IDs and beat boundaries.
type MissionSpec<'a> = (
    u8,
    &'a str,
    &'a [&'a str],
    [u16; 4],
    &'a str,
    &'a str,
    &'a str,
    &'a str,
);
pub(crate) fn phase_missions(
    stops: &[Stop],
    specs: &[MissionSpec<'_>],
) -> Vec<crate::mission::MissionDef> {
    use crate::{
        mission::{BeatDef, CheckpointDef, FailureRecoveryDef, MissionDef, ObjectiveDef},
        registry::MissionId,
    };
    let mut route = stops.split_inclusive(|s| s.end);
    let mut result = vec![];
    for &(number, title, anchors, minutes, reward, trigger, target, description) in specs {
        let Some(id) = MissionId::new(number) else {
            return vec![];
        };
        let mut beats = vec![];
        let mut checkpoints = vec![];
        for (i, target_minutes) in minutes.into_iter().enumerate() {
            let Some(group) = route.next() else {
                return vec![];
            };
            let key = format!("{}{}", id.code(), ['A', 'B', 'C', 'D'][i]);
            let objectives = group
                .iter()
                .enumerate()
                .map(|(j, s)| ObjectiveDef {
                    id: s.id.clone(),
                    label: s.label.clone(),
                    threshold: 1,
                    fact_class: 100 * u16::from(number) + (10 * i + j) as u16,
                })
                .collect();
            checkpoints.push(CheckpointDef {
                id: format!("{key}_entry"),
                beat_id: key.clone(),
                anchor: anchors[(i * (anchors.len() - 1) + 1) / 3].into(),
                preserve_props: true,
            });
            beats.push(BeatDef {
                id: key,
                target_minutes,
                objectives,
                join: Default::default(),
                summary: group
                    .iter()
                    .map(|s| s.label.as_str())
                    .collect::<Vec<_>>()
                    .join(" · "),
            });
        }
        result.push(MissionDef {
            id,
            title: title.into(),
            route: anchors.iter().map(|s| s.to_string()).collect(),
            target_minutes: minutes.iter().sum(),
            beats,
            choices: vec![],
            checkpoints,
            prerequisites: MissionId::new(number - 1).into_iter().collect(),
            reward_id: Some(reward.into()),
            failure_recovery: vec![FailureRecoveryDef {
                trigger_id: trigger.into(),
                fallback_target: target.into(),
                description: description.into(),
            }],
        });
    }
    result
}

/// The headless host plays the default route. The field selects branch-specific cues at interaction.
pub fn script(mission: &crate::mission::MissionDef) -> Vec<crate::dialogue::DialogueLine> {
    use crate::dialogue::{DeliveryChannel, DialogueLine, DialogueTrigger};
    let mut script = vec![];
    for beat in &mission.beats {
        for objective in &beat.objectives {
            let Some(lines) = route()
                .iter()
                .find(|s| s.id == objective.id)
                .and_then(|s| s.line.as_deref())
            else {
                continue;
            };
            for (i, line) in lines.lines().enumerate() {
                let Some((speaker, text)) = line.split_once(" · ") else {
                    continue;
                };
                script.push(DialogueLine {
                    id: format!("{}-{}-{i}", beat.id, objective.id),
                    speaker: speaker.into(),
                    text: text.into(),
                    subtitle: None,
                    trigger: DialogueTrigger::OnBeatStart(beat.id.clone()),
                    once_only: true,
                    channel: if objective.id == "call" {
                        DeliveryChannel::Telephone
                    } else {
                        DeliveryChannel::InPerson
                    },
                    location: None,
                    acting_note: None,
                });
            }
        }
    }
    script
}

//! On-foot interactions on the continuous West Road to Line Cottages route.
use super::travel::Pose;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Opening {
    pub step: usize,
    #[serde(default)]
    pub jobs: [usize; 4],
    pub choices: Vec<String>,
    pub inventory: Vec<String>,
    pub stranded: bool,
    pub dispatch_seen: bool,
    pub encounter: Option<serde_json::Value>,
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
    x: f64,
    z: f64,
    alt: Option<String>,
    pharmacy: Option<Location>,
    other: Option<Location>,
    copy: Option<Location>,
    #[serde(default)]
    pub end: bool,
}

pub fn stops() -> &'static [Stop] {
    static STOPS: std::sync::OnceLock<Vec<Stop>> = std::sync::OnceLock::new();
    STOPS.get_or_init(|| {
        serde_json::from_str(include_str!("../../opening.json")).unwrap_or_default()
    })
}

#[derive(Deserialize)]
pub struct Job {
    pub tasks: Vec<Stop>,
}

pub fn jobs() -> &'static [Job] {
    static JOBS: std::sync::OnceLock<Vec<Job>> = std::sync::OnceLock::new();
    JOBS.get_or_init(|| {
        serde_json::from_str(include_str!("../../phase1-jobs.json")).unwrap_or_default()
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
        let stop = stops().get(self.step)?;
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
            "ledger" => self.inventory.push("Ration ledger".into()),
            "meal" => self
                .inventory
                .extend(["Communal pantry".into(), "Field cooking".into()]),
            "key" => self.inventory.push("Workshop key".into()),
            "loop" => self.inventory.push("Two-channel patch lead".into()),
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
        if alt && !task.end {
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
                } else {
                    FavorFaction::Rail
                },
                1,
            );
        }
        *step += 1;
        return true;
    }
    false
}

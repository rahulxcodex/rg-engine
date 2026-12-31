//! On-foot interactions on the continuous West Road to Line Cottages route.
use super::travel::Pose;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Opening {
    pub step: usize,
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

impl Opening {
    pub fn interact(&mut self, p: Pose, id: &str, alt: bool, failed: bool) -> Option<bool> {
        let stop = stops().get(self.step)?;
        let (x, z) = match (&stop.pharmacy, alt) {
            (Some(q), true) => (q.x, q.z),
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
            "loop" => self.inventory.push("Two-channel patch lead".into()),
            _ => {}
        }
        self.step += if id == "east" && !self.stranded { 2 } else { 1 };
        Some(stop.end)
    }
}

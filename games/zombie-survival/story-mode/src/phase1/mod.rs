//! A voice outside the clinic. The browser and mission runner share objective IDs.
use crate::mission::{BeatDef, CheckpointDef, MissionDef, ObjectiveDef};
use crate::registry::MissionId;
use crate::systems::opening::stops;

pub fn missions() -> Vec<MissionDef> {
    let mut route = stops().split_inclusive(|s| s.end);
    let mut missions = Vec::new();
    for (number, title, anchors, minutes, reward) in [
        (
            1,
            "Take a number",
            ["I1", "I2"],
            [10, 10, 15, 10],
            "receiver",
        ),
        (2, "Dead air", ["I2", "I4"], [10, 15, 20, 10], "patch_lead"),
    ] {
        let Some(id) = MissionId::new(number) else {
            continue;
        };
        let mut beats = Vec::new();
        let mut checkpoints = Vec::new();
        for (i, group) in route.by_ref().take(4).enumerate() {
            let beat_id = format!("{}{}", id.code(), ['A', 'B', 'C', 'D'][i]);
            let objectives: Vec<_> = group
                .iter()
                .filter(|s| s.id != "attic")
                .enumerate()
                .map(|(j, s)| ObjectiveDef {
                    id: s.id.clone(),
                    fact_class: 100 * number as u16 + 10 * i as u16 + j as u16,
                    threshold: 1,
                    label: s.label.clone(),
                })
                .collect();
            checkpoints.push(CheckpointDef {
                id: format!("{beat_id}_entry"),
                beat_id: beat_id.clone(),
                anchor: anchors[i / 2].into(),
                preserve_props: true,
            });
            beats.push(BeatDef {
                id: beat_id,
                target_minutes: minutes[i],
                summary: objectives
                    .iter()
                    .map(|o| o.label.as_str())
                    .collect::<Vec<_>>()
                    .join(" · "),
                objectives,
                join: Default::default(),
            });
        }
        missions.push(MissionDef {
            id,
            title: title.into(),
            route: anchors.map(String::from).to_vec(),
            target_minutes: minutes.iter().sum(),
            beats,
            choices: vec![],
            checkpoints,
            failure_recovery: vec![],
            prerequisites: MissionId::new(number - 1).into_iter().collect(),
            reward_id: Some(reward.into()),
        });
    }
    missions
}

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
            vec!["I1", "I2"],
            [10, 10, 15, 10],
            "receiver",
        ),
        (
            2,
            "Dead air",
            vec!["I2", "I4"],
            [10, 15, 20, 10],
            "patch_lead",
        ),
        (
            3,
            "Someone else’s dinner",
            vec!["J1", "J3"],
            [15, 15, 20, 10],
            "field_cooking",
        ),
        (
            4,
            "Half a street of light",
            vec!["J3", "J4", "I3"],
            [10, 20, 20, 15],
            "workshop_key",
        ),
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
                anchor: anchors[(i * (anchors.len() - 1) + 1) / 3].into(),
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
            route: anchors.into_iter().map(String::from).collect(),
            target_minutes: minutes.iter().sum(),
            beats,
            choices: if number == 4 {
                use crate::mission::{ChoiceDef, ChoiceOptionDef};
                use crate::registry::{DecisionBranch, DecisionFlag};
                vec![ChoiceDef {
                    id: "POWER".into(),
                    beat_id: "M04D".into(),
                    flag: Some(DecisionFlag::Power),
                    prompt: "Which feed stays live?".into(),
                    options: [
                        (
                            "A",
                            "Clinic lights",
                            "Lit shutter path and free medkit per act",
                            DecisionBranch::A,
                        ),
                        (
                            "B",
                            "Market refrigeration",
                            "Ration cache and quiet refrigerator cover",
                            DecisionBranch::B,
                        ),
                    ]
                    .into_iter()
                    .map(|(id, label, preview, branch)| ChoiceOptionDef {
                        id: id.into(),
                        label: label.into(),
                        branch: Some(branch),
                        consequence_preview: preview.into(),
                    })
                    .collect(),
                }]
            } else {
                vec![]
            },
            checkpoints,
            failure_recovery: vec![],
            prerequisites: MissionId::new(number - 1).into_iter().collect(),
            reward_id: Some(reward.into()),
        });
    }
    missions
}

use second_bell::{
    phase1,
    systems::{
        opening::{Opening, stops},
        travel::Pose,
    },
};
#[test]
fn verify_both_routes_and_replay_every_join() {
    let definitions = phase1::missions();
    assert_eq!(definitions.len(), 4);
    for def in &definitions {
        assert!(def.validate().is_ok());
        assert_eq!(def.beats.len(), 4);
        assert_eq!(
            def.beats.iter().map(|b| b.target_minutes).sum::<u16>(),
            def.target_minutes
        );
    }
    assert_eq!(definitions[1].prerequisites, [definitions[0].id]);
    for failed in [false, true] {
        let mut progress = Opening::default();
        let mut ends = 0;
        let stops: serde_json::Value =
            serde_json::from_str(include_str!("../opening.json")).unwrap();
        let mut recovered = false;
        while progress.step < stops.as_array().unwrap().len() {
            let q = &stops[progress.step];
            let p = Pose {
                x: q["x"].as_f64().unwrap(),
                z: q["z"].as_f64().unwrap(),
                yaw: 0.,
            };
            let id = q["id"].as_str().unwrap();
            assert_eq!(progress.interact(p, "unknown", false, false), None);
            assert_eq!(
                progress.interact(Pose { x: p.x + 1.9, ..p }, id, false, false),
                None
            );
            if progress.step == 0 {
                assert_eq!(progress.interact(p, id, false, false), None);
                progress.dispatch_seen = true;
            }
            if id == "attic" {
                assert!(progress.stranded);
                recovered = true;
            }
            if progress.interact(p, id, false, failed).unwrap() {
                ends += 1;
            }
            assert_eq!(progress.interact(p, id, false, false), None);
            progress = serde_json::from_slice(&serde_json::to_vec(&progress).unwrap()).unwrap();
        }
        assert_eq!(ends, 16);
        assert_eq!(recovered, failed);
        assert!(!progress.stranded);
        for item in ["Knock", "Pocket receiver", "Two-channel patch lead"] {
            assert_eq!(progress.inventory.iter().filter(|s| *s == item).count(), 1);
        }
    }
    assert_eq!(stops().len(), 41);
}

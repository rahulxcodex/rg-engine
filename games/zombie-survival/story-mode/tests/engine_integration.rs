use glam::Vec3;
use rg_core::{ActionInstanceId, ActionOrigin, EntityId, SeatId};
use rg_equipment::attack::ThrowableKind;
use rg_equipment::catalog::reference_catalog;
use second_bell::engine_bridge::*;
use second_bell::weapons::{REQUIRED_WEAPON_SOCKETS, find_weapon};

fn dummy_action(ordinal: u32) -> ActionInstanceId {
    ActionInstanceId {
        epoch: 1,
        actor: EntityId::new(1, 1),
        actor_gen: 1,
        origin: ActionOrigin::Command {
            seat: SeatId(0),
            seq: ordinal,
        },
        ordinal,
    }
}

#[test]
fn all_12_story_weapons_validate_in_rg_equipment_without_touching_reference_catalog() {
    let base_count = reference_catalog().len();
    let story_defs = validated_story_catalog().expect("story catalog must validate");
    assert_eq!(story_defs.len(), 12);
    // Five-wave / endless reference catalog remains completely isolated
    assert_eq!(reference_catalog().len(), base_count);

    let rain = story_defs.iter().find(|d| d.id == "rainline_r18").unwrap();
    assert_eq!(rain.mag_capacity, 18);
    assert_eq!(rain.hearing_range_m, 82.0);
    assert_eq!(rain.damage_at_distance(38.0), 32.0);
}

#[test]
fn all_6_blender_exported_glbs_parse_through_rg_assets() {
    let glb_dir = "../blender/exports/second_bell_phase1";
    for fname in [
        "ic61_tram_clerk_t6.glb",
        "ic62_rainline_r18.glb",
        "ic63_kiln_bell_k4.glb",
        "ic64_snowglass_s3.glb",
        "ic65_ferryman_f2.glb",
        "resonance_ceramic_reader.glb",
    ] {
        let path = format!("{glb_dir}/{fname}");
        let raw = std::fs::read(&path).unwrap_or_else(|e| panic!("failed reading {path}: {e}"));
        let summary =
            load_phase1_glb(&raw).unwrap_or_else(|e| panic!("parse_glb failed for {fname}: {e}"));
        assert_eq!(summary.version, 2);
        assert!(summary.has_bin_chunk, "{fname} missing BIN chunk");
        assert!(summary.mesh_count >= 1, "{fname} has no meshes");
        assert!(summary.material_count >= 1, "{fname} has no materials");

        if fname.starts_with("ic") {
            assert!(summary.animation_count >= 1, "{fname} missing animations");
            let glb = rg_assets::importers::parse_glb(&raw).unwrap();
            let json: serde_json::Value = serde_json::from_slice(&glb.json_chunk).unwrap();
            let nodes = json["nodes"].as_array().unwrap();
            let root = nodes.iter().position(|n| n["name"] == "root").unwrap();
            let body = nodes
                .iter()
                .position(|n| n["name"].as_str().is_some_and(|s| s.ends_with("_Body")))
                .unwrap();
            assert!(
                nodes[root]["children"]
                    .as_array()
                    .unwrap()
                    .contains(&body.into()),
                "{fname} body detached from recoil"
            );
            let fire = json["animations"]
                .as_array()
                .unwrap()
                .iter()
                .find(|clip| {
                    clip["name"]
                        .as_str()
                        .is_some_and(|name| name.ends_with("_fire"))
                })
                .unwrap();
            assert!(
                fire["channels"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|ch| ch["target"]["node"] == root),
                "{fname} fire does not animate root"
            );
            for req in REQUIRED_WEAPON_SOCKETS {
                assert!(
                    summary.node_names.iter().any(|n| n == req),
                    "{fname} missing socket node '{req}', found {:?}",
                    summary.node_names
                );
            }
        }
    }
}

#[test]
fn story_weapon_rig_drives_rg_animation_markers_and_rg_equipment_state() {
    let rain_def = find_weapon("rainline_r18").unwrap();
    let mut rig = StoryWeaponRig::new(rain_def, 1);
    let action = dummy_action(7);

    // Start empty mag with reserve
    rig.instance.magazine = 0;
    rig.instance.reserve = 36;
    assert!(rig.instance.begin_reload(&rig.def, 0));

    // Advance across release (18) and seat (61) once each, zero duplicates
    let fired = rig.advance_reload_markers(action, Some(0), 65, false);
    let ids: Vec<u32> = fired.iter().map(|k| k.marker_id).collect();
    assert_eq!(ids, vec![MARKER_RELEASE, MARKER_SEAT]);

    // Step engine weapon state machine past seat tick (61) -> rounds commit
    rig.instance.tick(&rig.def, 61, false, false, false);
    assert_eq!((rig.instance.magazine, rig.instance.reserve), (18, 18));

    // Silent restore never replays already-crossed markers
    let replayed = rig.advance_reload_markers(action, Some(65), 84, true);
    assert!(replayed.is_empty());
}

#[test]
fn deterministic_pellets_throwable_fuse_and_trajectory_use_rg_equipment() {
    let actor = EntityId::new(1, 2);
    let s8 = find_weapon("s8_breacher").unwrap();
    let kiln = find_weapon("kiln_bell_k4").unwrap();

    let s8_a = sample_weapon_pellets(s8, Vec3::NEG_Z, true, 42, actor, 1);
    let s8_b = sample_weapon_pellets(s8, Vec3::NEG_Z, true, 42, actor, 1);
    assert_eq!(s8_a.len(), 9);
    assert_eq!(s8_a, s8_b);
    assert_eq!(s8_a[0], Vec3::NEG_Z);
    assert!(s8_a[1..].iter().all(|p| *p != Vec3::NEG_Z));

    let kiln_p = sample_weapon_pellets(kiln, Vec3::NEG_Z, false, 42, actor, 2);
    assert_eq!(kiln_p.len(), 7);

    let arc = preview_story_throw(Vec3::ZERO, Vec3::new(0.0, 6.0, -8.0), 10);
    assert_eq!(arc.len(), 11);
    assert!(arc[10].z < arc[0].z);

    let mut frag = spawn_story_throwable(
        99,
        actor,
        ThrowableKind::Frag,
        10,
        Vec3::new(0.0, 1.5, 0.0),
        Vec3::new(0.0, 2.0, -6.0),
    );
    assert_eq!(frag.detonate_at_tick, 88); // 10 + 78-tick fuse
    assert!(!frag.step(87, 1.0 / 60.0, 9.81, None));
    assert!(frag.step(88, 1.0 / 60.0, 9.81, None));
    assert!(!frag.step(89, 1.0 / 60.0, 9.81, None));
}

#[test]
fn engine_cycles_and_bursts_match_the_story_clock() {
    use second_bell::valley_bridge::second_bell_fire_mode;
    use second_bell::weapons::WEAPONS;
    for weapon in &WEAPONS {
        let def = to_equipment_def(weapon);
        assert_eq!(second_bell_fire_mode(weapon.id), Some(def.fire_modes[0]));
    }
    for (id, presses, expected) in [
        ("rainline_r18", &[0, 19, 20][..], &[0, 7, 20, 27][..]),
        ("coil_carbine", &[0, 25, 26], &[0, 5, 10, 26, 31, 36]),
        ("p15", &[0, 13, 26], &[0, 13, 26]),
        ("s8_breacher", &[0, 44], &[0, 44]),
    ] {
        let mut rig = StoryWeaponRig::new(find_weapon(id).unwrap(), 1);
        let shots: Vec<_> = (0..=50)
            .filter(|t| {
                let pressed = presses.contains(t);
                rig.instance
                    .tick(&rig.def, *t, pressed, pressed, false)
                    .is_some()
            })
            .collect();
        assert_eq!(shots, expected, "{id}");
    }
}

#[test]
fn cover_duration_never_delays_smoke_release() {
    for kind in [
        ThrowableKind::Smoke,
        ThrowableKind::Flash,
        ThrowableKind::Frag,
    ] {
        let grenade =
            spawn_story_throwable(1, EntityId::new(1, 1), kind, 5, Vec3::ZERO, Vec3::ZERO);
        assert_eq!(grenade.detonate_at_tick, 83);
    }
}

//! Phase 02 — Terrain & Settlements automated Rust verification suite (items 016, 026, 027, 029, 030).

use second_bell::Room;
use second_bell::systems::ValleyWorldState;
use second_bell::systems::terrain::{anchor_elevation, elevation_at};
use second_bell::systems::world_p02::{
    BreakableMaterial, DestructionState, InteractableTag, WorldDelta, WorldDeltaLog,
    build_cell_manifest, max_cell_border_height_error_m,
};
use second_bell::valley::atlas::LANDMARKS;
use second_bell::valley::streaming::{SECTOR_COLS, SECTOR_ROWS, SectorCoord, SectorPinReason};
use second_bell::valley::{KmCoord, WEST_ROAD_CLINIC_KM};

#[test]
fn p02_016_terrain_stitching_drainage_and_anchor_datums() {
    let cells = build_cell_manifest();
    assert_eq!(cells.len(), SECTOR_COLS * SECTOR_ROWS);
    let max_err = max_cell_border_height_error_m(&cells);
    assert!(
        max_err <= 0.01,
        "shared cell border height error {max_err} m exceeds 1 cm"
    );

    // Every landmark elevation must match its authored anchor datum within 0.001 m.
    for lm in LANDMARKS {
        let got = elevation_at(lm.coord);
        let expected = anchor_elevation(lm.id);
        assert!(
            (got - expected).abs() < 1e-3,
            "landmark {:?} elevation mismatch: got {got}, expected {expected}",
            lm.id
        );
    }

    // Verify sculpted spillway channel (east-south from D3/H4 to L4) drops smoothly below surrounding slope.
    let mid_spill = elevation_at(KmCoord {
        east: 7.66,
        north: 2.50,
    });
    let bank_west = elevation_at(KmCoord {
        east: 7.56,
        north: 2.50,
    });
    assert!(
        mid_spill < bank_west,
        "spillway center ({mid_spill}) should lie below west bank ({bank_west})"
    );

    // Verify E4 sump shaft cut around (540, 3640) m lies below neighboring rim while E4 stays exact.
    let sump = elevation_at(KmCoord {
        east: 0.54,
        north: 3.64,
    });
    let sump_outer = elevation_at(KmCoord {
        east: 0.60,
        north: 3.64,
    });
    assert!(
        sump < sump_outer,
        "E4 sump cut ({sump}) should lie below outer shelf ({sump_outer})"
    );
}

#[test]
fn p02_026_027_breakables_and_one_shot_interactables() {
    let mut log = WorldDeltaLog::default();

    // Breakable transitions for glass, fence, and furniture (20 breaks per material).
    for mat in [
        BreakableMaterial::Glass,
        BreakableMaterial::Fence,
        BreakableMaterial::Furniture,
    ] {
        for i in 0..20 {
            let id = format!("brk_{mat:?}_{i}");
            let s1 = log.damage_surface(&id, mat, false, 1.4, 1.2).unwrap();
            assert_eq!(s1, DestructionState::Damaged);
            let s2 = log.damage_surface(&id, mat, false, 1.4, 1.2).unwrap();
            assert_eq!(s2, DestructionState::Broken);
            // Repeated hits stay Broken idempotently.
            let s3 = log.damage_surface(&id, mat, true, 1.4, 1.2).unwrap();
            assert_eq!(s3, DestructionState::Broken);
        }
    }

    // One-shot interactables respond exactly once.
    assert!(log.use_once("int_drawer_01", InteractableTag::Drawer));
    assert!(!log.use_once("int_drawer_01", InteractableTag::Drawer));
    assert!(log.use_once("int_loot_01", InteractableTag::LootSocket));
    assert!(!log.use_once("int_loot_01", InteractableTag::LootSocket));

    // Toggleable switches/doors flip cleanly 1 -> 0 -> 1.
    assert_eq!(
        log.toggle_interactable("int_switch_01", InteractableTag::Switch),
        Some(1)
    );
    assert_eq!(
        log.toggle_interactable("int_switch_01", InteractableTag::Switch),
        Some(0)
    );
    assert_eq!(
        log.toggle_interactable("int_switch_01", InteractableTag::Switch),
        Some(1)
    );
    assert_eq!(
        log.toggle_interactable("int_drawer_01", InteractableTag::Drawer),
        None
    );

    // Reject invalid coordinates / empty IDs.
    assert!(!log.apply(
        "",
        WorldDelta::Interactable {
            tag: InteractableTag::Door,
            used: true,
            state_code: 1
        }
    ));
    assert!(!log.apply(
        "bad_pose",
        WorldDelta::MovedItem {
            x: f64::NAN,
            z: 950.0,
            yaw: 0.0,
            removed: false
        }
    ));
    assert!(!log.apply(
        "oob_pose",
        WorldDelta::Corpse {
            x: 9999.0,
            z: 950.0,
            yaw: 0.0,
            pose: "Death".into()
        }
    ));
    assert!(log.is_valid());
}

#[test]
fn p02_029_030_streaming_pins_and_100_edits_persistence_roundtrip() {
    let mut room = Room::new(1);
    let cells = build_cell_manifest();
    assert!(cells.iter().all(|c| c.has_collision && c.has_art));

    // Pin occupied vehicle sector and verify preload of 2 cells ahead along east travel vector.
    let start_sector = SectorCoord::from_km(WEST_ROAD_CLINIC_KM).unwrap();
    room.valley
        .streaming
        .pin(start_sector, SectorPinReason::OccupiedVehicle);
    room.valley
        .streaming
        .update(WEST_ROAD_CLINIC_KM, (12.0, 0.0));
    assert_eq!(room.valley.streaming.preview.len(), 2);
    assert!(!room.valley.streaming.try_unload(start_sector));

    // Record 100 persistent edits: 30 corpses, 30 moved items, 20 broken surfaces, 20 interactables.
    for i in 0..30 {
        assert!(room.valley.world_deltas.apply(
            format!("corpse_{i:02}"),
            WorldDelta::Corpse {
                x: 940.0 + f64::from(i),
                z: 960.0 + f64::from(i % 10),
                yaw: f64::from(i) * 0.1,
                pose: "Death".into(),
            }
        ));
    }
    for i in 0..30 {
        assert!(room.valley.world_deltas.apply(
            format!("item_{i:02}"),
            WorldDelta::MovedItem {
                x: 1620.0 + f64::from(i % 12),
                z: 1330.0 + f64::from(i % 8),
                yaw: f64::from(i) * 0.2,
                removed: i % 3 == 0,
            }
        ));
    }
    for i in 0..20 {
        let mat = match i % 3 {
            0 => BreakableMaterial::Glass,
            1 => BreakableMaterial::Fence,
            _ => BreakableMaterial::Furniture,
        };
        assert_eq!(
            room.valley
                .world_deltas
                .damage_surface(format!("brk_{i:02}"), mat, true, 1.32, 1.12),
            Some(DestructionState::Broken)
        );
    }
    for i in 0..20 {
        assert!(
            room.valley
                .world_deltas
                .use_once(format!("int_{i:02}"), InteractableTag::Drawer)
        );
    }
    assert_eq!(room.valley.world_deltas.entries.len(), 100);
    let hash_before = room.valley.world_deltas.state_hash();

    // Simulate travel across sector boundary (unload old sector), save, reload, and return from opposite side.
    room.valley.streaming.update(
        KmCoord {
            east: 1.69,
            north: 1.40,
        },
        (-8.0, -4.0),
    );
    let bytes = room.checkpoint_v2(false, Default::default(), None).unwrap();
    let restored = Room::restore(1, &bytes).unwrap();
    assert_eq!(restored.valley.world_deltas.entries.len(), 100);
    assert_eq!(restored.valley.world_deltas.state_hash(), hash_before);
    assert_eq!(
        restored.valley.world_deltas.order,
        room.valley.world_deltas.order
    );

    // Legacy ValleyWorldState JSON without `world_deltas` must deserialize cleanly.
    let mut legacy = serde_json::to_value(ValleyWorldState::new()).unwrap();
    legacy.as_object_mut().unwrap().remove("world_deltas");
    let loaded_legacy =
        ValleyWorldState::from_bytes(&serde_json::to_vec(&legacy).unwrap()).unwrap();
    assert!(loaded_legacy.world_deltas.entries.is_empty());
    assert!(loaded_legacy.world_deltas.is_valid());
}

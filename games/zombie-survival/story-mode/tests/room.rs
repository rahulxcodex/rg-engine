use rg_abilities::*;
use rg_infra::vfs::*;
use second_bell::*;
fn room() -> Room {
    let mut r = Room::new(7);
    for i in 1..=9 {
        assert!(r.discover(i));
        assert!(!r.discover(i))
    }
    for i in 1..=24 {
        assert!(r.complete(i));
        assert!(!r.complete(i))
    }
    r
}
fn wait(r: &mut Room, n: usize) {
    for _ in 0..n {
        r.tick(Frame::default());
    }
}
fn press(r: &mut Room, id: Id) -> Vec<Event> {
    r.tick(Frame {
        input: Input {
            cast: Some(id),
            seq: r.actor().now(),
            ..Input::default()
        },
        ..Frame::default()
    })
}
#[test]
fn west_road() {
    let mut r = room();
    press(&mut r, KNOCK);
    assert_eq!(r.checkpoint(false), Err(Failure::Unsafe));
    wait(&mut r, 6);
    assert_eq!(r.actor().pool(CHARGE), Some((80, 0, Some(209))));
    let goals = |r: &Room| {
        r.world
            .walkers
            .iter()
            .map(|a| a.goal(r.actor().now()))
            .collect::<Vec<_>>()
    };
    let car = Goal::Investigate(r.world.point);
    assert_eq!(goals(&r), [Goal::Pursue, car, car, Goal::Idle]);
    let bytes = r.checkpoint(false).unwrap();
    let mut loaded = Room::restore(7, &bytes).unwrap();
    assert_eq!(goals(&r), goals(&loaded));
    assert!(!loaded.discover(2));
    assert!(loaded.tick(Frame::default()).is_empty());
    loaded.tick(Frame {
        horn: true,
        ..Frame::default()
    });
    assert_eq!(goals(&loaded)[3], car);
    assert!(Room::restore(8, &bytes).is_err());
}
#[test]
fn cancellation() {
    for stop in 1..=6 {
        let mut r = room();
        press(&mut r, KNOCK);
        wait(&mut r, stop - 1);
        r.tick(Frame {
            input: Input {
                seq: 2,
                swap: Some(1),
                ..Input::default()
            },
            ..Frame::default()
        });
        assert_eq!(r.actor().pool(CHARGE), Some((100, 0, None)));
        assert!(r.actor().winding().is_none());
    }
    for change in 0..4 {
        let mut r = room();
        press(&mut r, KNOCK);
        wait(&mut r, 5);
        match change {
            0 => r.world.door_closed = true,
            1 => r.world.car += 1,
            2 => r.world.point[0] = 14.001,
            _ => r.world.smoke = true,
        }
        assert_eq!(r.tick(Frame::default()), [Event::Cancel(KNOCK)]);
        assert_eq!(r.actor().pool(CHARGE), Some((100, 0, None)));
    }
}
#[test]
fn cone_hush_and_restore() {
    let mut r = room();
    r.world.walkers[0].position = [4., 0.];
    press(&mut r, RECOIL);
    wait(&mut r, 18);
    assert_eq!(r.world.walkers[0].resistant, 318);
    assert_eq!(r.world.walkers[0].stagger, 78);
    wait(&mut r, 119);
    press(&mut r, HUSH);
    wait(&mut r, 12);
    assert_eq!(r.actor().pool(1).unwrap().0, 5);
    let mut r = Room::restore(7, &r.checkpoint(false).unwrap()).unwrap();
    assert_eq!(r.actor().active(HUSH), 299);
    r.tick(Frame {
        input: Input {
            paused: true,
            ..Input::default()
        },
        ..Frame::default()
    });
    assert_eq!(r.actor().active(HUSH), 299);
    r.tick(Frame {
        sprint: true,
        ..Frame::default()
    });
    assert_eq!(r.actor().active(HUSH), 0);
    wait(&mut r, 629);
    assert_eq!(r.actor().pool(1).unwrap().0, 20);
}
#[test]
fn exhaustive_budgets() {
    for mask in 0u32..256 {
        let mut r = Room::new(1);
        r.complete(1);
        for i in 0..8 {
            if mask & (1 << i) != 0 {
                r.discover(2 + i);
            }
        }
        let n = mask.count_ones();
        assert_eq!(r.progress().balances().unwrap()[&FACET], n);
        for k in 0..3 {
            for h in 0..3 {
                for c in 0..3 {
                    let cost = |v: u8| u32::from(v * (v + 1) / 2);
                    let ok = (c == 0 || n >= 3)
                        && (h == 0 || n >= 1)
                        && cost(k) + cost(h) + cost(c) <= n;
                    assert_eq!(r.preview(ranks([k, h, c, 0, 0, 0, 0]), true).is_ok(), ok);
                }
            }
        }
    }
    let r = room();
    for a in 0..5 {
        for b in 0..5 {
            for c in 0..5 {
                for d in 0..5 {
                    assert_eq!(
                        r.preview(ranks([0, 0, 0, a, b, c, d]), true).is_ok(),
                        a + b + c + d <= 12
                    )
                }
            }
        }
    }
}
#[test]
fn bench_triggers_and_rollback() {
    let mut r = room();
    let build = ranks([0, 0, 0, 0, 4, 4, 4]);
    r.refit(build.clone(), true).unwrap();
    r.inventory(4, false, 1, 1).unwrap();
    assert_eq!(r.refit(Default::default(), true), Err(Failure::Chest(1)));
    r.inventory(4, false, 0, 1).unwrap();
    assert!(r.brace());
    assert!(!r.free_shove(false));
    assert!(r.free_shove(true));
    assert!(!r.brace());
    r.world.hp = 95;
    assert!(r.rescue());
    wait(&mut r, 1);
    assert_eq!(r.world.hp, 100);
    assert_eq!(r.dismantle_bonus(8), 1);
    r.refit(Default::default(), true).unwrap();
    assert_eq!(r.progress().chest, 1);
    r.refit(build, true).unwrap();
    assert!(!r.rescue());
    assert_eq!(r.dismantle_bonus(8), 0);
    let mut store = AtomicSlotStore::new("story").unwrap();
    let mut storage = MemoryStorageBackend::new(100000);
    let lease = store.acquire_lease();
    r.save(&mut store, &mut storage, lease).unwrap();
    let old = store.load_verified(&storage).unwrap().1;
    wait(&mut r, 5);
    storage.set_quota(MountKind::Saves, 1);
    let lease = store.acquire_lease();
    assert_eq!(
        r.save(&mut store, &mut storage, lease),
        Err(Failure::Storage)
    );
    assert_eq!(old, store.load_verified(&storage).unwrap().1);
}

#[test]
fn migration_and_corruption() {
    let import = || Room::migrate(7, (1..=10).collect(), ranks([0, 0, 0, 2, 0, 0, 0])).unwrap();
    let mut r = import();
    assert_eq!(r.progress().balances().unwrap()[&MARK], 3);
    assert_eq!(
        r.checkpoint(false).unwrap(),
        import().checkpoint(false).unwrap()
    );
    press(&mut r, KNOCK);
    let bytes = r.checkpoint(true).unwrap();
    assert_eq!(
        Room::restore(7, &bytes).unwrap().actor().pool(1),
        Some((100, 0, None))
    );
    let mut data: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    data["progress"]["ledger"]["grants"]["102"][1] = 100.into();
    assert!(Room::restore(7, &serde_json::to_vec(&data).unwrap()).is_err());
    let mut r = room();
    let before = r.departure().unwrap();
    assert!(r.refit(Default::default(), true).is_err());
    assert!(
        Room::restore(7, &before)
            .unwrap()
            .refit(Default::default(), true)
            .is_ok()
    );
}

#[test]
fn delayed_pair_all_or_nothing() {
    let mut r = room();
    r.refit(ranks([0, 0, 0, 4, 0, 0, 0]), true).unwrap();
    let mut cells = 2;
    r.speaker(1, [3., 0.], 80., true);
    assert!(!r.diversion(&[1, 2], true, &mut cells));
    assert_eq!(cells, 2);
    r.speaker(2, [4., 0.], 80., true);
    assert!(r.diversion(&[1, 2], true, &mut cells));
    assert_eq!(cells, 0);
    assert!(r.preview(Default::default(), true).is_err());
    wait(&mut r, 300);
    assert_eq!(r.world.walkers[1].goal(300), Goal::Idle);
    wait(&mut r, 1);
    assert_eq!(r.world.walkers[1].goal(301), Goal::Investigate([4., 0.]));
    cells = 2;
    assert!(!r.diversion(&[1, 2], false, &mut cells));
}

#[test]
fn empty_cone_refunds_and_fatal_commit_survives() {
    let mut r = room();
    press(&mut r, RECOIL);
    r.world.walkers[0].eligible = false;
    wait(&mut r, 18);
    assert_eq!(r.actor().pool(1), Some((100, 0, None)));
    press(&mut r, KNOCK);
    wait(&mut r, 5);
    assert!(matches!(
        r.tick(Frame {
            injury: 100,
            ..Frame::default()
        })
        .as_slice(),
        [Event::Commit { .. }]
    ));
    assert_eq!(r.world.hp, 0);
    assert_eq!(r.actor().pool(1).unwrap().0, 80);
}

#[test]
fn hush_final_tick_and_independent_sound() {
    let mut r = room();
    r.world.walkers[1].position = [3., 0.];
    press(&mut r, HUSH);
    wait(&mut r, 12 + 298);
    assert_eq!(r.actor().active(HUSH), 1);
    r.tick(Frame {
        step_m: Some(7.),
        ..Frame::default()
    });
    assert_eq!(r.world.walkers[1].goal(r.actor().now()), Goal::Idle);
    r.tick(Frame {
        step_m: Some(7.),
        ..Frame::default()
    });
    assert_eq!(
        r.world.walkers[1].goal(r.actor().now()),
        Goal::Investigate([0.; 2])
    );
    let mut r = room();
    press(&mut r, HUSH);
    wait(&mut r, 30);
    r.world.sound(r.actor().now(), [10., 1.], 10.);
    wait(&mut r, 1);
    assert_eq!(
        r.world.walkers[1].goal(r.actor().now()),
        Goal::Investigate([10., 1.])
    );
    let fire = |seq| Frame {
        input: Input {
            seq,
            fire: Some(1),
            ..Input::default()
        },
        ..Frame::default()
    };
    assert_eq!(r.tick(fire(42)), [Event::Reject(Reason::Busy)]);
    assert!(r.actor().active(HUSH) > 0);
    let remaining = r.actor().recovery();
    wait(&mut r, remaining as usize);
    assert_eq!(r.tick(fire(43)), [Event::Gear(Gear::Fire)]);
    assert_eq!(r.actor().active(HUSH), 0);
}

#[test]
fn tie_break_and_recheck_forward_at_commit() {
    let mut r = room();
    for a in &mut r.world.walkers {
        a.position = [3., 0.];
        a.walls = 0;
    }
    r.world.walkers.reverse();
    press(&mut r, RECOIL);
    wait(&mut r, 17);
    let out = r.tick(Frame::default());
    let [Event::Commit { targets, .. }] = out.as_slice() else {
        panic!("expected cone")
    };
    assert_eq!(
        targets.iter().map(|c| c.entity).collect::<Vec<_>>(),
        [20, 21, 22]
    );
    let mut r = room();
    press(&mut r, RECOIL);
    r.world.aim = [-1., 0.];
    wait(&mut r, 18);
    assert_eq!(r.actor().pool(CHARGE).unwrap().0, 100);
}

#[test]
fn no_cast_and_branch_independence() {
    let mut r = Room::new(3);
    for m in 1..=38 {
        r.complete(m);
    }
    let before = r.departure().unwrap();
    assert!(!r.discover(9));
    for m in 39..=40 {
        r.complete(m);
    }
    let ending = r.checkpoint(false).unwrap();
    let mut branch = Room::restore(3, &before).unwrap();
    assert!(branch.discover(9));
    assert!(branch.select(HUSH));
    assert_eq!(branch.progress().balances().unwrap()[&FACET], 1);
    assert_eq!(r.checkpoint(false).unwrap(), ending);
    assert_eq!(r.actor().pool(CHARGE), Some((100, 0, None)));
}

#[test]
fn room_gear_checkpoint_and_vehicle_hearing() {
    use valley::streaming::{KmCoordKey, SavedCrowd};
    let mut r = Room::new(7);
    r.update_loadout(|inv, care| inv.pickup("IC08", 1, care))
        .unwrap();
    assert_eq!(r.progress().capacity(), 6);
    assert!(r.valley.west_road_car.move_battery_to_pa());
    r.tick(Frame {
        horn: true,
        ..Default::default()
    });
    assert_eq!(r.world.walkers[1].goal(1), Goal::Idle);
    let mut f = Frame::default();
    f.input.seq = 1;
    f.input.fire = Some(1);
    assert_eq!(r.tick(f), [Event::Gear(Gear::Fire)]);
    assert_eq!(r.equipped().mag, 29);
    assert_eq!(r.world.walkers[1].goal(2), Goal::Investigate([0.; 2]));
    wait(&mut r, 6);
    let mut f = Frame::default();
    f.input.seq = 2;
    f.input.reload = Some(1);
    assert_eq!(r.tick(f), [Event::Gear(Gear::Reload)]);
    r.valley.streaming.record_crowd(SavedCrowd {
        count: 4,
        kind: "walkers".into(),
        destination: KmCoordKey::from(valley::WEST_ROAD_CLINIC_KM),
        last_crossing_tick: r.actor().now(),
    });
    let mut restored = Room::restore(7, &r.checkpoint(false).unwrap()).unwrap();
    assert_eq!(
        restored.valley.streaming.saved_crowds,
        r.valley.streaming.saved_crowds
    );
    assert_eq!(restored.valley.west_road_car, r.valley.west_road_car);
    assert_eq!(restored.loadout(), r.loadout());
    wait(&mut restored, 90);
    assert_eq!(
        (restored.equipped().mag, restored.loadout().count("IC01")),
        (30, 89)
    );
    let mut f = Frame::default();
    f.input.seq = 3;
    f.input.swap = Some(12);
    restored.tick(f);
    assert_eq!(restored.equipped().def_id, "p15");
}

#[test]
fn legacy_bench_migrates_and_bad_loadouts_fail_closed() {
    let mut r = Room::new(7);
    r.complete(1);
    r.discover(4);
    r.complete(18);
    r.inventory(5, true, 2, 8).unwrap();
    let mut data: serde_json::Value =
        serde_json::from_slice(&r.checkpoint(false).unwrap()).unwrap();
    data["loadout"]["inventory"]["p15"]["def_id"] = "missing".into();
    assert!(Room::restore(7, &serde_json::to_vec(&data).unwrap()).is_err());
    data.as_object_mut().unwrap().remove("loadout");
    assert!(Room::restore(7, &serde_json::to_vec(&data).unwrap()).is_err());
    data["schema"] = 1.into();
    data.as_object_mut().unwrap().remove("valley");
    let old = Room::restore(7, &serde_json::to_vec(&data).unwrap()).unwrap();
    assert_eq!(old.loadout().count("IC02"), 5);
    assert_eq!(old.loadout().chest["IC02"], 2);
    assert!(old.loadout().olive_pack);
    assert_eq!(old.valley.water_weather.e4_pump_stage, 3);
    assert!(old.valley.fragments.is_empty_recess(4));
    assert_eq!(old.valley.fragments.facets_earned, 1);
}

use rg_abilities::{Event, Gear, Input};
use second_bell::{
    gear::ResonanceReaderKind::*,
    valley::{atlas::LANDMARKS, homes::HOMES},
    weapons::WeaponInstance,
    *,
};
use std::collections::BTreeSet;

fn tick(r: &mut Room, n: usize) {
    for _ in 0..n {
        r.tick(Frame::default());
    }
}
fn fire(r: &mut Room) {
    let events = r.tick(Frame {
        input: Input {
            seq: r.actor().now(),
            fire: Some(1),
            ..Default::default()
        },
        ..Default::default()
    });
    assert!(events.contains(&Event::Gear(Gear::Fire)));
}
fn cast(r: &mut Room, id: u32, n: usize) {
    r.tick(Frame {
        input: Input {
            seq: r.actor().now(),
            cast: Some(id),
            ..Default::default()
        },
        ..Default::default()
    });
    tick(r, n);
}
fn equipped(id: &str) -> Room {
    let mut r = Room::new(1);
    for i in 1..=4 {
        assert!(r.discover(i));
    }
    r.update_loadout(|inv, _| {
        let mut gun = WeaponInstance::loaded(id).unwrap();
        for reader in [RainlineKnock, SnowglassHush, KilnBellRecoil] {
            if reader.weapon_id() == id {
                gear::fit_resonance_reader(&mut gun, reader, true, false, 0).unwrap();
            }
        }
        inv.equip_long_weapon(0, gun)
    })
    .unwrap();
    r
}
#[test]
fn readers_use_live_commit_visibility_and_hand_clock() {
    let mut r = equipped("rainline_r18");
    assert!(r.inspect_metal());
    r.world.aim_at([1., 1.]);
    cast(&mut r, KNOCK, 6);
    assert_eq!(r.actor().pool(CHARGE).unwrap().0, 80);
    r.world.door_closed = true;
    tick(&mut r, 1);
    assert_eq!(r.reader_state().knock_mark, None);
    assert!(!r.inspect_metal());
    let mut r = equipped("snowglass_s3");
    cast(&mut r, HUSH, 12);
    assert!(r.reader_state().snowglass_leaf_folded);
    r.tick(Frame {
        sprint: true,
        ..Default::default()
    });
    assert!(!r.reader_state().snowglass_leaf_folded);
    let mut r = equipped("kiln_bell_k4");
    cast(&mut r, RECOIL, 18);
    assert!(r.reader_state().kiln_bell_window_until > 0);
    assert_eq!(r.actor().recovery(), 23);
    tick(&mut r, 23);
    let t = r.actor().now();
    fire(&mut r);
    assert_eq!(r.world.defense.aim_ready, t + 12);
    assert_eq!(r.reader_state().kiln_bell_window_until, 0);
}
#[test]
fn defense_can_be_won_lost_and_resumed() {
    let mut r = Room::new(1);
    r.world.start_defense();
    tick(&mut r, 450);
    assert_eq!(r.world.hp, 0);
    r.world.start_defense();
    for count in (1..=3).rev() {
        let pt = r.world.walkers[0].position;
        r.world.aim_at(pt);
        for _ in 0..3 {
            fire(&mut r);
            tick(&mut r, 15);
            r = Room::restore(1, &r.checkpoint(false).unwrap()).unwrap();
        }
        assert_eq!(r.world.walkers.len(), count - 1);
    }
    assert!(r.world.hp > 0);
}
#[test]
fn every_address_has_a_return_route_and_single_use_stock() {
    let mut r = Room::new(1);
    for m in 1..=37 {
        r.complete(m);
    }
    let mut seen = BTreeSet::new();
    let mut stack = vec![r.valley.walk.at];
    while let Some(here) = stack.pop() {
        if !seen.insert(here) {
            continue;
        }
        r.valley.walk.at = here;
        for dest in r.routes() {
            r.walk_to(dest).unwrap();
            r.walk_to(here).unwrap();
            stack.push(dest);
        }
    }
    assert_eq!(seen.len(), LANDMARKS.len());
    for h in HOMES {
        assert!(seen.contains(&h.near));
        r.valley.walk.at = h.near;
        let drop = r.search_home(h.id).unwrap();
        r.update_loadout(|inv, _| inv.store_in_chest(drop.ic_id, drop.qty))
            .unwrap();
        r = Room::restore(1, &r.checkpoint(false).unwrap()).unwrap();
        assert_eq!(r.valley.walk.at, h.near);
        assert!(r.search_home(h.id).is_err());
    }
    assert_eq!(r.valley.walk.searched.len(), 72);
}
#[test]
fn rain_all_long_guns_and_sidearm() {
    for gun in weapons::WEAPONS.iter().filter(|w| w.occupies_long_slot) {
        let mut r = equipped(gun.id);
        r.world.rain = true;
        r.world.start_defense();
        fire(&mut r);
        assert!(r.equipped().mag < gun.mag_capacity);
        tick(&mut r, 120);
        r.tick(Frame {
            input: Input {
                seq: r.actor().now(),
                swap: Some(12),
                ..Default::default()
            },
            ..Default::default()
        });
        tick(&mut r, 12);
        assert_eq!(r.equipped().def_id, "p15");
        fire(&mut r);
        assert_eq!(r.equipped().mag, 14);
        assert_eq!(r.actor().pool(CHARGE).unwrap().0, 100);
    }
}

#[test]
fn timed_care_spends_only_on_completion_and_respects_field_care() {
    use defense::Treatment::*;
    let mut r = Room::new(2);
    r.world.hp = 20;
    assert!(r.treat(Medkit));
    tick(&mut r, 179);
    r.tick(Frame {
        injury: 1,
        ..Default::default()
    });
    assert_eq!(r.loadout().count("IC02"), 2);
    assert!(r.treat(Medkit));
    tick(&mut r, 50);
    r = Room::restore(2, &r.checkpoint(false).unwrap()).unwrap();
    tick(&mut r, 130);
    assert_eq!(
        (r.world.hp, r.progress().kits, r.loadout().count("IC02")),
        (79, 1, 1)
    );
    assert!(r.treat(Plate));
    tick(&mut r, 150);
    r.tick(Frame {
        injury: 10,
        ..Default::default()
    });
    assert_eq!((r.world.hp, r.world.defense.shield), (79, 40));
    r.update_loadout(|inv, care| inv.pickup("IC35", 1, care))
        .unwrap();
    r.world.defense.bleeding = true;
    let walk = || Frame {
        step_m: Some(7.),
        ..Default::default()
    };
    r.tick(walk());
    assert!(!r.treat(Wrap));
    r.complete(2);
    r.refit(ranks([0, 0, 0, 0, 1, 0, 0]), true).unwrap();
    assert!(r.treat(Wrap));
    for _ in 0..120 {
        r.tick(walk());
    }
    assert!(!r.world.defense.bleeding);
    assert_eq!(r.loadout().count("IC35"), 0);
}

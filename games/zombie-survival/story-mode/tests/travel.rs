use second_bell::Room;
use second_bell::systems::ValleyWorldState;
use second_bell::systems::travel::Pose;
use second_bell::valley::streaming::SectorPinReason;

#[test]
fn all_three_drivables_share_checkpoint_and_fuel_rules() {
    for i in 0..3 {
        let mut r = Room::new(1);
        r.complete(1);
        let v = &mut r.valley;
        assert!(v.board(i).is_err());
        let mut p = v.travel.parked[i];
        v.travel.player = p;
        assert_eq!(v.board(i).as_deref(), Ok("Key collected"));
        assert_eq!(v.travel.occupied, None);
        let car = v.road_vehicle(i).unwrap();
        let fuel = car.fuel_units;
        car.move_battery_to_pa();
        assert!(v.board(i).is_err());
        v.road_vehicle(i).unwrap().install_battery_in_car();
        assert!(v.board(i).is_ok());
        assert!(
            v.travel_step(Pose { x: p.x + 1., ..p }, false, false, 0.)
                .is_err()
        );
        for _ in 0..100 {
            p.z += 0.1;
            v.travel_step(p, false, false, 0.).unwrap();
        }
        v.travel_step(p, false, true, 12.).unwrap();
        let bytes = r.checkpoint_v2(false, Default::default(), None).unwrap();
        let mut v = Room::restore(1, &bytes).unwrap().valley;
        assert_eq!(v.travel.occupied, Some(i));
        assert_eq!(v.travel.player.z, v.travel.parked[i].z);
        assert!(
            v.streaming
                .pinned
                .iter()
                .any(|(_, why)| *why == SectorPinReason::OccupiedVehicle)
        );
        let car = v.road_vehicle(i).unwrap();
        assert!((car.odometer_km - 0.01).abs() < 1e-8);
        assert!(car.fuel_units < fuel && car.chassis_damage > 0. && car.reverse_lamps_on);
        assert!(!v.leave_car(p));
        assert!(v.leave_car(Pose { x: p.x + 2., ..p }));
        assert!(v.streaming.pinned.is_empty());
    }
}

#[test]
fn legacy_travel_defaults_and_invalid_poses() {
    let mut old = serde_json::to_value(ValleyWorldState::new()).unwrap();
    old.as_object_mut().unwrap().remove("travel");
    let mut v = ValleyWorldState::from_bytes(&serde_json::to_vec(&old).unwrap()).unwrap();
    assert_eq!(v.travel.player.x, 944.);
    v.travel.occupied = Some(7);
    assert!(ValleyWorldState::from_bytes(&v.to_bytes().unwrap()).is_err());
}

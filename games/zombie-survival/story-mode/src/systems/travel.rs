//! Shared checkpoint and vehicle rules for the playable valley.
use super::ValleyWorldState;
use super::fleet::{DRIVABLE_STATS, RoadSurface, VehicleState};
use crate::valley::streaming::{SectorCoord, SectorPinReason};
use crate::valley::{KmCoord, WEST_ROAD_SPAWN_KM, atlas::landmark};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Pose {
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
}

impl Pose {
    pub fn at(c: KmCoord) -> Self {
        Self {
            x: c.east * 1000.,
            z: c.north * 1000.,
            yaw: 0.,
        }
    }
    fn coord(self) -> KmCoord {
        KmCoord {
            east: self.x / 1000.,
            north: self.z / 1000.,
        }
    }
    fn distance(self, other: Self) -> f64 {
        (self.x - other.x).hypot(self.z - other.z)
    }
    fn valid(self) -> bool {
        self.coord().in_bounds() && self.yaw.is_finite()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Travel {
    #[serde(default)]
    pub opening: super::opening::Opening,
    pub player: Pose,
    pub parked: [Pose; 3],
    pub occupied: Option<usize>,
    pub upstairs: bool,
    pub inspected: BTreeSet<String>,
    pub decisions: [Option<bool>; 5],
}

impl Default for Travel {
    fn default() -> Self {
        let mut parked = DRIVABLE_STATS.map(|stats| {
            let mut p =
                Pose::at(landmark(stats.home_anchor).map_or(WEST_ROAD_SPAWN_KM, |l| l.coord));
            p.z -= 18.;
            p
        });
        parked[0] = Pose::at(KmCoord::from_sector_07_local(-59.5, 21.));
        Self {
            opening: Default::default(),
            player: Pose::at(WEST_ROAD_SPAWN_KM),
            parked,
            occupied: None,
            upstairs: false,
            inspected: BTreeSet::new(),
            decisions: [None; 5],
        }
    }
}

impl Travel {
    pub fn valid(&self) -> bool {
        self.opening.step <= super::opening::route().len()
            && self.player.valid()
            && self.parked.iter().all(|p| p.valid())
            && self.occupied.is_none_or(|i| {
                self.parked
                    .get(i)
                    .is_some_and(|p| p.distance(self.player) < 0.001 && !self.upstairs)
            })
    }
}

const IDS: [&str; 3] = ["I1_hatchback", "H1_utility_van", "E1_service_pickup"];
impl ValleyWorldState {
    pub fn road_vehicle(&mut self, i: usize) -> Option<&mut VehicleState> {
        if i == 0 {
            return Some(&mut self.west_road_car);
        }
        let id = IDS.get(i)?;
        Some(
            self.fleet
                .vehicles
                .entry((*id).into())
                .or_insert_with(|| VehicleState::from_kind(DRIVABLE_STATS[i].kind)),
        )
    }

    pub fn board(&mut self, i: usize) -> Result<&'static str, String> {
        if self.travel.occupied.is_some()
            || self.travel.upstairs
            || !self
                .travel
                .parked
                .get(i)
                .is_some_and(|p| p.distance(self.travel.player) <= 3.5)
        {
            return Err("Approach the vehicle on foot".into());
        }
        let car = self.road_vehicle(i).ok_or("No vehicle")?;
        if !car.has_key {
            car.has_key = true;
            return Ok("Key collected");
        }
        car.try_start().map_err(|e| format!("{e:?}"))?;
        self.travel.occupied = Some(i);
        self.set_pose(self.travel.parked[i], false);
        Ok("Engine started")
    }

    pub fn leave_car(&mut self, p: Pose) -> bool {
        if self.travel.occupied.is_none()
            || !p.valid()
            || !(1.2..=3.5).contains(&self.travel.player.distance(p))
        {
            return false;
        }
        if let Some(i) = self.travel.occupied
            && let Some(car) = self.road_vehicle(i)
        {
            car.set_reverse(false);
        }
        self.travel.occupied = None;
        self.set_pose(p, false);
        true
    }

    fn set_pose(&mut self, p: Pose, upstairs: bool) {
        let old = self.travel.player;
        let center = p.coord();
        self.travel.player = p;
        self.travel.upstairs = upstairs;
        let reason = SectorPinReason::OccupiedVehicle;
        if let Some(sector) = SectorCoord::from_km(old.coord()) {
            self.streaming.unpin(sector, reason);
        }
        if let Some(i) = self.travel.occupied {
            self.travel.parked[i] = p;
            if let Some(sector) = SectorCoord::from_km(center) {
                self.streaming.pin(sector, reason);
            }
        }
        self.streaming
            .update(center, ((p.x - old.x) * 60., (p.z - old.z) * 60.));
    }

    /// Only authored stops are valid destinations. Recovery never resets the pack or the route.
    pub fn field_transfer(&mut self, destination: &str, completed: u8, pursuit: bool) -> bool {
        use crate::valley::{
            AnchorId,
            DistrictId::{A, C, K},
            atlas::district,
            routes::{
                RAIL_CART_EXTENDED_STOPS, SKIFF_MOORINGS, TransferContext, TransferResult,
                TravelMode, request_transfer,
            },
        };
        if self.travel.occupied.is_some() || self.travel.upstairs {
            return false;
        }
        let here = self.travel.player;
        let ctx = TransferContext {
            completed_missions: completed,
            active_pursuit: pursuit,
            origin_visited: completed >= 32,
            dest_visited: completed >= 32,
            ..Default::default()
        };
        const CABLE_STAGING: [AnchorId; 3] = [
            AnchorId::new(K, 2),
            AnchorId::new(A, 3),
            AnchorId::new(C, 4),
        ];
        let refuges: Vec<AnchorId> = if completed >= 32 {
            crate::valley::DistrictId::ALL
                .iter()
                .map(|&d| district(d).refuge)
                .collect()
        } else {
            Vec::new()
        };
        for (mode, network) in [
            (TravelMode::RailCart, RAIL_CART_EXTENDED_STOPS.as_slice()),
            (TravelMode::Skiff, SKIFF_MOORINGS.as_slice()),
            (TravelMode::CableStaging, CABLE_STAGING.as_slice()),
            (TravelMode::ScheduledTransfer, refuges.as_slice()),
        ] {
            if mode == TravelMode::Skiff && completed < 9 {
                continue;
            }
            if mode == TravelMode::CableStaging && completed < 37 {
                continue;
            }
            if mode == TravelMode::ScheduledTransfer && completed < 32 {
                continue;
            }
            let Some(from) = network
                .iter()
                .copied()
                .find(|id| landmark(*id).is_some_and(|l| here.distance(Pose::at(l.coord)) <= 30.))
            else {
                continue;
            };
            for &to in network {
                if to == from || format!("{}{}", to.district.code(), to.number) != destination {
                    continue;
                }
                let Some(site) = landmark(to) else {
                    continue;
                };
                let mut landing = Pose::at(site.coord);
                landing.z -= 17.;
                if matches!(
                    request_transfer(mode, from, to, here.distance(landing), &ctx),
                    TransferResult::Approved { .. }
                ) {
                    self.set_pose(landing, false);
                    return true;
                }
            }
        }
        false
    }

    pub fn recover_crossing(&mut self, completed: u8) -> bool {
        use crate::valley::{AnchorId, DistrictId};
        if self.travel.occupied.is_some() {
            return false;
        }
        let p = self.travel.player;
        // M08: restore at the control perch if caught between cars (lever positions & pack preserved).
        if completed >= 7
            && (5620.0..=5655.0).contains(&p.x)
            && (915.0..=965.0).contains(&p.z)
        {
            self.set_pose(
                Pose {
                    x: 5627.0,
                    z: 923.0,
                    yaw: 0.0,
                },
                false,
            );
            return true;
        }
        if completed < 8 {
            return false;
        }
        for number in 1..=4 {
            let Some(site) = landmark(AnchorId::new(DistrictId::L, number)) else {
                continue;
            };
            let mut ladder = Pose::at(site.coord);
            if (p.x - ladder.x).abs() <= 12. && (p.z - ladder.z - 30.).abs() <= 8. {
                ladder.z += 18.;
                if completed >= 9 {
                    self.travel.opening.engine_room_recovery = true;
                    if !self
                        .travel
                        .opening
                        .inventory
                        .iter()
                        .any(|i| i == "Dry engine room recovery")
                    {
                        self.travel
                            .opening
                            .inventory
                            .push("Dry engine room recovery".into());
                    }
                }
                self.set_pose(ladder, false);
                return true;
            }
        }
        false
    }

    /// M09: returning a beached skiff restores Lev to the nearest L1–L4 pier with cargo intact.
    pub fn recover_beached_skiff(&mut self, completed: u8) -> Option<&'static str> {
        use crate::valley::{AnchorId, DistrictId};
        if self.travel.occupied.is_some() || completed < 9 {
            return None;
        }
        let p = self.travel.player;
        const PIERS: [(u8, &str); 4] = [(1, "L1"), (2, "L2"), (3, "L3"), (4, "L4")];
        let (_, code, pier) = PIERS
            .iter()
            .filter_map(|&(num, code)| {
                let site = landmark(AnchorId::new(DistrictId::L, num))?;
                let mut landing = Pose::at(site.coord);
                landing.z -= 17.;
                Some((p.distance(landing), code, landing))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        self.set_pose(pier, false);
        Some(code)
    }

    /// One collision-resolved 60 Hz step. Reject motion beyond the vehicle's speed or fuel budget.
    pub fn travel_step(
        &mut self,
        p: Pose,
        upstairs: bool,
        reverse: bool,
        impact: f64,
    ) -> Result<(), String> {
        let distance = self.travel.player.distance(p);
        if !p.valid() || !impact.is_finite() {
            return Err("Invalid position".into());
        }
        if let Some(i) = self.travel.occupied {
            let limit = DRIVABLE_STATS[i].max_speed_kmh;
            let car = self.road_vehicle(i).ok_or("No vehicle")?;
            if upstairs || distance > limit / 216. + 1e-6 {
                return Err("Invalid drive step".into());
            }

            if distance * car.burn_per_km > car.fuel_units * 1000. {
                return Err("EmptyTank".into());
            }
            car.drive_km(distance / 1000., RoadSurface::DryAsphalt)
                .map_err(|e| format!("{e:?}"))?;
            if impact > 0. {
                car.apply_collision(impact.min(limit));
            }
            car.set_reverse(reverse);
        } else if distance > 10. / 60. + 1e-6 {
            return Err("Invalid footstep".into());
        }
        self.set_pose(p, upstairs);
        Ok(())
    }
}

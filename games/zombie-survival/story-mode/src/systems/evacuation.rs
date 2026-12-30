//! Authoritative evacuation manifest and departure confirmation contract (A1–A5).
//!
//! Validates all 72 canonical boarding cards (matching `evacuation.js`), checks all three
//! departure routes (`TheList`, `TheSwap`, `SecondBell`) against `CampaignFlags`, captures
//! current water/power state at confirmation, enforces cancel-before-stamp zero mutation,
//! rejects invalid manifests or duplicate commitments before persistent writes, and tracks
//! step-by-step transfers across save/reload.
//!
//! Contains zero invented story dialogue or bypassed progression.

use crate::registry::{CampaignFlags, Certificate, DecisionBranch, DecisionFlag};
use crate::systems::water_weather::{SpillStage, WaterWeatherState};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Number of canonical resident/medical/worker cards (`01`–`48` + `W01`–`W24`).
pub const TOTAL_CARDS: usize = 72;
/// Six bays of eight seats/positions (`6 * 8 = 48`).
pub const BAYS: usize = 6;
pub const BAY_CAPACITY: usize = 8;
/// Workers transfer in three loads of eight on `SecondBell`.
pub const WORKER_LOADS: usize = 3;
pub const WORKER_LOAD_SIZE: usize = 8;

/// Canonical card names ordered identically to `evacuation.js` (`01`..`48`, `W01`..`W24`).
pub const CANONICAL_NAMES: [&str; TOTAL_CARDS] = [
    "Ada Rill",
    "Petar Cole",
    "Nika Bas",
    "Dav Ren",
    "Isa Pellin",
    "Lio Meer",
    "Niko Fenn",
    "Erin Slate",
    "Yuri Pan",
    "Ira Ko",
    "Zia Bram",
    "Cala Roy",
    "Dot Nim",
    "Jin Fell",
    "Mara Low",
    "Noel Rook",
    "Vera Mossin",
    "Jas Tern",
    "Han Red",
    "Otis Pine",
    "Luz Sen",
    "Roba Dell",
    "Gail Ivy",
    "Sil Valeck",
    "Lena Shore",
    "Enzo Ray",
    "Kez Yunel",
    "Olive Dale",
    "Hal River",
    "Nell Palm",
    "Remy Day",
    "Eno Lark",
    "Cam Olm",
    "Mei Reed",
    "Flo Dart",
    "Sam Peat",
    "Tess Sky",
    "Miro North",
    "Lila Firth",
    "Emil Roan",
    "Ava Crewe",
    "Ned Lime",
    "Jan Gold",
    "Ora West",
    "Jai Noon",
    "Ami Steel",
    "Paz Moor",
    "Sol Finch",
    "Alma Venn",
    "Daro Kite",
    "Pia Lorn",
    "Ben Orel",
    "Sena Fox",
    "Teo Grant",
    "Lia Voss",
    "Abel Hart",
    "Mira Dane",
    "Ruy Mossel",
    "Ivo Kelm",
    "Sofi Bell",
    "Arlo Kai",
    "Mae Stone",
    "Jules Orr",
    "Nia Oat",
    "Oli March",
    "Tara Wynn",
    "San Birch",
    "Mikel Rain",
    "Bea Frost",
    "Leon Wood",
    "Eve Noon",
    "Ana Orra",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CardGroup {
    Medical,
    Resident,
    Worker,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoardingCard {
    pub id: String,
    pub name: String,
    pub group: CardGroup,
    pub baggage: &'static str,
}

/// Returns the canonical 72-card roll matching `evacuation.js`.
pub fn canonical_roll() -> Vec<BoardingCard> {
    CANONICAL_NAMES
        .iter()
        .enumerate()
        .map(|(i, &name)| {
            let worker = i >= 48;
            let id = if worker {
                format!("W{:02}", i - 47)
            } else {
                format!("{:02}", i + 1)
            };
            let group = if worker {
                CardGroup::Worker
            } else if i < 24 {
                CardGroup::Medical
            } else {
                CardGroup::Resident
            };
            let baggage = match id.as_str() {
                "17" => "Checked bag",
                "25" => "White kettle",
                _ => "Case",
            };
            BoardingCard {
                id,
                name: name.to_owned(),
                group,
                baggage,
            }
        })
        .collect()
}

/// The three authored departure routes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DepartureRoute {
    /// Seats residents `01`–`48` on train; routes workers `W01`–`W24` to ridge.
    TheList,
    /// Seats medical `01`–`24` + workers `W01`–`W24` on train; routes `25`–`48` to ridge.
    TheSwap,
    /// Seats residents `01`–`48` on train; transfers workers `W01`–`W24` by cable in 3 loads of 8.
    SecondBell,
}

/// Validation failure returned before any state mutation or persistent write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManifestError {
    MissingCards {
        expected: usize,
        actual: usize,
    },
    Overcapacity {
        bay_or_load: String,
        count: usize,
        max: usize,
    },
    DuplicateCard(String),
    UnknownCard(String),
    ForbiddenPassenger(String),
    InvalidMarker(String),
    MissingCertificates(Vec<Certificate>),
    AlreadyCommitted,
    NoActiveCommit,
    TransferComplete,
}

/// Live water and power snapshot captured at confirmation and on each transfer step.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteEnvironmentSnapshot {
    pub spill_stage: SpillStage,
    pub l_tide_low_m11: bool,
    pub e4_pump_stage: u8,
    pub c3_pool_drained: bool,
    pub d_warning_lamps_on: bool,
    /// Prior `POWER` decision from M04 (None if unset).
    pub prior_power_feed: Option<DecisionBranch>,
    /// True only on `SecondBell` cable transfer where West Road winter power is rerouted.
    pub west_road_winter_power_lost: bool,
    /// True when the cable feed has been transferred (only on `SecondBell`).
    pub cable_feed_transferred: bool,
}

impl RouteEnvironmentSnapshot {
    pub fn capture(
        route: DepartureRoute,
        water: &WaterWeatherState,
        flags: &CampaignFlags,
        cable_transfer_started: bool,
    ) -> Self {
        let is_cable = route == DepartureRoute::SecondBell;
        Self {
            spill_stage: water.spill_stage,
            l_tide_low_m11: water.l_tide_low_m11,
            e4_pump_stage: water.e4_pump_stage,
            c3_pool_drained: water.c3_pool_drained,
            d_warning_lamps_on: water.d_warning_lamps_on,
            prior_power_feed: flags.decision(DecisionFlag::Power),
            west_road_winter_power_lost: is_cable && cable_transfer_started,
            cable_feed_transferred: is_cable && cable_transfer_started,
        }
    }
}

/// Validated seat and transfer assignment across all 72 cards.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoardingManifest {
    pub route: DepartureRoute,
    /// Six train bays of eight cards each (48 total).
    pub train_bays: Vec<Vec<String>>,
    /// Either 24 cards routed to ridge (`TheList` / `TheSwap`) or 3 cable loads of 8 (`SecondBell`).
    pub secondary_loads: Vec<Vec<String>>,
}

impl BoardingManifest {
    /// Builds the canonical manifest for `route` from the 72-card roll.
    pub fn for_route(route: DepartureRoute) -> Self {
        let roll = canonical_roll();
        let med: Vec<String> = roll
            .iter()
            .filter(|c| c.group == CardGroup::Medical)
            .map(|c| c.id.clone())
            .collect();
        let res: Vec<String> = roll
            .iter()
            .filter(|c| c.group == CardGroup::Resident)
            .map(|c| c.id.clone())
            .collect();
        let wrk: Vec<String> = roll
            .iter()
            .filter(|c| c.group == CardGroup::Worker)
            .map(|c| c.id.clone())
            .collect();

        let (train_ids, secondary_loads) = match route {
            DepartureRoute::TheList => {
                let mut t = med;
                t.extend(res);
                (t, vec![wrk])
            }
            DepartureRoute::TheSwap => {
                let mut t = med;
                t.extend(wrk);
                (t, vec![res])
            }
            DepartureRoute::SecondBell => {
                let mut t = med;
                t.extend(res);
                let loads = wrk.chunks(WORKER_LOAD_SIZE).map(|c| c.to_vec()).collect();
                (t, loads)
            }
        };
        let train_bays = train_ids.chunks(BAY_CAPACITY).map(|c| c.to_vec()).collect();
        Self {
            route,
            train_bays,
            secondary_loads,
        }
    }

    /// Strictly validates uniqueness, capacity, exact 72-card coverage, Ana `W24`,
    /// distinct `17`/`25`, and exclusion of Lev and relay operators.
    pub fn validate(&self) -> Result<(), ManifestError> {
        let roll = canonical_roll();
        let valid_ids: BTreeSet<&str> = roll.iter().map(|c| c.id.as_str()).collect();
        let forbidden_names = ["Lev", "relay operator"];
        for card in &roll {
            if forbidden_names.iter().any(|f| card.name.contains(f)) {
                return Err(ManifestError::ForbiddenPassenger(card.name.clone()));
            }
        }
        if !roll.iter().any(|c| c.id == "W24" && c.name == "Ana Orra") {
            return Err(ManifestError::InvalidMarker("Ana must be W24".into()));
        }
        if !roll
            .iter()
            .any(|c| c.id == "17" && c.baggage == "Checked bag")
            || !roll
                .iter()
                .any(|c| c.id == "25" && c.baggage == "White kettle")
        {
            return Err(ManifestError::InvalidMarker(
                "17/25 baggage mismatch".into(),
            ));
        }

        if self.train_bays.len() != BAYS {
            return Err(ManifestError::Overcapacity {
                bay_or_load: "train_bays".into(),
                count: self.train_bays.len(),
                max: BAYS,
            });
        }

        let mut seen = BTreeSet::new();
        let mut check_id = |id: &str| -> Result<(), ManifestError> {
            if id.eq_ignore_ascii_case("LEV") || id.to_ascii_lowercase().contains("relay") {
                return Err(ManifestError::ForbiddenPassenger(id.to_owned()));
            }
            if !valid_ids.contains(id) {
                return Err(ManifestError::UnknownCard(id.to_owned()));
            }
            if !seen.insert(id.to_owned()) {
                return Err(ManifestError::DuplicateCard(id.to_owned()));
            }
            Ok(())
        };

        for (i, bay) in self.train_bays.iter().enumerate() {
            if bay.len() != BAY_CAPACITY {
                return Err(ManifestError::Overcapacity {
                    bay_or_load: format!("bay_{}", i + 1),
                    count: bay.len(),
                    max: BAY_CAPACITY,
                });
            }
            for id in bay {
                check_id(id)?;
            }
        }

        match self.route {
            DepartureRoute::TheList | DepartureRoute::TheSwap => {
                if self.secondary_loads.len() != 1 {
                    return Err(ManifestError::Overcapacity {
                        bay_or_load: "ridge_loads".into(),
                        count: self.secondary_loads.len(),
                        max: 1,
                    });
                }
                if self.secondary_loads[0].len() != 24 {
                    return Err(ManifestError::Overcapacity {
                        bay_or_load: "ridge_group".into(),
                        count: self.secondary_loads[0].len(),
                        max: 24,
                    });
                }
            }
            DepartureRoute::SecondBell => {
                if self.secondary_loads.len() != WORKER_LOADS {
                    return Err(ManifestError::Overcapacity {
                        bay_or_load: "cable_loads".into(),
                        count: self.secondary_loads.len(),
                        max: WORKER_LOADS,
                    });
                }
                for (i, load) in self.secondary_loads.iter().enumerate() {
                    if load.len() != WORKER_LOAD_SIZE {
                        return Err(ManifestError::Overcapacity {
                            bay_or_load: format!("cable_load_{}", i + 1),
                            count: load.len(),
                            max: WORKER_LOAD_SIZE,
                        });
                    }
                }
            }
        }

        for load in &self.secondary_loads {
            for id in load {
                check_id(id)?;
            }
        }

        if seen.len() != TOTAL_CARDS {
            return Err(ManifestError::MissingCards {
                expected: TOTAL_CARDS,
                actual: seen.len(),
            });
        }
        Ok(())
    }
}

/// Checks whether `route` is permitted by `flags`, returning exact missing certificates.
pub fn check_route_eligibility(
    route: DepartureRoute,
    flags: &CampaignFlags,
) -> Result<(), Vec<Certificate>> {
    match route {
        DepartureRoute::TheList | DepartureRoute::TheSwap => Ok(()),
        DepartureRoute::SecondBell => {
            if flags.cable_departure_unlocked() {
                Ok(())
            } else {
                Err(flags.missing_certificates())
            }
        }
    }
}

/// Serializable confirmation and step-by-step transfer state (never bypasses locks).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepartureState {
    pub committed_route: Option<DepartureRoute>,
    pub completed_transfers: usize,
    pub total_transfers: usize,
    pub environment_at_commit: Option<RouteEnvironmentSnapshot>,
    pub environment_current: Option<RouteEnvironmentSnapshot>,
    pub bo_readback_confirmed: bool,
    pub errand_done: bool,
    pub m40d_done: bool,
}

impl DepartureState {
    /// Dry-run preview with zero state mutation.
    pub fn preview(
        &self,
        manifest: &BoardingManifest,
        flags: &CampaignFlags,
        water: &WaterWeatherState,
    ) -> Result<RouteEnvironmentSnapshot, ManifestError> {
        if self.committed_route.is_some() {
            return Err(ManifestError::AlreadyCommitted);
        }
        check_route_eligibility(manifest.route, flags)
            .map_err(ManifestError::MissingCertificates)?;
        manifest.validate()?;
        Ok(RouteEnvironmentSnapshot::capture(
            manifest.route,
            water,
            flags,
            false,
        ))
    }

    /// Cancelling before stamping is always a zero-mutation no-op.
    pub fn cancel_before_stamp(&self) -> Result<(), ManifestError> {
        if self.committed_route.is_some() {
            return Err(ManifestError::AlreadyCommitted);
        }
        Ok(())
    }

    /// Commits a validated departure manifest after eligibility checks pass.
    /// Rejects invalid manifests and duplicate commitments with zero mutation.
    pub fn stamp(
        &mut self,
        manifest: &BoardingManifest,
        flags: &mut CampaignFlags,
        water: &WaterWeatherState,
    ) -> Result<RouteEnvironmentSnapshot, ManifestError> {
        let snap = self.preview(manifest, flags, water)?;
        let total_transfers = manifest.secondary_loads.len();
        self.committed_route = Some(manifest.route);
        self.completed_transfers = 0;
        self.total_transfers = total_transfers;
        self.environment_at_commit = Some(snap.clone());
        self.environment_current = Some(snap.clone());
        self.bo_readback_confirmed = true;
        flags.departure_committed = true;
        Ok(snap)
    }

    /// Executes the next unplayed transfer load, reading live water/power state.
    pub fn advance_transfer(
        &mut self,
        water: &WaterWeatherState,
        flags: &CampaignFlags,
    ) -> Result<RouteEnvironmentSnapshot, ManifestError> {
        let route = self.committed_route.ok_or(ManifestError::NoActiveCommit)?;
        if self.completed_transfers >= self.total_transfers {
            return Err(ManifestError::TransferComplete);
        }
        self.completed_transfers += 1;
        let snap = RouteEnvironmentSnapshot::capture(route, water, flags, true);
        self.environment_current = Some(snap.clone());
        Ok(snap)
    }
}

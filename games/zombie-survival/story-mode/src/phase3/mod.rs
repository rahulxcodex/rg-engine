//! Phase 3 — A receipt that never sailed (M09–M12, S07–S08, B02, B10).
use crate::{
    mission::MissionDef,
    systems::opening::{Stop, phase_missions},
};

pub(crate) const ROUTE: &str = include_str!("../../data/phase3/route.json");
pub(crate) const JOBS: &str = include_str!("../../data/phase3/jobs.json");

pub fn missions() -> Vec<MissionDef> {
    let stops: Vec<Stop> = serde_json::from_str(ROUTE).unwrap_or_default();
    phase_missions(
        &stops,
        &[
            (
                9,
                "No wake",
                &["K2", "L1", "L2"],
                [10, 15, 20, 10],
                "fixed_moorings",
                "beached",
                "reeds",
                "Return with cargo to the nearest pier.",
            ),
            (
                10,
                "In the hold",
                &["L2", "L3"],
                [10, 20, 20, 10],
                "line_launcher",
                "pulled_under",
                "locker",
                "Climb from the dry engine room with the book.",
            ),
            (
                11,
                "Six feet of clearance",
                &["L3", "L4"],
                [15, 15, 20, 15],
                "lock_refuge",
                "float_broken",
                "dial",
                "Read the float from the stairs.",
            ),
            (
                12,
                "The ferry stands still",
                &["L4", "L2"],
                [10, 15, 25, 10],
                "safe_ferry",
                "chain_snapped",
                "section2",
                "Use the pontoon inspection walkway.",
            ),
        ],
    )
}

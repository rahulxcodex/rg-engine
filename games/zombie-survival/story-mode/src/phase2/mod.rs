//! Phase 2 — Brass and carbon (M05–M08, S05–S06, B01).
use crate::{
    mission::MissionDef,
    systems::opening::{Stop, phase_missions},
};

pub(crate) const ROUTE: &str = include_str!("../../data/phase2/route.json");
pub(crate) const JOBS: &str = include_str!("../../data/phase2/jobs.json");

pub fn missions() -> Vec<MissionDef> {
    let stops: Vec<Stop> = serde_json::from_str(ROUTE).unwrap_or_default();
    phase_missions(
        &stops,
        &[
            (
                5,
                "A bell with no rope",
                &["I3", "J2", "K1"],
                [10, 15, 20, 10],
                "pipe_striker",
                "tunnel_full",
                "token",
                "Climb the fixed ladder to the ticket office.",
            ),
            (
                6,
                "Uncoupled",
                &["K1", "K2"],
                [15, 20, 20, 15],
                "rail_shuttle",
                "coach_stalled",
                "coach",
                "Take the yard tug around the north loop.",
            ),
            (
                7,
                "Blue pencil",
                &["K3", "K4"],
                [15, 15, 20, 10],
                "switch_key",
                "spotted",
                "call",
                "Follow the dropped route punch to the phone.",
            ),
            (
                8,
                "Mind the gap",
                &["K4", "K2"],
                [10, 20, 25, 15],
                "freight_travel",
                "between_cars",
                "perch",
                "Return to the perch with the points set.",
            ),
        ],
    )
}

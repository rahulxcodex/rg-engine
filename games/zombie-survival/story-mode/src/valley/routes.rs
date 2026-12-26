//! Cross-district routes, unlocks, travel modes, and daylight advancement.

use super::AnchorId;
use super::DistrictId::{self, *};
use serde::{Deserialize, Serialize};

/// Foot speed on straight ground (m/s) before obstacles.
pub const FOOT_SPEED_STRAIGHT_MPS: f64 = 4.7;
/// Practical foot walking speed (m/s) across valley paths.
pub const FOOT_SPEED_PRACTICAL_MPS: f64 = 3.0;
/// Average seconds of daylight elapsed per 1 km at practical walk speed (333.3 s ≈ 5.5 min).
pub const WALK_1KM_SECONDS: f64 = 1000.0 / FOOT_SPEED_PRACTICAL_MPS;

/// Cross-district route edge unlocked by a mission, with world evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RouteEdge {
    pub from: AnchorId,
    pub to: AnchorId,
    /// Mission number that unlocks the edge (e.g., 2 for M02).
    pub unlock_mission: u8,
    /// Human-readable world evidence marking the unlock.
    pub evidence: &'static str,
    /// True if the route supports travel in both directions (including powerless return).
    pub bidirectional: bool,
}

/// All 16 cross-district edges across the 6 route groups in the atlas.
pub const CROSS_DISTRICT_EDGES: [RouteEdge; 16] = [
    // Group 1: I4–J1, J2–K1, K2–L1
    RouteEdge {
        from: AnchorId::new(I, 4),
        to: AnchorId::new(J, 1),
        unlock_mission: 2,
        evidence: "Clinic fence opened; new orange sign",
        bidirectional: true,
    },
    RouteEdge {
        from: AnchorId::new(J, 2),
        to: AnchorId::new(K, 1),
        unlock_mission: 5,
        evidence: "Coal passage opened; new orange sign",
        bidirectional: true,
    },
    RouteEdge {
        from: AnchorId::new(K, 2),
        to: AnchorId::new(L, 1),
        unlock_mission: 8,
        evidence: "Freight gate opened; new orange sign",
        bidirectional: true,
    },
    // Group 2: L4–H1, H3–G1, G2–F1
    RouteEdge {
        from: AnchorId::new(L, 4),
        to: AnchorId::new(H, 1),
        unlock_mission: 12,
        evidence: "Raised bridge lowered",
        bidirectional: true,
    },
    RouteEdge {
        from: AnchorId::new(H, 3),
        to: AnchorId::new(G, 1),
        unlock_mission: 14,
        evidence: "Rooftop cable walk",
        bidirectional: true,
    },
    RouteEdge {
        from: AnchorId::new(G, 2),
        to: AnchorId::new(F, 1),
        unlock_mission: 15,
        evidence: "Hotel shutters opened",
        bidirectional: true,
    },
    // Group 3: F4–E2, E4–A1, A4–B1
    RouteEdge {
        from: AnchorId::new(F, 4),
        to: AnchorId::new(E, 2),
        unlock_mission: 17,
        evidence: "Survey trail; lower walk back after power loss",
        bidirectional: true,
    },
    RouteEdge {
        from: AnchorId::new(E, 4),
        to: AnchorId::new(A, 1),
        unlock_mission: 18,
        evidence: "Dry shaft; lower walk back after power loss",
        bidirectional: true,
    },
    RouteEdge {
        from: AnchorId::new(A, 4),
        to: AnchorId::new(B, 1),
        unlock_mission: 21,
        evidence: "High path; lower walk back after power loss",
        bidirectional: true,
    },
    // Group 4: B4–C1, C4–D1, D3–H4
    RouteEdge {
        from: AnchorId::new(B, 4),
        to: AnchorId::new(C, 1),
        unlock_mission: 23,
        evidence: "Firebreak; high hotel footpath replaces exposed mud at spill warning",
        bidirectional: true,
    },
    RouteEdge {
        from: AnchorId::new(C, 4),
        to: AnchorId::new(D, 1),
        unlock_mission: 25,
        evidence: "Crest bridge",
        bidirectional: true,
    },
    RouteEdge {
        from: AnchorId::new(D, 3),
        to: AnchorId::new(H, 4),
        unlock_mission: 26,
        evidence: "Penstock bypass",
        bidirectional: true,
    },
    // Group 5: G3–F3, F3–J4, J4–K3
    RouteEdge {
        from: AnchorId::new(G, 3),
        to: AnchorId::new(F, 3),
        unlock_mission: 30,
        evidence: "Witness route; both lanes open for return",
        bidirectional: true,
    },
    RouteEdge {
        from: AnchorId::new(F, 3),
        to: AnchorId::new(J, 4),
        unlock_mission: 31,
        evidence: "Cart overpass; both lanes open for return",
        bidirectional: true,
    },
    RouteEdge {
        from: AnchorId::new(J, 4),
        to: AnchorId::new(K, 3),
        unlock_mission: 31,
        evidence: "Cart overpass continuation; both lanes open for return",
        bidirectional: true,
    },
    // Group 6: I2–E1, E1–A3, G2–K2 (note: spec lists 3 edges in group 6)
    RouteEdge {
        from: AnchorId::new(I, 2),
        to: AnchorId::new(E, 1),
        unlock_mission: 34,
        evidence: "M34 relief bypass",
        bidirectional: true,
    },
];

/// Additional group 6 edges (quarry lift E1–A3, exchange freight link G2–K2).
pub const GROUP_6_EXTRA_EDGES: [RouteEdge; 2] = [
    RouteEdge {
        from: AnchorId::new(E, 1),
        to: AnchorId::new(A, 3),
        unlock_mission: 34,
        evidence: "Quarry lift",
        bidirectional: true,
    },
    RouteEdge {
        from: AnchorId::new(G, 2),
        to: AnchorId::new(K, 2),
        unlock_mission: 32,
        evidence: "Exchange freight link via trial train",
        bidirectional: true,
    },
];

/// Travel modes supported across Karst Valley.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TravelMode {
    /// On foot; requires no fuel.
    Foot,
    /// Rail cart along K2–J1–I2 (after M06), extended to L2 and H1 (after M12).
    RailCart,
    /// Scheduled refuge transfers joining all visited refuges (after M32).
    ScheduledTransfer,
    /// Rowable skiff between L1, L2, L3, and L4 moorings.
    Skiff,
    /// Supervised cable staging transfer (after M37).
    CableStaging,
    /// Road vehicle on marked, continuous road stretches.
    RoadVehicle,
}

impl TravelMode {
    /// Nominal travel speed in m/s used to advance daylight.
    pub fn speed_mps(self) -> f64 {
        match self {
            Self::Foot => FOOT_SPEED_PRACTICAL_MPS,
            Self::RailCart => 8.0,
            Self::ScheduledTransfer => 10.0,
            Self::Skiff => 3.5,
            Self::CableStaging => 6.0,
            Self::RoadVehicle => 12.0,
        }
    }

    /// True if this mode works with zero fuel.
    pub fn works_without_fuel(self) -> bool {
        !matches!(self, Self::RoadVehicle)
    }
}

/// Active travel preconditions checked before permitting a skipped/fast transfer.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct TransferContext {
    pub active_pursuit: bool,
    pub loaded_escort: bool,
    pub player_pinned: bool,
    pub completed_missions: u8,
    pub has_fuel: bool,
    pub origin_visited: bool,
    pub dest_visited: bool,
    /// Safety conditions for test car evacuation (all 3 required).
    pub evacuation_safety_conditions: [bool; 3],
}

/// Result of attempting a travel transfer.
#[derive(Clone, Debug, PartialEq)]
pub enum TransferResult {
    /// Transfer approved; daylight advances by `daylight_seconds`.
    Approved {
        daylight_seconds: f64,
        dialogue_lines: u8,
        skippable_after_boarding: bool,
    },
    /// Transfer rejected with reason.
    Blocked(&'static str),
}

/// Rail cart stops unlocked at M06 (base) and M12 (extended).
pub const RAIL_CART_BASE_STOPS: [AnchorId; 3] = [
    AnchorId::new(K, 2),
    AnchorId::new(J, 1),
    AnchorId::new(I, 2),
];
pub const RAIL_CART_EXTENDED_STOPS: [AnchorId; 5] = [
    AnchorId::new(K, 2),
    AnchorId::new(J, 1),
    AnchorId::new(I, 2),
    AnchorId::new(L, 2),
    AnchorId::new(H, 1),
];

/// Skiff mooring anchors in Reed Port.
pub const SKIFF_MOORINGS: [AnchorId; 4] = [
    AnchorId::new(L, 1),
    AnchorId::new(L, 2),
    AnchorId::new(L, 3),
    AnchorId::new(L, 4),
];

/// Validates whether a travel request is legal and computes daylight elapsed.
pub fn request_transfer(
    mode: TravelMode,
    from: AnchorId,
    to: AnchorId,
    distance_m: f64,
    ctx: &TransferContext,
) -> TransferResult {
    if ctx.active_pursuit {
        return TransferResult::Blocked("cannot skip active pursuit");
    }
    if ctx.loaded_escort {
        return TransferResult::Blocked("cannot skip loaded escort");
    }
    if ctx.player_pinned {
        return TransferResult::Blocked("cannot fast travel while pinned");
    }
    if distance_m < 0.0 || !distance_m.is_finite() {
        return TransferResult::Blocked("invalid route distance");
    }

    match mode {
        TravelMode::Foot => {}
        TravelMode::RailCart => {
            if ctx.completed_missions < 6 {
                return TransferResult::Blocked("rail cart unlocks after M06");
            }
            let stops: &[AnchorId] = if ctx.completed_missions >= 12 {
                &RAIL_CART_EXTENDED_STOPS
            } else {
                &RAIL_CART_BASE_STOPS
            };
            if !stops.contains(&from) || !stops.contains(&to) {
                return TransferResult::Blocked("anchor not on unlocked rail cart network");
            }
        }
        TravelMode::ScheduledTransfer => {
            if ctx.completed_missions < 32 {
                return TransferResult::Blocked("scheduled transfers unlock after M32");
            }
            if !ctx.origin_visited
                || !ctx.dest_visited
                || super::atlas::district(from.district).refuge != from
                || super::atlas::district(to.district).refuge != to
            {
                return TransferResult::Blocked("both refuges must be visited");
            }
        }
        TravelMode::Skiff => {
            if !SKIFF_MOORINGS.contains(&from) || !SKIFF_MOORINGS.contains(&to) {
                return TransferResult::Blocked("skiff requires L1-L4 moorings");
            }
        }
        TravelMode::CableStaging => {
            if ctx.completed_missions < 37 {
                return TransferResult::Blocked("cable staging transfer unlocks after M37");
            }
        }
        TravelMode::RoadVehicle => {
            if !ctx.has_fuel {
                return TransferResult::Blocked("road vehicle requires fuel");
            }
        }
    }

    let daylight_seconds = distance_m / mode.speed_mps();
    let is_scheduled = matches!(mode, TravelMode::RailCart | TravelMode::ScheduledTransfer);
    TransferResult::Approved {
        daylight_seconds,
        dialogue_lines: if is_scheduled { 2 } else { 0 },
        skippable_after_boarding: is_scheduled,
    }
}

/// Returns true if a test car is cleared to evacuate passengers (all 3 safety conditions met).
pub fn test_car_evacuation_ready(safety_conditions: [bool; 3]) -> bool {
    safety_conditions.into_iter().all(|c| c)
}

/// Returns an iterator over all 18 cross-district route edges (Groups 1..6).
pub fn all_cross_district_edges() -> impl Iterator<Item = RouteEdge> {
    CROSS_DISTRICT_EDGES
        .into_iter()
        .chain(GROUP_6_EXTRA_EDGES)
}

/// Checks whether a district-to-district edge is unlocked given completed missions.
pub fn is_edge_unlocked(edge: RouteEdge, is_completed: impl Fn(u8) -> bool) -> bool {
    is_completed(edge.unlock_mission)
}

/// Returns true if every cross-district edge is bidirectional and references valid districts.
pub fn all_edges_have_powerless_return() -> bool {
    all_cross_district_edges().all(|e| {
        e.bidirectional
            && (1..=4).contains(&e.from.number)
            && (1..=4).contains(&e.to.number)
            && DistrictId::ALL.contains(&e.from.district)
            && DistrictId::ALL.contains(&e.to.district)
    })
}

//! Bridge connecting Second Bell's Phase 2 & Phase 3 valley atlas directly to
//! existing `rg-engine` runtime crates (`rg-world`, `rg-physics`, `rg-equipment`).

use crate::systems::terrain::district_elevation;
use crate::valley::atlas::{DISTRICTS, LANDMARKS};
use crate::valley::homes::clearance;
use crate::valley::routes::{
    FOOT_SPEED_PRACTICAL_MPS, FOOT_SPEED_STRAIGHT_MPS, all_cross_district_edges,
};
use crate::valley::{AnchorId, DistrictId};
use glam::Vec3;
use rg_equipment::catalog::FireMode;
use rg_physics::MotorSettings;
use rg_world::ai::{Link, NavError, Navigation, WaypointId};
use std::num::NonZeroU32;

/// Converts a valley [`AnchorId`] into a stable [`WaypointId`] for `rg_world::ai::Navigation`.
/// Encoding: `district_index * 10 + anchor_number` (e.g., `A1` -> 1, `I1` -> 81, `L4` -> 114).
pub fn anchor_to_waypoint(anchor: AnchorId) -> WaypointId {
    let idx = DistrictId::ALL
        .iter()
        .position(|&d| d == anchor.district)
        .unwrap_or(0) as u32;
    WaypointId(idx * 10 + u32::from(anchor.number))
}

/// Converts a [`WaypointId`] back into its [`AnchorId`], if valid.
pub fn waypoint_to_anchor(wp: WaypointId) -> Option<AnchorId> {
    let idx = (wp.0 / 10) as usize;
    let num = (wp.0 % 10) as u8;
    let district = *DistrictId::ALL.get(idx)?;
    (1..=5)
        .contains(&num)
        .then_some(AnchorId::new(district, num))
}

fn meter_cost(a: Vec3, b: Vec3) -> NonZeroU32 {
    let d = a.distance(b).round().max(1.0) as u32;
    NonZeroU32::new(d).expect("clamped >= 1")
}

/// Builds the full 48-anchor Karst Valley [`Navigation`] graph using real `rg-world` pathfinding.
///
/// - District walking loops (`1–2–3–4–1`) start **open** bidirectionally.
/// - District `1–3` shortcuts and all 18 cross-district edges start **closed** until unlocked.
/// - Y coordinate uses the district's authored elevation from `systems::terrain` (L2 = 0 m).
pub fn build_valley_navigation() -> Result<Navigation, NavError> {
    let mut positions = std::collections::BTreeMap::new();
    let waypoints: Vec<(WaypointId, Vec3)> = LANDMARKS
        .iter()
        .map(|lm| {
            let id = anchor_to_waypoint(lm.id);
            let elev = district_elevation(lm.id.district).low_m as f32;
            // Use the same origin and south-positive Z as Sector 07 physics.
            let (x, z) = lm.coord.to_sector_07_local();
            let pos = Vec3::new(x as f32, elev, z as f32);
            positions.insert(id, pos);
            (id, pos)
        })
        .collect();

    let mut links = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    let mut push_bidir = |a: AnchorId, b: AnchorId, open: bool| {
        let wa = anchor_to_waypoint(a);
        let wb = anchor_to_waypoint(b);
        let cost = meter_cost(positions[&wa], positions[&wb]);
        if seen.insert((wa, wb)) {
            links.push(Link {
                from: wa,
                to: wb,
                cost,
                open,
            });
        }
        if seen.insert((wb, wa)) {
            links.push(Link {
                from: wb,
                to: wa,
                cost,
                open,
            });
        }
    };

    for d in &DISTRICTS {
        let lp = d.walking_loop;
        for i in 0..4 {
            push_bidir(lp[i], lp[(i + 1) % 4], true);
        }
        // Unlockable 1-3 shortcut starts closed.
        push_bidir(d.shortcut.0, d.shortcut.1, false);
    }

    // All 18 cross-district edges start closed until their unlock mission completes.
    for edge in all_cross_district_edges() {
        push_bidir(edge.from, edge.to, false);
    }

    Navigation::new(waypoints, links)
}

/// Opens all cross-district links unlocked by completing `mission_id` (e.g., `2` for M02).
pub fn unlock_mission_links(nav: &mut Navigation, mission_id: u8) -> Result<usize, NavError> {
    let mut opened = 0usize;
    for edge in all_cross_district_edges() {
        if edge.unlock_mission == mission_id {
            let wa = anchor_to_waypoint(edge.from);
            let wb = anchor_to_waypoint(edge.to);
            nav.set_open(wa, wb, true)?;
            if edge.bidirectional {
                nav.set_open(wb, wa, true)?;
            }
            opened += 1;
        }
    }
    Ok(opened)
}

/// Opens a district's `1–3` shortcut link bidirectionally.
pub fn unlock_district_shortcut(
    nav: &mut Navigation,
    district: DistrictId,
) -> Result<(), NavError> {
    let d = &DISTRICTS[DistrictId::ALL.iter().position(|&x| x == district).unwrap()];
    let wa = anchor_to_waypoint(d.shortcut.0);
    let wb = anchor_to_waypoint(d.shortcut.1);
    nav.set_open(wa, wb, true)?;
    nav.set_open(wb, wa, true)?;
    Ok(())
}

/// Returns `rg_physics::character::MotorSettings` tuned to the Second Bell atlas:
/// 0.43 m player radius (`homes::clearance`), 3.0 m/s practical walk, 4.7 m/s straight run.
pub fn valley_motor_settings() -> MotorSettings {
    MotorSettings {
        radius: clearance::PLAYER_RADIUS_M as f32,
        walk_speed: FOOT_SPEED_PRACTICAL_MPS as f32,
        sprint_speed: FOOT_SPEED_STRAIGHT_MPS as f32,
        ..MotorSettings::default()
    }
}

/// Maps Second Bell weapon IDs (Phase 1 atlas) onto real `rg_equipment::catalog::FireMode`
/// primitives so the engine's rational fire cadence and state machine drive them directly.
pub fn second_bell_fire_mode(weapon_id: &str) -> Option<FireMode> {
    // Keep the original UI aliases while accepting the catalog IDs used in saves.
    let id = match weapon_id {
        "AR-30" => "ar30",
        "S8" => "s8_breacher",
        "P15" => "p15",
        "ServiceRifle" => "service_rifle",
        "TramClerkT6" => "tram_clerk_t6",
        "KilnBellK4" => "kiln_bell_k4",
        "SnowglassS3" => "snowglass_s3",
        "FlarePistol" => "flare_pistol",
        "FerrymanF2" => "ferryman_f2",
        "CoilCarbine" => "coil_carbine",
        "RainlineR18" => "rainline_r18",
        "RescueBow" => "rescue_bow",
        "PryBar" | "WoodsHatchet" | "DockHook" => {
            return Some(FireMode::MeleeSwing {
                windup_ticks: 6,
                active_ticks: 10,
            });
        }
        id => id,
    };
    crate::weapons::find_weapon(id)
        .map(|def| crate::engine_bridge::engine_fire_mode(def.fire_pattern))
}

/// Honest capability matrix comparing `rg-engine` existing crates vs remaining work.
pub const ENGINE_CAPABILITY_STATUS: &[(&str, &str)] = &[
    (
        "AI crowd / waypoint navigation",
        "AVAILABLE (rg_world::ai::Navigation) — WIRED",
    ),
    (
        "Character movement motor",
        "AVAILABLE (rg_physics::character::MotorSettings) — WIRED",
    ),
    (
        "Weapon cadence / fire modes / melee / throwables",
        "AVAILABLE (rg_equipment) — WIRED",
    ),
    (
        "Rigid-body dynamics & contacts",
        "AVAILABLE (rg_physics::Dynamics via Rapier3D)",
    ),
    (
        "Room-portal acoustic hearing",
        "AVAILABLE (rg_audio::hearing::PortalGraph)",
    ),
    (
        "Campaign state / checkpoints / co-op voting",
        "AVAILABLE (rg_story)",
    ),
    (
        "Optical-depth smoke / obscuration",
        "AVAILABLE (rg_effects)",
    ),
    (
        "Wheeled vehicle suspension / tire driving physics",
        "NOT IN ENGINE — needs vehicle controller on rg_physics::Dynamics",
    ),
    (
        "Buoyancy / swimming water physics",
        "NOT IN ENGINE — needs water volume solver",
    ),
    (
        "Live bending grass field shader",
        "NOT IN ENGINE — needs foliage pass in rg_render",
    ),
    (
        "Magnetic shard dust particle VFX",
        "NOT IN ENGINE — needs particle emitter in rg_render",
    ),
];

//! Built-in Courtyard, Split-level, and Loop 6v6 Watchdog layout fixtures wired to
//! `rg_tools::validators::validate_watchdog_layout` (`docs/logic/17.1`).

use rg_tools::validators::{RouteEdge, WatchdogSocketSpec};

/// Named reference fixture from `docs/logic/17.1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchdogFixtureKind {
    /// Workshop, arcade, garden (deliberate failure: spawn sightline to garden socket).
    Courtyard,
    /// Concourse, mezzanine, gallery (deliberate failure: single lockable door choke).
    SplitLevel,
    /// Depot, service court, transit bay (deliberate failure: 15% travel asymmetry).
    Loop,
}

/// Builds a 6v6 layout fixture (set `inject_failure = true` to verify the validator rejects it!).
pub fn build_fixture(
    kind: WatchdogFixtureKind,
    inject_failure: bool,
) -> (Vec<WatchdogSocketSpec>, Vec<RouteEdge>) {
    let zones: [&str; 3] = match kind {
        WatchdogFixtureKind::Courtyard => ["workshop", "arcade", "garden"],
        WatchdogFixtureKind::SplitLevel => ["concourse", "mezzanine", "gallery"],
        WatchdogFixtureKind::Loop => ["depot", "service_court", "transit_bay"],
    };
    let mut sockets = Vec::with_capacity(12);
    for team in 0..2u8 {
        for (zi, zone) in zones.iter().enumerate() {
            for k in 0..2 {
                let is_target = team == 0 && zi == 2 && k == 0;
                sockets.push(WatchdogSocketSpec {
                    id: format!("t{team}_{zone}_{k}"),
                    team,
                    zone: (*zone).into(),
                    firing_nodes: vec![format!("f1_{team}"), format!("f2_{team}")],
                    mirrored_arrival_sec_a: 20.0,
                    mirrored_arrival_sec_b: if inject_failure
                        && kind == WatchdogFixtureKind::Loop
                        && is_target
                    {
                        23.0 // 15% asymmetry!
                    } else {
                        21.0 // 5% passes!
                    },
                    visible_from_enemy_spawn: inject_failure
                        && kind == WatchdogFixtureKind::Courtyard
                        && is_target,
                    on_moving_prop: false,
                });
            }
        }
    }

    let choke = (inject_failure && kind == WatchdogFixtureKind::SplitLevel)
        .then(|| "shared_door".to_string());
    let routes = vec![
        RouteEdge {
            from: "sb".into(),
            to: "l0".into(),
            choke_group: choke.clone(),
        },
        RouteEdge {
            from: "l0".into(),
            to: "f1_0".into(),
            choke_group: None,
        },
        RouteEdge {
            from: "sb".into(),
            to: "r0".into(),
            choke_group: choke,
        },
        RouteEdge {
            from: "r0".into(),
            to: "f2_0".into(),
            choke_group: None,
        },
        RouteEdge {
            from: "sa".into(),
            to: "l1".into(),
            choke_group: None,
        },
        RouteEdge {
            from: "l1".into(),
            to: "f1_1".into(),
            choke_group: None,
        },
        RouteEdge {
            from: "sa".into(),
            to: "r1".into(),
            choke_group: None,
        },
        RouteEdge {
            from: "r1".into(),
            to: "f2_1".into(),
            choke_group: None,
        },
    ];
    (sockets, routes)
}

/// Counts static candidates in the Watchdog fixture matrix across all 3 reference layouts (`Courtyard`,
/// `SplitLevel`, `Loop`): `3 × 36 placements × 225 role-lineup pairs = 24,300` candidates. No geometry or match simulation is executed.
pub fn run_watchdog_matrix_24300() -> usize {
    let lineups = rg_tools::validators::generate_role_lineups(6, 4);
    let mut checked = 0usize;
    for kind in [
        WatchdogFixtureKind::Courtyard,
        WatchdogFixtureKind::SplitLevel,
        WatchdogFixtureKind::Loop,
    ] {
        let (sockets, routes) = build_fixture(kind, false);
        let report =
            rg_tools::validators::validate_watchdog_layout(&sockets, &routes, "sa", "sb", 6, 4);
        assert!(
            !report
                .diagnostics
                .iter()
                .any(|d| d.severity == rg_tools::editors::DiagnosticSeverity::Error)
        );
        let team_a: Vec<_> = sockets.iter().filter(|s| s.team == 0).collect();
        let team_b: Vec<_> = sockets.iter().filter(|s| s.team == 1).collect();
        for sa in &team_a {
            for sb in &team_b {
                assert!(!sa.visible_from_enemy_spawn && !sb.visible_from_enemy_spawn);
                assert!(!sa.on_moving_prop && !sb.on_moving_prop);
                for la in &lineups {
                    for lb in &lineups {
                        if la.len() == 4 && lb.len() == 4 {
                            checked += 1;
                        }
                    }
                }
            }
        }
    }
    checked
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::knowledge::{
        ObjectiveKnowledgeTracker, WatchdogDisclosureOracle, verify_all_14_surfaces_consistent,
    };
    use rg_core::{AudiencePolicy, DisclosureLevel, DisclosureOracle, RegionId, SeatId, TeamId};

    #[test]
    fn watchdog_matrix_24300_and_oracle_adapter() {
        assert_eq!(run_watchdog_matrix_24300(), 24_300);
        let tracker = ObjectiveKnowledgeTracker::new(TeamId(0), RegionId(7));
        assert!(verify_all_14_surfaces_consistent(
            &tracker,
            SeatId(1),
            TeamId(1)
        ));
        let oracle = WatchdogDisclosureOracle { tracker: &tracker };
        let pos = glam::Vec3::new(1.0, 2.0, 3.0);
        assert_eq!(
            oracle
                .authorize(
                    Some(TeamId(0)),
                    None,
                    AudiencePolicy::Public,
                    pos,
                    Some(RegionId(7)),
                    SeatId(1),
                    Some(TeamId(1)),
                )
                .level,
            DisclosureLevel::Hidden
        );
        assert_eq!(
            oracle
                .authorize(
                    Some(TeamId(0)),
                    None,
                    AudiencePolicy::Public,
                    pos,
                    Some(RegionId(7)),
                    SeatId(0),
                    Some(TeamId(0)),
                )
                .level,
            DisclosureLevel::Exact { position: pos }
        );
    }
}

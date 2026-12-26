//! Regression scenarios for learned pursuit and bounded shared navigation.
use glam::Vec3;
use rg_world::ai::{
    Goal, Guard, Link, NavError, NavMesh, NavPoly, NavPortal, Navigation, WaypointId as W,
};
use std::num::NonZeroU32;

fn graph(edges: &[(u32, u32, u32)]) -> Navigation {
    Navigation::new(
        (0..6).map(|id| (W(id), Vec3::X * id as f32)),
        edges.iter().map(|&(a, b, cost)| Link {
            from: W(a),
            to: W(b),
            cost: NonZeroU32::new(cost).unwrap(),
            open: true,
        }),
    )
    .unwrap()
}

#[test]
fn field_shares_work_until_an_actual_edit() {
    let mut nav = graph(&[(0, 1, 2), (1, 3, 3), (0, 3, 10), (2, 1, 1), (3, 4, 1)]);
    assert_eq!(
        nav.flow_field(W(3), 3).unwrap_err(),
        NavError::BudgetExhausted
    );
    let field = nav.flow_field(W(3), 4).unwrap();
    assert_eq!(field.next_step(W(0)), Some(W(1)));
    assert_eq!(field.cost(W(0)), Some(5));
    assert_eq!(field.cost(W(2)), Some(4));
    assert_eq!(field.next_step(W(3)), None);
    assert_eq!(field.cost(W(3)), Some(0));
    assert_eq!(field.cost(W(4)), None);
    nav.set_open(W(1), W(3), true).unwrap();
    assert!(nav.flow_field(W(4), 0).is_err());
    assert!(nav.flow_field(W(3), 0).is_ok());
    nav.set_open(W(1), W(3), false).unwrap();
    assert!(nav.flow_field(W(3), 0).is_err());
    let field = nav.flow_field(W(3), 2).unwrap();
    assert_eq!(field.cost(W(0)), Some(10));
    assert_eq!(field.next_step(W(0)), Some(W(3)));
    assert_eq!(field.cost(W(2)), None);
}

#[test]
fn fields_match_independent_routes_on_every_directed_three_node_graph() {
    let edges = [
        (0, 1, 1),
        (1, 0, 4),
        (0, 2, 6),
        (2, 0, 2),
        (1, 2, 3),
        (2, 1, 1),
    ];
    for mask in 0..64 {
        let selected: Vec<_> = edges
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, e)| *e)
            .collect();
        let mut nav = graph(&selected);
        for goal in 0..3 {
            for start in 0..3 {
                let route = nav.route(W(start), W(goal), 3).unwrap();
                let expected = route.map(|path| {
                    path.windows(2)
                        .map(|pair| {
                            let edge = selected
                                .iter()
                                .find(|&&(a, b, _)| W(a) == pair[0] && W(b) == pair[1])
                                .unwrap();
                            u64::from(edge.2)
                        })
                        .sum::<u64>()
                });
                assert_eq!(nav.flow_field(W(goal), 3).unwrap().cost(W(start)), expected);
            }
        }
    }
}

#[test]
fn learns_directional_exits_without_turning_guesses_into_sightings() {
    let mut nav = graph(&[
        (0, 1, 1),
        (1, 2, 1),
        (2, 3, 1),
        (3, 1, 1),
        (1, 4, 1),
        (4, 0, 1),
    ]);
    let mut guard = Guard::new(W(5), NonZeroU32::new(10).unwrap());
    for (tick, at) in [0, 1, 2, 3, 1, 4].into_iter().cycle().take(20).enumerate() {
        guard.observe_sight(tick as u64, W(at), &nav);
    }
    assert_eq!(guard.search_goal(19, &nav), Goal::Investigate(W(1)));
    assert_eq!(guard.search_goal(20, &nav), Goal::Investigate(W(2)));
    assert_eq!(guard.goal(20), Goal::Investigate(W(1)));
    nav.set_open(W(1), W(2), false).unwrap();
    assert_eq!(guard.search_goal(21, &nav), Goal::Investigate(W(1)));
    nav.set_open(W(1), W(2), true).unwrap();
    guard.observe_sight(22, W(3), &nav);
    guard.observe_sight(23, W(1), &nav);
    assert_eq!(guard.search_goal(24, &nav), Goal::Investigate(W(4)));
    assert_eq!(guard.search_goal(33, &nav), Goal::Patrol(W(5)));
    guard.observe_sight(34, W(1), &nav);
    assert_eq!(guard.search_goal(35, &nav), Goal::Investigate(W(1)));
}

#[test]
fn ignores_gaps_and_adapts_to_changed_habits() {
    let nav = graph(&[(0, 1, 1), (1, 0, 1), (0, 2, 1), (2, 0, 1)]);
    let mut guard = Guard::new(W(5), NonZeroU32::new(10).unwrap());
    for (i, at) in [0, 1].into_iter().cycle().take(13).enumerate() {
        guard.observe_sight(i as u64 * 2, W(at), &nav);
    }
    assert_eq!(guard.search_goal(25, &nav), Goal::Investigate(W(0)));
    for (i, at) in [1, 0].into_iter().cycle().take(20).enumerate() {
        guard.observe_sight(25 + i as u64, W(at), &nav);
    }
    assert_eq!(guard.search_goal(45, &nav), Goal::Investigate(W(1)));
    for (i, at) in [2, 0].into_iter().cycle().take(20).enumerate() {
        guard.observe_sight(46 + i as u64, W(at), &nav);
    }
    assert_eq!(guard.search_goal(66, &nav), Goal::Investigate(W(2)));
    guard.clear_sight();
    assert_eq!(guard.search_goal(66, &nav), Goal::Patrol(W(5)));
}

#[test]
fn superseded_mesh_entries_do_not_spend_expansions() {
    let poly = |links: &[(usize, f32)]| NavPoly {
        center: Vec3::ZERO,
        revision: 0,
        portals: links
            .iter()
            .map(|&(neighbor, penalty)| NavPortal {
                neighbor,
                penalty,
                left: [0., 0.],
                right: [0., 0.],
            })
            .collect(),
    };
    let mesh = NavMesh {
        polys: vec![
            poly(&[(1, 3.), (2, 1.)]),
            poly(&[(3, 2.)]),
            poly(&[(1, 1.)]),
            poly(&[(4, 1.)]),
            poly(&[]),
        ],
        revision: 0,
    };
    let solve = |goal, budget| {
        mesh.find_path(Vec3::ZERO, Vec3::ZERO, 0, goal, 1., budget)
            .unwrap()
    };
    assert!(!solve(2, 0).complete);
    assert!(!solve(4, 3).complete);
    let path = solve(4, 4);
    assert!(path.complete);
    assert_eq!(path.corridor, [0, 2, 1, 3, 4]);
}

#[test]
fn sparse_or_split_evidence_abstains_and_fresh_hearing_overrides_a_guess() {
    use rg_audio::{HearingStimulus, HearingStimulusClass};
    use rg_core::RegionId;
    let nav = graph(&[(0, 1, 1), (1, 0, 1), (0, 2, 1), (2, 0, 1)]);
    let mut guard = Guard::new(W(5), NonZeroU32::new(20).unwrap());
    for (i, at) in [0, 1, 0, 1, 0].into_iter().enumerate() {
        guard.observe_sight(i as u64, W(at), &nav);
    }
    assert_eq!(guard.search_goal(5, &nav), Goal::Investigate(W(0)));
    // A gap breaks approach context. The two exits are equally common.
    for (i, at) in [0, 2, 0, 2, 0].into_iter().enumerate() {
        guard.observe_sight(6 + i as u64, W(at), &nav);
    }
    guard.observe_sight(12, W(0), &nav);
    assert_eq!(guard.search_goal(13, &nav), Goal::Investigate(W(0)));
    for (i, at) in [0, 2, 0, 2, 0, 2, 0].into_iter().enumerate() {
        guard.observe_sight(14 + i as u64, W(at), &nav);
    }
    assert_eq!(guard.search_goal(21, &nav), Goal::Investigate(W(2)));
    guard.observe_hearing(
        21,
        HearingStimulus {
            tick: 21,
            class: HearingStimulusClass::Movement,
            region: Some(RegionId(1)),
            approx_position: Some(Vec3::ZERO),
            uncertainty_radius_m: 1.,
            margin_db_quantized: 3,
            region_only: true,
        },
        &nav,
        |_| Some(W(3)),
    );
    assert_eq!(guard.search_goal(21, &nav), Goal::Investigate(W(3)));
}

//! Logical match checks only. Sight and path inputs are injected, not geometry measurements.
use rg_core::{RegionId, SeatId, TeamId};
use rg_effects::abilities::{RoleId, RosterSelector};
use rg_modes::spawn::RespawnQueue;
use rg_tools::validators::{generate_role_lineups, validate_watchdog_layout};
use rg_watchdog::fixtures::{WatchdogFixtureKind, build_fixture};
use rg_watchdog::knowledge::{DisclosureSurface, ObjectiveKnowledge, ObjectiveKnowledgeTracker};
use rg_watchdog::round::PrivateSocketVote;

#[test]
fn private_selection_and_first_shot_for_every_reference_pair() {
    let lineups = generate_role_lineups(RoleId::ALL.len(), 4);
    let mut checked = 0;
    for kind in [
        WatchdogFixtureKind::Courtyard,
        WatchdogFixtureKind::SplitLevel,
        WatchdogFixtureKind::Loop,
    ] {
        let (sockets, routes) = build_fixture(kind, false);
        let report = validate_watchdog_layout(&sockets, &routes, "sa", "sb", 6, 4);
        assert_eq!(report.candidate_rule_cases, 8100);
        assert!(!report.leave_one_out_ok);
        let options = [0, 1].map(|team| {
            sockets
                .iter()
                .filter(|s| s.team == team)
                .map(|s| s.id.clone())
                .collect::<Vec<_>>()
        });
        for left in &lineups {
            for right in &lineups {
                let mut roster = RosterSelector::new(true);
                let mut seats = Vec::new();
                for (team, lineup) in [(TeamId(0), left), (TeamId(1), right)] {
                    for &role in lineup {
                        let seat = SeatId(team.0 * 6 + role as u16);
                        roster.pick(team, seat, RoleId::ALL[role]).unwrap();
                        seats.push((team, seat));
                    }
                }
                roster.lock_with_autofill(&seats).unwrap();
                for a in &options[0] {
                    for b in &options[1] {
                        for (side, choice) in [a, b].into_iter().enumerate() {
                            let owner = TeamId(side as u16);
                            let voters = seats
                                .iter()
                                .filter_map(|&(t, s)| (t == owner).then_some(s))
                                .collect();
                            let mut vote = PrivateSocketVote::new(voters, options[side].clone());
                            let mut tracker = ObjectiveKnowledgeTracker::new(owner, RegionId(1));
                            for &(team, seat) in &seats {
                                assert_eq!(
                                    roster.role_of(team, seat),
                                    Some(RoleId::ALL[seat.0 as usize % 6])
                                );
                                if team == owner {
                                    assert!(vote.vote(seat, choice));
                                    assert!(!tracker.allows_direct_damage(seat, team, true));
                                } else {
                                    assert!(!vote.vote(seat, choice));
                                    for surface in DisclosureSurface::ALL {
                                        assert_eq!(
                                            tracker.authorize(seat, team, surface),
                                            ObjectiveKnowledge::Hidden
                                        );
                                    }
                                }
                            }
                            assert_eq!(vote.evaluate(1, 42, owner).unwrap().as_ref(), Some(choice));
                            for (tick, &(team, seat)) in
                                seats.iter().filter(|(team, _)| *team != owner).enumerate()
                            {
                                tracker.record_sight_tick(tick as u64, &[(seat, true, 8.0)]);
                                assert!(tracker.allows_direct_damage(seat, team, true));
                                assert!(!tracker.allows_direct_damage(seat, team, false));
                                tracker.on_disconnect(seat);
                                assert!(!tracker.allows_direct_damage(seat, team, true));
                            }
                        }
                        checked += 1;
                    }
                }
            }
        }
    }
    assert_eq!(checked, 24_300);
}

#[test]
fn impossible_autofill_is_atomic_and_wave_does_not_wrap() {
    let mut roster = RosterSelector::new(true);
    let seats: Vec<_> = (0..7).map(|id| (TeamId(1), SeatId(id))).collect();
    assert!(roster.lock_with_autofill(&seats).is_err());
    assert!(seats.iter().all(|&(t, s)| roster.role_of(t, s).is_none()));
    roster.lock_with_autofill(&seats[..6]).unwrap();
    let mut queue = RespawnQueue::default();
    queue.schedule_wave(SeatId(1), 1, u64::MAX - 1, 60);
    assert!(queue.pop_due(u64::MAX - 1).is_empty());
    assert_eq!(queue.pop_due(u64::MAX).len(), 1);
}

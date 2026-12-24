//! Watchdog 25 s private selection/vote (`1,500` ticks, private RNG tie-break), 150 s active
//! round (`9,000` ticks, last offset `8,999`), simultaneous draw, and paired secrecy check (`17.2`, `17.4`).

use crate::WatchdogError;
use rg_core::{EntityId, SeatId, TeamId};
use rg_infra::time::{DeterministicRng, RngStreamKind};
use std::collections::{BTreeMap, BTreeSet};

/// Private selection phase length (`25 s` at `60 Hz`).
pub const SETUP_DURATION_TICKS: u64 = 1_500;
/// Active search-and-defend length (`150 s` at `60 Hz`; last included offset is `8,999`).
pub const ACTIVE_DURATION_TICKS: u64 = 9_000;
/// Default Watchdog player respawn delay (`5 s` at `60 Hz`).
pub const RESPAWN_DELAY_TICKS: u64 = 300;

/// One team's private hiding-spot vote (`docs/logic/17.2`).
#[derive(Debug, Clone)]
pub struct PrivateSocketVote {
    /// Frozen eligible seats on this team.
    pub frozen_seats: BTreeSet<SeatId>,
    /// Valid candidate socket IDs on this half.
    pub valid_sockets: Vec<String>,
    ballots: BTreeMap<SeatId, (u64, String)>,
    /// Locked private selection (never sent to opposing team before exact reveal!).
    pub locked_socket: Option<String>,
}

impl PrivateSocketVote {
    /// Opens a team-private selection vote.
    pub fn new(frozen_seats: BTreeSet<SeatId>, valid_sockets: Vec<String>) -> Self {
        Self {
            frozen_seats,
            valid_sockets,
            ballots: BTreeMap::new(),
            locked_socket: None,
        }
    }

    /// Records an ordered local setup event. Network hosts must use
    /// [Self::cast_ballot] with their authoritative setup clock and input sequence.
    pub fn vote(&mut self, seat: SeatId, socket_id: &str) -> bool {
        let seq = self
            .ballots
            .get(&seat)
            .map_or(0, |(seq, _)| seq.saturating_add(1));
        self.cast_ballot(0, seat, seq, socket_id)
    }

    /// Accepts the latest ballot for a frozen seat before the exclusive deadline.
    pub fn cast_ballot(
        &mut self,
        elapsed_setup_ticks: u64,
        seat: SeatId,
        seq: u64,
        socket_id: &str,
    ) -> bool {
        if elapsed_setup_ticks >= SETUP_DURATION_TICKS
            || self
                .ballots
                .get(&seat)
                .is_some_and(|(previous, _)| seq <= *previous)
            || self.locked_socket.is_some()
            || !self.frozen_seats.contains(&seat)
            || !self.valid_sockets.iter().any(|s| s == socket_id)
        {
            return false;
        }
        self.ballots.insert(seat, (seq, socket_id.to_string()));
        true
    }

    /// Evaluates strict majority early lock (`4` seats require `3`) or timeout tie-breaking via
    /// **private recorded server RNG** (`17.2` — differs from Story's leader tie rule!).
    pub fn evaluate(
        &mut self,
        elapsed_setup_ticks: u64,
        run_seed: u64,
        team: TeamId,
    ) -> Result<Option<String>, WatchdogError> {
        if let Some(done) = &self.locked_socket {
            return Ok(Some(done.clone()));
        }
        if self.valid_sockets.is_empty() {
            return Err(WatchdogError::Invalid("no valid sockets remain for team"));
        }
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        for (_, s) in self.ballots.values() {
            if self.valid_sockets.iter().any(|v| v == s) {
                *counts.entry(s.as_str()).or_insert(0) += 1;
            }
        }
        let majority = self.frozen_seats.len() / 2 + 1;
        if let Some((&sock, _)) = counts.iter().find(|&(_, &c)| c >= majority) {
            self.locked_socket = Some(sock.to_string());
            return Ok(Some(sock.to_string()));
        }
        if elapsed_setup_ticks >= SETUP_DURATION_TICKS {
            let mut rng = DeterministicRng::derive(
                run_seed,
                RngStreamKind::PrivateServer,
                EntityId::new(1, u64::from(team.0)),
                SETUP_DURATION_TICKS,
            );
            let chosen = if counts.is_empty() {
                let idx = rng.next_range(self.valid_sockets.len() as u64) as usize;
                self.valid_sockets[idx].clone()
            } else {
                let max_c = counts.values().copied().max().unwrap();
                let tied: Vec<&str> = counts
                    .iter()
                    .filter_map(|(&s, &c)| (c == max_c).then_some(s))
                    .collect();
                let idx = rng.next_range(tied.len() as u64) as usize;
                tied[idx].to_string()
            };
            self.locked_socket = Some(chosen.clone());
            return Ok(Some(chosen));
        }
        Ok(None)
    }
}

/// Result of one Watchdog round (`docs/logic/17.4` truth table).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchdogRoundOutcome {
    /// Team A wins (Team B object destroyed while A intact).
    TeamAWins,
    /// Team B wins (Team A object destroyed while B intact).
    TeamBWins,
    /// Draw (both destroyed on same tick incl. offset `8,999`, or both intact at timeout).
    Draw,
}

/// Evaluates the exact `17.4` Phase 5 truth table including last included active offset `8,999`.
/// Arrivals at `active_offset >= ACTIVE_DURATION_TICKS` belong to cleanup/next round and return `None`.
pub fn evaluate_round_outcome(
    active_offset: u64,
    team_a_destroyed: bool,
    team_b_destroyed: bool,
) -> Option<WatchdogRoundOutcome> {
    if active_offset >= ACTIVE_DURATION_TICKS {
        return None;
    }
    match (team_a_destroyed, team_b_destroyed) {
        (true, true) => Some(WatchdogRoundOutcome::Draw),
        (false, true) => Some(WatchdogRoundOutcome::TeamAWins),
        (true, false) => Some(WatchdogRoundOutcome::TeamBWins),
        (false, false) => {
            (active_offset == ACTIVE_DURATION_TICKS - 1).then_some(WatchdogRoundOutcome::Draw)
        }
    }
}

/// Paired secrecy check comparing two opposing observation snapshots taken before disclosure (`17.4`).
pub fn assert_paired_secrecy<T: PartialEq + ?Sized>(
    run_with_socket_1: &T,
    run_with_socket_2: &T,
    context: &str,
) -> Result<(), WatchdogError> {
    if run_with_socket_1 != run_with_socket_2 {
        return Err(WatchdogError::SecrecyViolation(format!(
            "opposing view differed before authorized disclosure in {context}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{WatchdogFixtureKind, build_fixture};
    use crate::knowledge::{DisclosureSurface, ObjectiveKnowledge, ObjectiveKnowledgeTracker};
    use rg_core::RegionId;
    use rg_tools::editors::DiagnosticSeverity;
    use rg_tools::validators::validate_watchdog_layout;

    #[test]
    fn vote_rejects_old_and_late_packets_before_timeout_evaluation() {
        let seat = SeatId(1);
        let mut vote = PrivateSocketVote::new(BTreeSet::from([seat]), vec!["a".into(), "b".into()]);
        assert!(vote.cast_ballot(1499, seat, 2, "a"));
        assert!(!vote.cast_ballot(1499, seat, 1, "b"));
        assert!(!vote.cast_ballot(1499, seat, 2, "b"));
        assert!(!vote.cast_ballot(1500, seat, 3, "b"));
        assert_eq!(
            vote.evaluate(1501, 12, TeamId(0)).unwrap().as_deref(),
            Some("a")
        );
    }

    #[test]
    fn malformed_sight_revokes_direct_damage_even_with_duplicate_samples() {
        let seat = SeatId(1);
        let mut tracker = ObjectiveKnowledgeTracker::new(TeamId(0), RegionId(1));
        tracker.record_sight_tick(0, &[(seat, true, 19.0)]);
        assert!(tracker.allows_direct_damage(seat, TeamId(1), true));
        for (i, bad) in [f32::NAN, -0.1, f32::INFINITY].into_iter().enumerate() {
            tracker.record_sight_tick(i as u64 + 1, &[(seat, true, bad), (seat, true, 5.0)]);
            assert!(!tracker.allows_direct_damage(seat, TeamId(1), true));
        }
    }

    #[test]
    fn all_three_layout_fixtures_pass_when_valid_and_fail_on_injected_defect() {
        for (kind, expected_rule) in [
            (WatchdogFixtureKind::Courtyard, "watchdog.spawn_sightline"),
            (WatchdogFixtureKind::SplitLevel, "watchdog.single_choke"),
            (WatchdogFixtureKind::Loop, "watchdog.asymmetry_review"),
        ] {
            let (ok_s, ok_r) = build_fixture(kind, false);
            let ok_rep = validate_watchdog_layout(&ok_s, &ok_r, "sa", "sb", 6, 4);
            assert_eq!(ok_rep.candidate_rule_cases, 8_100);
            assert!(
                ok_rep
                    .diagnostics
                    .iter()
                    .all(|d| d.severity != DiagnosticSeverity::Error)
            );

            let (bad_s, bad_r) = build_fixture(kind, true);
            let bad_rep = validate_watchdog_layout(&bad_s, &bad_r, "sa", "sb", 6, 4);
            assert!(
                bad_rep
                    .diagnostics
                    .iter()
                    .any(|d| d.rule_id == expected_rule)
            );
        }
    }

    #[test]
    fn streak_10_to_38_vs_39_and_timed_reveals_and_simultaneous_8999_draw() {
        let mut kt = ObjectiveKnowledgeTracker::new(TeamId(1), RegionId(7));
        let enemy = SeatId(20);
        // Before sight: all 14 surfaces hidden.
        for surf in DisclosureSurface::ALL {
            assert_eq!(
                kt.authorize(enemy, TeamId(2), surf),
                ObjectiveKnowledge::Hidden
            );
        }
        // Offsets 10..=38 = 29 qualifying ticks -> no team marker yet, but direct shot IS allowed!
        for tick in 10..=38 {
            kt.record_sight_tick(tick, &[(enemy, true, 12.0)]);
        }
        assert!(!kt.team_marked);
        assert!(kt.allows_direct_damage(enemy, TeamId(2), true));
        assert!(!kt.allows_direct_damage(enemy, TeamId(2), false)); // Wall blocks!
        // Leaving sight at 39 drops temporary grant and resets streak.
        kt.record_sight_tick(39, &[]);
        assert!(!kt.team_marked);
        assert_eq!(
            kt.authorize(enemy, TeamId(2), DisclosureSurface::Transform),
            ObjectiveKnowledge::Hidden
        );

        // 30 consecutive ticks earn persistent marker even after sight breaks.
        for tick in 40..70 {
            kt.record_sight_tick(tick, &[(enemy, true, 18.0)]);
        }
        assert!(kt.team_marked);
        kt.on_disconnect(enemy);
        assert_eq!(
            kt.authorize(enemy, TeamId(2), DisclosureSurface::Minimap),
            ObjectiveKnowledge::Exact
        );

        // Timed hints on fresh tracker: 4500 coarse zone, 7200 exact.
        let mut kt2 = ObjectiveKnowledgeTracker::new(TeamId(1), RegionId(3));
        kt2.update_timers(4499);
        assert_eq!(
            kt2.authorize(enemy, TeamId(2), DisclosureSurface::Minimap),
            ObjectiveKnowledge::Hidden
        );
        kt2.update_timers(4500);
        assert_eq!(
            kt2.authorize(enemy, TeamId(2), DisclosureSurface::Minimap),
            ObjectiveKnowledge::CoarseZone(RegionId(3))
        );
        assert!(!kt2.allows_direct_damage(enemy, TeamId(2), true)); // Coarse hint never authorizes direct hit!
        kt2.update_timers(7200);
        assert_eq!(
            kt2.authorize(enemy, TeamId(2), DisclosureSurface::Minimap),
            ObjectiveKnowledge::Exact
        );

        // Simultaneous destruction at offset 8,999 draws regardless of processing order.
        assert_eq!(
            evaluate_round_outcome(8_999, true, true),
            Some(WatchdogRoundOutcome::Draw)
        );
        assert_eq!(evaluate_round_outcome(8_998, false, false), None);
        assert_eq!(
            evaluate_round_outcome(8_999, false, false),
            Some(WatchdogRoundOutcome::Draw)
        );
    }

    #[test]
    fn repeated_and_missing_sight_ticks_cannot_accumulate_a_team_mark() {
        let mut tracker = ObjectiveKnowledgeTracker::new(TeamId(1), RegionId(7));
        let seat = SeatId(20);
        for _ in 0..30 {
            tracker.record_sight_tick(10, &[(seat, true, 12.0), (seat, true, 12.0)]);
        }
        assert!(!tracker.team_marked);
        assert!(tracker.allows_direct_damage(seat, TeamId(2), true));
        for tick in 12..41 {
            tracker.record_sight_tick(tick, &[(seat, true, 12.0)]);
        }
        assert!(!tracker.team_marked);
        tracker.record_sight_tick(41, &[]);
        assert!(!tracker.allows_direct_damage(seat, TeamId(2), true));
    }

    #[test]
    fn private_vote_uses_majority_3_of_4_and_private_rng_on_tie() {
        let seats = BTreeSet::from([SeatId(1), SeatId(2), SeatId(3), SeatId(4)]);
        let mut v =
            PrivateSocketVote::new(seats.clone(), vec!["s1".into(), "s2".into(), "s3".into()]);
        v.vote(SeatId(1), "s1");
        v.vote(SeatId(2), "s1");
        assert_eq!(v.evaluate(500, 42, TeamId(1)).unwrap(), None);
        v.vote(SeatId(3), "s1");
        assert_eq!(v.evaluate(501, 42, TeamId(1)).unwrap(), Some("s1".into()));

        let mut tie = PrivateSocketVote::new(seats, vec!["a".into(), "b".into()]);
        tie.vote(SeatId(1), "a");
        tie.vote(SeatId(2), "b");
        let picked = tie.evaluate(1_500, 999, TeamId(1)).unwrap().unwrap();
        assert!(picked == "a" || picked == "b");

        assert!(assert_paired_secrecy(&123u32, &123u32, "pre-reveal").is_ok());
        assert!(assert_paired_secrecy(&1u32, &2u32, "pre-reveal").is_err());
    }
}

//! Match phase lifecycle, Deathmatch (team & FFA), Relay Rack (per-action cap & final knife),
//! and leak-free round reset (`docs/logic/16.1`, `16.3`, `16.4`, `16.5`).

use crate::ModeError;
use rg_core::{EventId, SeatId, TeamId};
use std::collections::{BTreeMap, BTreeSet};

/// Standard match phase lifecycle (`docs/logic/16.1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MatchPhase {
    /// Compatibility/readiness/seat checks.
    Admission,
    /// Team, role lock, loadout, or private placement setup (no combat).
    SelectionSetup,
    /// Live gameplay tick processing.
    Active,
    /// One-shot immutable result commit.
    Resolution,
    /// Cleanup, side swap, or match finished.
    Finished,
}

/// Tie-breaking rule declared before match launch (`16.1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TiePolicy {
    /// Publish draw when top scores tie.
    Draw,
    /// Enter bounded sudden death with its own expiry tick.
    SuddenDeath {
        /// Additional duration in ticks.
        duration_ticks: u64,
    },
}

/// Confirmed elimination event fed into mode reducers during Phase 5 (`16.1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModeEliminationEvent {
    /// Unique committed event ID (deduplicated).
    pub event_id: EventId,
    /// Credited actor seat.
    pub killer_seat: SeatId,
    /// Credited actor team.
    pub killer_team: TeamId,
    /// Victim team.
    pub victim_team: TeamId,
    /// Triggering action ID (groups multi-kill shotgun/blast actions for Relay Rack!).
    pub cause_action_id: u64,
    /// Weapon stage equipped when the attack was accepted (prevents delayed previous-stage skips!).
    pub stage_at_attack: u16,
    /// Whether this elimination used the required final knife action.
    pub is_knife_action: bool,
    /// Whether victim was a practice target, suicide, or friendly kill.
    pub excluded: bool,
}

/// Match outcome emitted once per match/round (`16.1`, `16.3`, `16.4`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MatchOutcome {
    /// Team victory.
    TeamWin(TeamId),
    /// Individual seat victory (FFA / individual Relay Rack).
    SeatWin(SeatId),
    /// Declared draw.
    Draw,
}

/// Deathmatch reducer (team or FFA) with order-independent full-tick resolution (`16.3`).
#[derive(Debug, Clone)]
pub struct DeathmatchMode {
    /// Active phase.
    pub phase: MatchPhase,
    /// Score cap (winning threshold).
    pub score_cap: u32,
    /// Final included active tick (exclusive timeout boundary = `end_tick + 1`).
    pub last_active_tick: u64,
    /// Tie policy.
    pub tie_policy: TiePolicy,
    /// Free-for-all mode flag.
    pub is_ffa: bool,
    /// Team scores.
    pub team_scores: BTreeMap<TeamId, u32>,
    /// Seat scores (used for FFA).
    pub seat_scores: BTreeMap<SeatId, u32>,
    seen_events: BTreeSet<EventId>,
    /// Immutable committed result once resolved.
    pub result: Option<MatchOutcome>,
}

impl DeathmatchMode {
    /// Creates an active Deathmatch instance.
    pub fn new(
        score_cap: u32,
        last_active_tick: u64,
        tie_policy: TiePolicy,
        is_ffa: bool,
    ) -> Result<Self, ModeError> {
        if score_cap == 0 {
            return Err(ModeError::Invalid("score_cap must be > 0"));
        }
        Ok(Self {
            phase: MatchPhase::Active,
            score_cap,
            last_active_tick,
            tie_policy,
            is_ffa,
            team_scores: BTreeMap::new(),
            seat_scores: BTreeMap::new(),
            seen_events: BTreeSet::new(),
            result: None,
        })
    }

    /// Processes an entire tick's confirmed eliminations before checking victory or timeout (`16.3`).
    /// Reversing `events` produces the exact same totals and outcome!
    pub fn process_phase5(
        &mut self,
        tick: u64,
        events: &[ModeEliminationEvent],
    ) -> Option<MatchOutcome> {
        if self.phase != MatchPhase::Active {
            return self.result.clone();
        }
        for ev in events {
            if tick > self.last_active_tick
                || ev.event_id.tick != tick
                || !self.seen_events.insert(ev.event_id)
                || ev.excluded
                || (!self.is_ffa && ev.killer_team == ev.victim_team)
            {
                continue;
            }
            if !self.is_ffa {
                *self.team_scores.entry(ev.killer_team).or_insert(0) += 1;
            }
            *self.seat_scores.entry(ev.killer_seat).or_insert(0) += 1;
        }

        let (max_score, winners_count, winner_team, winner_seat) = if self.is_ffa {
            let max = self.seat_scores.values().copied().max().unwrap_or(0);
            let ws: Vec<SeatId> = self
                .seat_scores
                .iter()
                .filter_map(|(&s, &v)| (v == max && max > 0).then_some(s))
                .collect();
            (max, ws.len(), None, ws.first().copied())
        } else {
            let max = self.team_scores.values().copied().max().unwrap_or(0);
            let wt: Vec<TeamId> = self
                .team_scores
                .iter()
                .filter_map(|(&t, &v)| (v == max && max > 0).then_some(t))
                .collect();
            (max, wt.len(), wt.first().copied(), None)
        };

        let hit_cap = max_score >= self.score_cap;
        let hit_timeout = tick >= self.last_active_tick;
        if hit_cap || hit_timeout {
            if winners_count == 1 {
                let outcome = if self.is_ffa {
                    MatchOutcome::SeatWin(winner_seat.unwrap())
                } else {
                    MatchOutcome::TeamWin(winner_team.unwrap())
                };
                self.phase = MatchPhase::Resolution;
                self.result = Some(outcome.clone());
                return Some(outcome);
            }
            match self.tie_policy {
                TiePolicy::Draw => {
                    self.phase = MatchPhase::Resolution;
                    self.result = Some(MatchOutcome::Draw);
                    return Some(MatchOutcome::Draw);
                }
                TiePolicy::SuddenDeath { duration_ticks }
                    if duration_ticks > 0 && tick <= self.last_active_tick =>
                {
                    self.tie_policy = TiePolicy::Draw;
                    self.last_active_tick = tick.saturating_add(duration_ticks);
                    self.score_cap = max_score.saturating_add(1);
                }
                TiePolicy::SuddenDeath { .. } => {
                    self.phase = MatchPhase::Resolution;
                    self.result = Some(MatchOutcome::Draw);
                    return self.result.clone();
                }
            }
        }
        None
    }
}

/// Relay Rack weapon-progression reducer (`docs/logic/16.4`).
#[derive(Debug, Clone)]
pub struct RelayRackMode {
    /// Ordered weapon stages ending with the knife stage (`stage_count - 1`).
    pub stage_count: u16,
    /// Per-seat current stage.
    pub seat_stages: BTreeMap<SeatId, u16>,
    /// Per-seat independent kill total.
    pub seat_kills: BTreeMap<SeatId, u32>,
    /// Queued inventory replacements triggered by nonfinal stage advances.
    pub pending_replacements: Vec<(SeatId, u16)>,
    seen_events: BTreeSet<EventId>,
    /// Committed final outcome.
    pub result: Option<MatchOutcome>,
    /// Active phase.
    pub phase: MatchPhase,
}

impl RelayRackMode {
    /// Creates a Relay Rack mode (requires at least 1 stage ending in knife).
    pub fn new(stage_count: u16, seats: &[SeatId]) -> Result<Self, ModeError> {
        if stage_count == 0 {
            return Err(ModeError::Invalid("Relay Rack requires >= 1 stage"));
        }
        let seat_stages = seats.iter().map(|&s| (s, 0u16)).collect();
        Ok(Self {
            stage_count,
            seat_stages,
            seat_kills: BTreeMap::new(),
            pending_replacements: Vec::new(),
            seen_events: BTreeSet::new(),
            result: None,
            phase: MatchPhase::Active,
        })
    }

    /// Processes Phase 5 eliminations: credits all valid kills, caps progression to **1 stage
    /// per action and per seat per tick**, rejects stale-stage delayed kills, and requires the
    /// designated knife action on the final stage (`16.4`).
    pub fn process_phase5(&mut self, events: &[ModeEliminationEvent]) -> Option<MatchOutcome> {
        if self.phase != MatchPhase::Active {
            return self.result.clone();
        }
        self.pending_replacements.clear();
        let pre_stages = self.seat_stages.clone();
        let mut advanced_actions = BTreeSet::new();
        let mut advanced_seats = BTreeSet::new();
        let mut finishers = BTreeSet::new();
        let final_stage = self.stage_count - 1;

        for ev in events {
            if !self.seen_events.insert(ev.event_id)
                || ev.excluded
                || ev.killer_team == ev.victim_team
            {
                continue;
            }
            let Some(&cur_stage) = pre_stages.get(&ev.killer_seat) else {
                continue;
            };
            *self.seat_kills.entry(ev.killer_seat).or_insert(0) += 1;
            if ev.stage_at_attack != cur_stage {
                continue; // Delayed hit from an earlier stage cannot advance new stage!
            }
            if cur_stage == final_stage {
                if ev.is_knife_action {
                    finishers.insert(ev.killer_seat);
                }
                continue;
            }
            if advanced_actions.insert((ev.killer_seat, ev.cause_action_id))
                && advanced_seats.insert(ev.killer_seat)
            {
                let next_stage = cur_stage + 1;
                self.seat_stages.insert(ev.killer_seat, next_stage);
                self.pending_replacements.push((ev.killer_seat, next_stage));
            }
        }
        self.pending_replacements.sort_unstable();

        if !finishers.is_empty() {
            self.pending_replacements.clear();
            let outcome = if finishers.len() == 1 {
                MatchOutcome::SeatWin(*finishers.first().unwrap())
            } else {
                MatchOutcome::Draw
            };
            self.phase = MatchPhase::Resolution;
            self.result = Some(outcome.clone());
            return Some(outcome);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spawn::{SpawnPoint, SpawnSelector};
    use glam::Vec3;
    use rg_core::SystemId;

    fn elim(
        order: u32,
        killer: u16,
        kt: u16,
        vt: u16,
        action: u64,
        stage: u16,
        knife: bool,
    ) -> ModeEliminationEvent {
        ModeEliminationEvent {
            event_id: EventId {
                epoch: 1,
                tick: 10,
                system: SystemId::Effects,
                order,
            },
            killer_seat: SeatId(killer),
            killer_team: TeamId(kt),
            victim_team: TeamId(vt),
            cause_action_id: action,
            stage_at_attack: stage,
            is_knife_action: knife,
            excluded: false,
        }
    }

    #[test]
    fn deathmatch_9_9_reciprocal_draws_and_11_10_wins() {
        let mut dm = DeathmatchMode::new(10, 100, TiePolicy::Draw, false).unwrap();
        dm.team_scores.insert(TeamId(1), 9);
        dm.team_scores.insert(TeamId(2), 9);
        assert_eq!(
            dm.process_phase5(
                10,
                &[elim(1, 0, 1, 2, 1, 0, false), elim(2, 1, 2, 1, 2, 0, false)]
            ),
            Some(MatchOutcome::Draw)
        );

        let mut dm2 = DeathmatchMode::new(10, 100, TiePolicy::Draw, false).unwrap();
        dm2.team_scores.insert(TeamId(1), 9);
        dm2.team_scores.insert(TeamId(2), 9);
        let events = [
            elim(1, 0, 1, 2, 1, 0, false),
            elim(2, 2, 1, 2, 2, 0, false),
            elim(3, 1, 2, 1, 3, 0, false),
        ];
        assert_eq!(
            dm2.process_phase5(10, &events),
            Some(MatchOutcome::TeamWin(TeamId(1)))
        );

        let mut dm2_rev = DeathmatchMode::new(10, 100, TiePolicy::Draw, false).unwrap();
        dm2_rev.team_scores.insert(TeamId(1), 9);
        dm2_rev.team_scores.insert(TeamId(2), 9);
        let mut reversed = events;
        reversed.reverse();
        assert_eq!(
            dm2_rev.process_phase5(10, &reversed),
            Some(MatchOutcome::TeamWin(TeamId(1)))
        );
        assert_eq!(dm2.team_scores, dm2_rev.team_scores);

        let mut ffa = DeathmatchMode::new(1, 100, TiePolicy::Draw, true).unwrap();
        assert_eq!(
            ffa.process_phase5(10, &[elim(1, 5, 0, 0, 1, 0, false)]),
            Some(MatchOutcome::SeatWin(SeatId(5)))
        );
    }

    #[test]
    fn relay_rack_shotgun_double_kill_advances_once_and_punch_at_knife_fails() {
        let mut rr = RelayRackMode::new(5, &[SeatId(1), SeatId(2)]).unwrap();
        rr.seat_stages.insert(SeatId(1), 3);
        let double = [
            elim(1, 1, 1, 2, 99, 3, false),
            elim(2, 1, 1, 2, 99, 3, false),
        ];
        assert!(rr.process_phase5(&double).is_none());
        assert_eq!(rr.seat_kills[&SeatId(1)], 2);
        assert_eq!(rr.seat_stages[&SeatId(1)], 4);
        assert_eq!(rr.pending_replacements, vec![(SeatId(1), 4)]);

        // Punch at knife stage gives 0 finish.
        assert!(
            rr.process_phase5(&[elim(3, 1, 1, 2, 100, 4, false)])
                .is_none()
        );
        // Simultaneous opposing knife finishes draw.
        rr.seat_stages.insert(SeatId(2), 4);
        assert_eq!(
            rr.process_phase5(&[
                elim(4, 1, 1, 2, 101, 4, true),
                elim(5, 2, 2, 1, 102, 4, true)
            ]),
            Some(MatchOutcome::Draw)
        );
    }

    #[test]
    fn simultaneous_spawns_reserve_distinct_points() {
        let mut pts = vec![
            SpawnPoint {
                id: 1,
                team: Some(TeamId(1)),
                position: Vec3::ZERO,
                is_fallback: false,
                last_used_tick: 0,
                clear: true,
                enemy_sightline: false,
                enemy_safety: 1.0,
                teammate_proximity: 0.5,
                death_exposure: 0.0,
            },
            SpawnPoint {
                id: 2,
                team: Some(TeamId(1)),
                position: Vec3::X,
                is_fallback: false,
                last_used_tick: 0,
                clear: true,
                enemy_sightline: false,
                enemy_safety: 0.9,
                teammate_proximity: 0.5,
                death_exposure: 0.0,
            },
        ];
        let mut sel = SpawnSelector::default();
        let s1 = sel
            .select(&mut pts, Some(TeamId(1)), false, 10, SeatId(0))
            .unwrap();
        let s2 = sel
            .select(&mut pts, Some(TeamId(1)), false, 10, SeatId(1))
            .unwrap();
        assert_ne!(s1, s2);
    }
}

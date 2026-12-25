//! Co-op shared decisions (majority voting, frozen seats, leader tie-break, safe default)
//! and pause-independent control channel (`docs/logic/13.4`, `13.6`).

use rg_core::SeatId;
use std::collections::{BTreeMap, BTreeSet};

/// Policy governing one shared decision (`docs/logic/13.4`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SharedVotePolicy {
    /// Only `leader` chooses (with safe default on absence).
    DesignatedDecider {
        /// Leader seat ID.
        leader: SeatId,
    },
    /// Every frozen seat must pick the same option.
    Consensus,
    /// Strict majority (`> frozen.len() / 2`) wins early; timeout favors leader then authored order.
    Majority {
        /// Current session leader for timeout tie-breaks.
        leader: SeatId,
    },
}

/// Active shared decision session with frozen seats and authored tie order (`13.4`).
#[derive(Debug, Clone)]
pub struct SharedDecisionVote {
    /// Unique decision ID.
    pub decision_id: u64,
    /// Seats eligible when the decision opened (late joiners observe only!).
    pub frozen_seats: BTreeSet<SeatId>,
    /// Valid option IDs in authored tie-breaking order.
    pub authored_options: Vec<String>,
    /// Safe default used when zero valid ballots exist.
    pub safe_default: String,
    /// Decision policy.
    pub policy: SharedVotePolicy,
    /// Exclusive deadline tick.
    pub deadline_tick: u64,
    /// Latest accepted ballot per frozen seat `(sequence, option_id)`.
    ballots: BTreeMap<SeatId, (u32, String)>,
    /// Committed winning option once resolved.
    pub committed: Option<String>,
}

impl SharedDecisionVote {
    /// Opens a decision freezing eligible seats and options.
    pub fn open(
        decision_id: u64,
        frozen_seats: BTreeSet<SeatId>,
        authored_options: Vec<String>,
        safe_default: impl Into<String>,
        policy: SharedVotePolicy,
        deadline_tick: u64,
    ) -> Self {
        Self {
            decision_id,
            frozen_seats,
            authored_options,
            safe_default: safe_default.into(),
            policy,
            deadline_tick,
            ballots: BTreeMap::new(),
            committed: None,
        }
    }

    /// Submits a ballot for `seat`; disconnected voter ballots remain retained (`13.4`).
    /// Late joiners outside `frozen_seats` and stale sequences are rejected.
    pub fn cast_ballot(&mut self, tick: u64, seat: SeatId, seq: u32, option_id: &str) -> bool {
        if self.committed.is_some()
            || tick >= self.deadline_tick
            || !self.frozen_seats.contains(&seat)
            || !self.authored_options.iter().any(|o| o == option_id)
            || matches!(self.policy, SharedVotePolicy::DesignatedDecider { leader } if leader != seat)
        {
            return false;
        }
        if let Some((prev_seq, _)) = self.ballots.get(&seat)
            && seq <= *prev_seq
        {
            return false;
        }
        self.ballots.insert(seat, (seq, option_id.to_string()));
        true
    }

    /// Evaluates votes at `tick` (early majority wins immediately; timeout resolves ties via
    /// leader's eligible ballot then authored option order; zero votes uses safe default).
    pub fn evaluate(&mut self, tick: u64) -> Option<String> {
        if let Some(done) = &self.committed {
            return Some(done.clone());
        }
        let n = self.frozen_seats.len();
        let valid_counts = || -> BTreeMap<&str, usize> {
            let mut counts = BTreeMap::new();
            for (_, opt) in self.ballots.values() {
                if self.authored_options.iter().any(|o| o == opt) {
                    *counts.entry(opt.as_str()).or_insert(0) += 1;
                }
            }
            counts
        };

        let at_timeout = tick >= self.deadline_tick;
        let winner = match &self.policy {
            SharedVotePolicy::DesignatedDecider { leader } => {
                if let Some((_, opt)) = self.ballots.get(leader) {
                    Some(opt.clone())
                } else if at_timeout {
                    Some(self.safe_default.clone())
                } else {
                    None
                }
            }
            SharedVotePolicy::Consensus => {
                let counts = valid_counts();
                let valid_total: usize = counts.values().sum();
                if valid_total == n && counts.len() == 1 {
                    Some(counts.into_keys().next().unwrap().to_string())
                } else if at_timeout {
                    Some(self.safe_default.clone())
                } else {
                    None
                }
            }
            SharedVotePolicy::Majority { leader } => {
                let counts = valid_counts();
                let majority_needed = n / 2 + 1; // 4 seats => 3 required early!
                if let Some((&opt, _)) = counts.iter().find(|&(_, &c)| c >= majority_needed) {
                    Some(opt.to_string())
                } else if at_timeout {
                    if counts.is_empty() {
                        Some(self.safe_default.clone())
                    } else {
                        let max_c = counts.values().copied().max().unwrap();
                        let tied: Vec<&str> = counts
                            .iter()
                            .filter_map(|(&opt, &c)| (c == max_c).then_some(opt))
                            .collect();
                        if tied.len() == 1 {
                            Some(tied[0].to_string())
                        } else if let Some((_, l_opt)) = self.ballots.get(leader)
                            && tied.contains(&l_opt.as_str())
                        {
                            Some(l_opt.clone())
                        } else {
                            self.authored_options
                                .iter()
                                .find(|o| tied.contains(&o.as_str()))
                                .cloned()
                                .or_else(|| Some(self.safe_default.clone()))
                        }
                    }
                } else {
                    None
                }
            }
        };

        if let Some(w) = winner.clone() {
            self.committed = Some(w);
        }
        winner
    }

    /// Reassigns the session leader when a `Majority` or `DesignatedDecider` leader disconnects.
    pub fn set_leader(&mut self, new_leader: SeatId) {
        match &mut self.policy {
            SharedVotePolicy::DesignatedDecider { leader }
            | SharedVotePolicy::Majority { leader } => *leader = new_leader,
            SharedVotePolicy::Consensus => {}
        }
    }
}

/// Control channel operating independently of paused simulation (`docs/logic/13.6`).
#[derive(Debug, Default)]
pub struct PauseControlChannel {
    /// Active shared pause state.
    pub shared_paused: bool,
    resume_votes: BTreeSet<SeatId>,
}

impl PauseControlChannel {
    /// Pauses simulation immediately for shared agreement.
    pub fn request_pause(&mut self) {
        self.shared_paused = true;
        self.resume_votes.clear();
    }

    /// Collects resume votes even while simulation clock is paused; resumes once all active
    /// participants agree (`13.6`).
    pub fn vote_resume(&mut self, seat: SeatId, active_participants: &BTreeSet<SeatId>) -> bool {
        if !self.shared_paused || !active_participants.contains(&seat) {
            return !self.shared_paused;
        }
        self.resume_votes.insert(seat);
        if active_participants
            .iter()
            .all(|s| self.resume_votes.contains(s))
        {
            self.shared_paused = false;
            self.resume_votes.clear();
            return true;
        }
        false
    }

    /// Recomputes whether remaining active participants unanimously agree to resume after a disconnect.
    pub fn recompute_resume(&mut self, active_participants: &BTreeSet<SeatId>) -> bool {
        if !self.shared_paused {
            return true;
        }
        self.resume_votes
            .retain(|s| active_participants.contains(s));
        if !active_participants.is_empty()
            && active_participants
                .iter()
                .all(|s| self.resume_votes.contains(s))
        {
            self.shared_paused = false;
            self.resume_votes.clear();
            return true;
        }
        false
    }

    /// Clears all resume votes and forces the pause channel open again after a critical state change.
    pub fn invalidate_and_reopen(&mut self) {
        self.shared_paused = true;
        self.resume_votes.clear();
    }
}

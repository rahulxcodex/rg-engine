//! Missing-input substitution, client prediction replay, adaptive interpolation buffer,
//! and bounded 150 ms / 9-tick hitscan lag compensation (`docs/logic/09.3`, `09.4`, `09.5`).

use crate::NetError;
use rg_core::{ActionEdgeKind, EntityId, TickCommand};
use std::collections::VecDeque;

/// Maximum rewind window in ticks at 60 Hz (`9` prior ticks = `150 ms`, `docs/logic/09.4`).
pub const MAX_REWIND_TICKS: u64 = 9;

/// Missing-input substitution policy (`docs/logic/09.3`):
/// holds movement for up to 2 ticks, clears fire/look/new edges, then goes neutral.
/// Disconnect is immediately neutral. Never synthesizes release-triggered attacks.
/// Pass `missing_streak = 1` for the first missing tick.
pub fn substitute_missing_input(
    last_accepted: Option<&TickCommand>,
    missing_streak: u32,
    disconnected: bool,
    target_tick: u64,
    seq: u32,
    epoch: u64,
) -> TickCommand {
    let Some(prev) = last_accepted else {
        let mut cmd = TickCommand::neutral(
            epoch,
            Default::default(),
            0,
            Default::default(),
            seq,
            target_tick,
        );
        cmd.is_substituted = true;
        return cmd;
    };
    let mut cmd = TickCommand::neutral(
        epoch,
        prev.connection_gen,
        prev.focus_gen,
        prev.seat,
        seq,
        target_tick,
    );
    cmd.is_substituted = true;
    cmd.aim_yaw_q = prev.aim_yaw_q;
    cmd.aim_pitch_q = prev.aim_pitch_q;
    if !disconnected && (1..=2).contains(&missing_streak) {
        cmd.move_x_q = prev.move_x_q;
        cmd.move_y_q = prev.move_y_q;
    }
    // Convert any previously held action into Canceled (never Released!) to prevent accidental charge release.
    for bit in 2..64u8 {
        if (prev.held_mask & (1u64 << bit)) != 0
            && let Some(action) = rg_core::ActionId::from_wire(bit)
        {
            cmd.edges.push(rg_core::ActionEdge {
                action,
                kind: ActionEdgeKind::Canceled,
                subtick_offset_ns: 0,
                order: cmd.edges.len() as u16,
            });
            if cmd.edges.len() >= rg_core::quant::MAX_EDGES_PER_TICK {
                cmd.edges_truncated = true;
                break;
            }
        }
    }
    cmd
}

/// Client-side unacknowledged command buffer supporting exact reconciliation replay (`09.4`):
/// acknowledging tick `53` of `51..=55` drops `51..=53` and replays `54, 55` once.
#[derive(Debug, Default)]
pub struct PredictionBuffer {
    pending: VecDeque<(u32, TickCommand)>,
}

impl PredictionBuffer {
    /// Records one locally predicted command.
    pub fn push(&mut self, cmd: TickCommand) {
        self.pending.push_back((cmd.sequence, cmd));
    }

    /// Drops finalized commands `<= ack_seq` (even if substituted) and returns remaining commands to replay.
    pub fn acknowledge_and_replay(&mut self, ack_seq: u32) -> Vec<TickCommand> {
        while let Some(&(seq, _)) = self.pending.front() {
            if (ack_seq.wrapping_sub(seq) as i32) >= 0 {
                self.pending.pop_front();
            } else {
                break;
            }
        }
        self.pending.iter().map(|(_, c)| c.clone()).collect()
    }

    /// Replays commands after the latest finalized server tick, including when the
    /// receiver substituted a missing command and could not acknowledge its sequence.
    pub fn finalize_tick_and_replay(&mut self, finalized_tick: u64) -> Vec<TickCommand> {
        self.pending
            .retain(|(_, cmd)| cmd.intended_tick > finalized_tick);
        self.pending.iter().map(|(_, cmd)| cmd.clone()).collect()
    }

    /// Number of currently unacknowledged predicted commands.
    pub fn len(&self) -> usize {
        self.pending.len()
    }

    /// Returns `true` if no commands remain unacknowledged.
    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }
}

/// Target snapshot record used for hitscan rewind validation (`09.4`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HistoricalTargetState {
    /// Live entity ID.
    pub id: EntityId,
    /// Spawn/life generation (respawn increments this and blocks prior-life hits!).
    pub life_gen: u32,
    /// World center position at tick.
    pub position: glam::Vec3,
    /// Whether this tick continues the same continuous life segment (no teleport/respawn).
    pub continuous: bool,
}

/// Bounded ring of `current + 9` historical server ticks (`150 ms` cap at `60 Hz`, `09.4`).
#[derive(Debug, Default)]
pub struct RewindHistory {
    snapshots: VecDeque<(u64, Vec<HistoricalTargetState>)>,
}

impl RewindHistory {
    /// Records one server tick, retaining at most `10` ticks (`current + 9 prior`).
    pub fn record(&mut self, tick: u64, targets: Vec<HistoricalTargetState>) {
        if self.snapshots.back().is_some_and(|(t, _)| *t >= tick) {
            return;
        }
        if self.snapshots.len() == (MAX_REWIND_TICKS as usize + 1) {
            self.snapshots.pop_front();
        }
        self.snapshots.push_back((tick, targets));
    }

    /// Computes legal rewind tick from server time, a validated command sample tick,
    /// and interpolation delay, matching the `09.4` worked example:
    /// - Command sampled at `597` arrives at `600` (`50 ms` = `3` ticks), interp `6` ticks -> views `591` (allowed: `>= 591`).
    /// - If buffered until `602` -> oldest allowed becomes `593` (queue time counts against cap!).
    /// - Rejects hits if target respawned/changed `life_gen` after `query_tick`!
    pub fn query_target(
        &self,
        server_now_tick: u64,
        command_sample_tick: u64,
        interp_delay_ticks: u64,
        target_id: EntityId,
        current_life_gen: u32,
    ) -> Result<Option<HistoricalTargetState>, NetError> {
        let viewed_tick = command_sample_tick.saturating_sub(interp_delay_ticks);
        let oldest_allowed = server_now_tick.saturating_sub(MAX_REWIND_TICKS);
        let clamped_tick = viewed_tick.clamp(oldest_allowed, server_now_tick);

        let mut sample = None;
        for tick in clamped_tick..=server_now_tick {
            let target = self
                .snapshots
                .iter()
                .find(|(t, _)| *t == tick)
                .and_then(|(_, targets)| targets.iter().find(|x| x.id == target_id));
            let Some(target) = target.filter(|st| {
                st.life_gen == current_life_gen && (tick == clamped_tick || st.continuous)
            }) else {
                return Ok(None);
            };
            sample.get_or_insert(*target);
        }
        Ok(sample)
    }

    /// Clears history at respawn/round/epoch boundary.
    pub fn clear(&mut self) {
        self.snapshots.clear();
    }
}

/// Deterministic adaptive jitter interpolation buffer (`09.4`).
#[derive(Debug, Clone)]
pub struct AdaptiveInterpDelay {
    /// Current delay in milliseconds (starts at `100 ms`).
    pub delay_ms: f32,
    min_ms: f32,
    max_ms: f32,
}

impl Default for AdaptiveInterpDelay {
    fn default() -> Self {
        Self {
            delay_ms: 100.0,
            min_ms: 50.0,
            max_ms: 250.0,
        }
    }
}

impl AdaptiveInterpDelay {
    /// Increases quickly on underrun and shrinks gradually on healthy arrivals (`09.4`).
    pub fn observe(&mut self, underrun: bool, jitter_ms: f32) {
        let jitter_ms = if jitter_ms.is_finite() {
            jitter_ms.max(0.0)
        } else {
            0.0
        };
        if underrun {
            self.delay_ms = (self.delay_ms + 25.0).max(jitter_ms * 2.0);
        } else {
            self.delay_ms = (self.delay_ms - 1.0).max(jitter_ms * 1.2);
        }
        self.delay_ms = self.delay_ms.clamp(self.min_ms, self.max_ms);
    }
}

/// Sliding-window 64-packet ack/sequence bitfield (RFC-1982 wrap-safe).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SequenceAckWindow {
    /// Latest received sequence number.
    pub latest_ack: u32,
    /// Bit `i` set means `latest_ack - 1 - i` was received.
    pub ack_bits: u64,
    initialized: bool,
}

impl SequenceAckWindow {
    /// Records arrival of `seq`, returning `false` on duplicates or packets older than 64 behind.
    pub fn record(&mut self, seq: u32) -> bool {
        if !self.initialized {
            self.initialized = true;
            self.latest_ack = seq;
            self.ack_bits = 0;
            return true;
        }
        let diff = seq.wrapping_sub(self.latest_ack) as i32;
        if diff == 0 {
            return false;
        }
        if diff > 0 {
            let shift = diff as u32;
            if shift > 64 {
                self.ack_bits = 0;
            } else if shift == 64 {
                self.ack_bits = 1u64 << 63;
            } else {
                self.ack_bits = (self.ack_bits << shift) | (1u64 << (shift - 1));
            }
            self.latest_ack = seq;
            true
        } else {
            let age = (-diff) as u32;
            if age > 64 {
                return false;
            }
            let mask = 1u64 << (age - 1);
            if self.ack_bits & mask != 0 {
                return false;
            }
            self.ack_bits |= mask;
            true
        }
    }

    /// Returns `true` if `seq` is acknowledged by this window.
    pub fn is_acked(&self, seq: u32) -> bool {
        if !self.initialized {
            return false;
        }
        if seq == self.latest_ack {
            return true;
        }
        let diff = self.latest_ack.wrapping_sub(seq) as i32;
        if diff > 0 && diff <= 64 {
            (self.ack_bits & (1u64 << (diff - 1))) != 0
        } else {
            false
        }
    }
}

/// Transport timing estimator combining EWMA SRTT, RFC 3550 interarrival jitter,
/// and Jacobson/Karels RTO (`SRTT + max(clock_granularity, 4 * RTTVAR)`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NetTimingEstimator {
    /// Smoothed round-trip time (ms).
    pub srtt_ms: f64,
    /// RTT variation (ms).
    pub rttvar_ms: f64,
    /// Retransmission timeout (ms).
    pub rto_ms: f64,
    /// RFC 3550 smoothed interarrival jitter (ms).
    pub jitter_ms: f64,
    initialized: bool,
    last_transit_ms: Option<f64>,
}

impl Default for NetTimingEstimator {
    fn default() -> Self {
        Self {
            srtt_ms: 0.0,
            rttvar_ms: 0.0,
            rto_ms: 250.0,
            jitter_ms: 0.0,
            initialized: false,
            last_transit_ms: None,
        }
    }
}

impl NetTimingEstimator {
    /// Updates SRTT, RTTVAR, and RTO from one RTT measurement (ms).
    pub fn observe_rtt(&mut self, rtt_ms: f64) {
        if !rtt_ms.is_finite() || rtt_ms < 0.0 {
            return;
        }
        if !self.initialized {
            self.initialized = true;
            self.srtt_ms = rtt_ms;
            self.rttvar_ms = rtt_ms * 0.5;
        } else {
            let err = (self.srtt_ms - rtt_ms).abs();
            self.rttvar_ms = 0.75 * self.rttvar_ms + 0.25 * err;
            self.srtt_ms = 0.875 * self.srtt_ms + 0.125 * rtt_ms;
        }
        self.rto_ms = (self.srtt_ms + (4.0 * self.rttvar_ms).max(16.67)).clamp(50.0, 2_000.0);
    }

    /// Updates RFC 3550 jitter from one-way transit delay `arrival_ms - send_ms`.
    pub fn observe_transit(&mut self, transit_ms: f64) {
        if !transit_ms.is_finite() {
            return;
        }
        if let Some(prev) = self.last_transit_ms {
            let d = (transit_ms - prev).abs();
            self.jitter_ms += (d - self.jitter_ms) / 16.0;
        }
        self.last_transit_ms = Some(transit_ms);
    }
}

/// Visual reconciliation smoother separating hard simulation correction from decayed display offset.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct VisualCorrectionSmoother {
    /// Current cosmetic render offset added to the authoritative sim position.
    pub offset: glam::Vec3,
}

impl VisualCorrectionSmoother {
    /// Records a server reconciliation error; hard-snaps above `snap_threshold_m`.
    pub fn apply_correction(&mut self, sim_delta: glam::Vec3, snap_threshold_m: f32) {
        if !sim_delta.is_finite() || sim_delta.length() > snap_threshold_m.max(0.1) {
            self.offset = glam::Vec3::ZERO;
        } else {
            self.offset -= sim_delta;
        }
    }

    /// Exponentially decays the visual offset toward zero over `dt_sec`.
    pub fn step(&mut self, decay_rate_per_sec: f32, dt_sec: f32) -> glam::Vec3 {
        if dt_sec.is_finite() && dt_sec > 0.0 {
            let factor = (-decay_rate_per_sec.max(0.1) * dt_sec).exp();
            self.offset *= factor;
            if self.offset.length_squared() < 1e-8 {
                self.offset = glam::Vec3::ZERO;
            }
        }
        self.offset
    }
}

/// Timestamped remote actor snapshot for Hermite interpolation and clamped extrapolation (`09.4`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RemoteSample {
    /// Server time in seconds.
    pub time_sec: f64,
    /// Position in meters.
    pub pos: glam::Vec3,
    /// Linear velocity in m/s.
    pub vel: glam::Vec3,
    /// Spawn/teleport generation (never interpolate across changes).
    pub spawn_gen: u32,
}

/// Evaluates a remote actor's interpolated pose using cubic Hermite splines between
/// bracketing samples, or clamps linear extrapolation to `max_extrapolate_sec`.
pub fn interpolate_remote(
    a: RemoteSample,
    b: RemoteSample,
    render_time_sec: f64,
    max_extrapolate_sec: f64,
) -> glam::Vec3 {
    if a.spawn_gen != b.spawn_gen || b.time_sec <= a.time_sec {
        return b.pos;
    }
    let dt = b.time_sec - a.time_sec;
    if render_time_sec <= b.time_sec {
        let t = ((render_time_sec - a.time_sec) / dt).clamp(0.0, 1.0) as f32;
        let t2 = t * t;
        let t3 = t2 * t;
        let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
        let h10 = t3 - 2.0 * t2 + t;
        let h01 = -2.0 * t3 + 3.0 * t2;
        let h11 = t3 - t2;
        let dtf = dt as f32;
        a.pos * h00 + a.vel * (h10 * dtf) + b.pos * h01 + b.vel * (h11 * dtf)
    } else {
        let extra = (render_time_sec - b.time_sec).min(max_extrapolate_sec.max(0.0)) as f32;
        b.pos + b.vel * extra
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::replication::{
        BandwidthBudget, DEFAULT_DOWN_BYTES_PER_SEC, DEFAULT_UP_BYTES_PER_SEC, RecipientReplicator,
        ReplicatedSource, ReplicationOp, apply_op_with_tombstones,
    };
    use crate::session::{
        AdmissionTicket, BaselineAssembler, Party, SeatReservationTable, matchmake_intact_parties,
        split_baseline, validate_admission_ticket,
    };
    use glam::Vec3;
    use rg_core::{
        AllowAllDisclosure, AudiencePolicy, ConnectionGen, EngineVersions, GrantRevision, SeatId,
        TeamDisclosureRule, TeamId,
    };
    use rg_infra::hash::sha256;
    use std::collections::{BTreeMap, BTreeSet};

    #[test]
    fn matchmaking_keeps_parties_intact() {
        let party = |id, count| Party {
            id,
            members: (0..count).map(|k| id * 10 + k).collect(),
            wait_sec: 10,
            skill: 1000,
            regions: BTreeSet::from(["in".into()]),
            protocol: 1,
            manifest_version: 1,
            ready: true,
        };
        assert!(
            matchmake_intact_parties(
                &[party(1, 3), party(2, 1), party(3, 2), party(4, 2)],
                4,
                100
            )
            .is_some()
        );
        assert!(
            matchmake_intact_parties(&[party(1, 3), party(2, 3), party(3, 2)], 4, 100).is_none()
        );
        let mut anchor = party(1, 3);
        anchor.regions.insert("sg".into());
        let mut other = party(3, 4);
        other.regions = BTreeSet::from(["sg".into()]);
        assert!(matchmake_intact_parties(&[anchor, party(2, 1), other], 4, 100).is_none());
    }

    #[test]
    fn rewind_history_matches_09_4_worked_example() {
        let mut hist = RewindHistory::default();
        let target = EntityId::new(1, 42);
        for t in 590..=602 {
            let (life_gen, continuous) = if t < 594 { (1, true) } else { (2, t != 594) };
            hist.record(
                t,
                vec![HistoricalTargetState {
                    id: target,
                    life_gen,
                    position: Vec3::new(t as f32, 0.0, 0.0),
                    continuous,
                }],
            );
        }
        // Target respawned at 594 -> querying viewed tick 591 against current life_gen 2 MUST block!
        assert!(hist.query_target(600, 597, 6, target, 2).unwrap().is_none());
        assert!(hist.query_target(602, 597, 6, target, 2).unwrap().is_none());
        // Querying intact continuous target at tick 598 succeeds.
        assert_eq!(
            hist.query_target(602, 602, 4, target, 2)
                .unwrap()
                .unwrap()
                .position
                .x,
            598.0
        );
    }

    #[test]
    fn prediction_replay_51_55_ack_53_and_reordered_reveal_behind_revoke() {
        let mut pred = PredictionBuffer::default();
        for seq in 51..=55u32 {
            pred.push(TickCommand::neutral(
                1,
                ConnectionGen(1),
                0,
                SeatId(0),
                seq,
                u64::from(seq),
            ));
        }
        let replayed: Vec<u32> = pred
            .acknowledge_and_replay(53)
            .into_iter()
            .map(|c| c.sequence)
            .collect();
        assert_eq!(replayed, vec![54, 55]);

        // Reordered reveal behind revoke never resurrects marker.
        let mut state = BTreeMap::new();
        let mut tombs = BTreeMap::new();
        let id = EntityId::new(1, 9);
        assert!(apply_op_with_tombstones(
            &mut state,
            &mut tombs,
            ReplicationOp::Tombstone {
                id,
                grant_revision: GrantRevision(5)
            }
        ));
        let mut rep = RecipientReplicator::new(1, SeatId(2), Some(TeamId(2)));
        let secret_src = [ReplicatedSource {
            id,
            team: Some(TeamId(1)),
            owner_seat: Some(SeatId(1)),
            audience: AudiencePolicy::Public,
            position: Vec3::ZERO,
            spawn_gen: 1,
        }];
        let hidden = TeamDisclosureRule {
            owner_team: TeamId(1),
            exact_revealed_to_enemies: false,
            hint_region: None,
            revision: GrantRevision(1),
        };
        assert!(rep.build_delta(1, &secret_src, &hidden).unwrap().is_none());
        let reveal = AllowAllDisclosure {
            revision: GrantRevision(4),
        };
        let delta = rep.build_delta(2, &secret_src, &reveal).unwrap().unwrap();
        assert!(!apply_op_with_tombstones(
            &mut state,
            &mut tombs,
            delta.ops[0].clone()
        ));
        assert!(!state.contains_key(&id));
        let fresh = AllowAllDisclosure {
            revision: GrantRevision(8),
        };
        let regrant = rep.build_delta(3, &secret_src, &fresh).unwrap().unwrap();
        assert!(apply_op_with_tombstones(
            &mut state,
            &mut tombs,
            regrant.ops[0].clone()
        ));
        assert!(!apply_op_with_tombstones(
            &mut state,
            &mut tombs,
            ReplicationOp::Tombstone {
                id,
                grant_revision: GrantRevision(7)
            }
        ));
        assert!(!apply_op_with_tombstones(
            &mut state,
            &mut tombs,
            delta.ops[0].clone()
        ));
        assert_eq!(state[&id].grant_revision, GrantRevision(8));
    }

    #[test]
    fn baseline_chunking_seat_reserve_ticket_and_bandwidth_budget() {
        let chunks = split_baseline(7, 1, 10, &[0xab; 1000], 300).unwrap();
        let mut asm = BaselineAssembler::default();
        let mut assembled = None;
        for ch in chunks.iter().rev() {
            assembled = asm.push(ch.clone()).unwrap();
        }
        assert_eq!(assembled.unwrap().len(), 1000);
        assert_eq!(asm.push(chunks[0].clone()).unwrap(), None);
        assert!(split_baseline(8, 1, 10, &vec![0; usize::from(u16::MAX) + 1], 1).is_err());

        let mut seats = SeatReservationTable::new(1800);
        seats.assign(SeatId(1), ConnectionGen(1));
        seats.mark_disconnected(SeatId(1), ConnectionGen(1), 100);
        assert!(!seats.is_current(SeatId(1), ConnectionGen(1)));
        let g2 = seats.reconnect(SeatId(1), 1000).unwrap();
        assert_eq!(g2, ConnectionGen(2));
        seats.mark_disconnected(SeatId(1), ConnectionGen(1), 1100);
        assert!(seats.is_current(SeatId(1), g2));
        assert!(!seats.is_current(SeatId(1), ConnectionGen(1)));

        let h = sha256(b"gp");
        let ticket = AdmissionTicket {
            server_id: "srv-1".into(),
            seat: SeatId(1),
            expires_at_sec: 100,
            protocol: 1,
            gameplay_hash: h,
            manifest_version: 2,
            connection_gen: g2,
        };
        assert!(
            validate_admission_ticket(&ticket, "srv-1", 50, &EngineVersions::default(), h, 2)
                .is_ok()
        );
        assert!(
            validate_admission_ticket(&ticket, "srv-1", 100, &EngineVersions::default(), h, 2)
                .is_err()
        );

        let mut up = BandwidthBudget::new(DEFAULT_UP_BYTES_PER_SEC);
        let mut down = BandwidthBudget::new(DEFAULT_DOWN_BYTES_PER_SEC);
        assert!(up.try_send(273).is_ok() && down.try_send(1280).is_ok());

        let bad_chunks = split_baseline(9, 1, 10, &[1; 600], 300).unwrap();
        let mut asm2 = BaselineAssembler::default();
        assert_eq!(asm2.push(bad_chunks[0].clone()).unwrap(), None);
        let mut tampered = bad_chunks[1].clone();
        tampered.total = 3;
        assert!(asm2.push(tampered).is_err());
        let mut wrong_tick = bad_chunks[1].clone();
        wrong_tick.tick += 1;
        assert!(asm2.push(wrong_tick).is_err());
        assert!(asm2.push(bad_chunks[1].clone()).unwrap().is_some());
    }

    #[test]
    fn prediction_discards_finalized_substitutions_and_rewind_rejects_gaps() {
        let mut prediction = PredictionBuffer::default();
        for tick in 1..=3 {
            prediction.push(TickCommand::neutral(
                1,
                ConnectionGen(1),
                0,
                SeatId(0),
                tick as u32,
                tick,
            ));
        }
        let replay = prediction.finalize_tick_and_replay(2);
        assert_eq!(
            replay
                .iter()
                .map(|cmd| cmd.intended_tick)
                .collect::<Vec<_>>(),
            [3]
        );

        let target = HistoricalTargetState {
            id: EntityId::new(1, 1),
            life_gen: 1,
            position: Vec3::ZERO,
            continuous: true,
        };
        let mut history = RewindHistory::default();
        history.record(10, vec![target]);
        history.record(12, vec![target]);
        assert_eq!(history.query_target(12, 12, 2, target.id, 1).unwrap(), None);
        assert_eq!(
            history.query_target(12, 12, 0, target.id, 1).unwrap(),
            Some(target)
        );
    }

    #[test]
    fn sequence_ack_window_preserves_packet_at_shift_64() {
        let mut window = SequenceAckWindow::default();
        assert!(window.record(0));
        assert!(window.record(64));
        assert!(window.is_acked(64));
        assert!(window.is_acked(0));
        assert!(!window.record(0));
        assert!(window.record(65));
        assert!(!window.is_acked(0));
        assert!(window.is_acked(64));
    }
}

//! Authoritative server command receiver enforcing RFC-1982 wraparound dedup, strict
//! `sequence`↔`intended_tick` monotonicity, bundle rate limits, playlist anti-tamper policy,
//! safe reconnect generations, bounded receipt history, and prioritized substitution cancels.

use std::collections::{BTreeMap, VecDeque};

use rg_core::{
    ActionEdge, ActionEdgeKind, ActionId, CommandValidationError, ConnectionGen, InputCategory,
    SeatId, TickCommand, quant,
};
use thiserror::Error;

use crate::mapper::{PlaylistInputPolicy, action_priority};
use crate::wire::{WireError, decode_input_bundle, seq_gt, seq_le, validate_command_invariants};

/// Rejection reason returned when validating or buffering an incoming command or bundle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum CommandRejectReason {
    /// Target seat is not registered.
    #[error("unknown seat")]
    UnknownSeat,
    /// Session/world epoch does not match the server epoch.
    #[error("session epoch mismatch")]
    EpochMismatch,
    /// Connection generation does not match or regressed on reconnect.
    #[error("connection generation mismatch")]
    ConnectionGenMismatch,
    /// Raw bundle failed wire decoding.
    #[error("wire decode error: {0}")]
    Wire(WireError),
    /// Command failed core quantization/range validation.
    #[error("invalid command")]
    InvalidCommand(CommandValidationError),
    /// Target tick was already finalized.
    #[error("command tick already finalized")]
    AlreadyFinalized,
    /// Command targets a past tick before `current_server_tick`.
    #[error("command tick is stale")]
    TickStale,
    /// Command exceeds the maximum allowed future admission lead window.
    #[error("command tick exceeds max lead window")]
    TickTooFarAhead,
    /// Sequence number was already finalized or already buffered.
    #[error("duplicate or obsolete command sequence")]
    DuplicateSequence,
    /// Sequence ordering conflicts with `intended_tick` ordering across finalized or buffered commands.
    #[error("sequence and intended_tick monotonicity violated")]
    SequenceTickOrderViolation,
    /// Per-seat command buffer is full.
    #[error("seat command buffer is full")]
    BufferFull,
    /// Per-seat bundle arrival rate limit exceeded for the current tick.
    #[error("seat bundle rate limit exceeded")]
    RateLimited,
    /// Device category is disallowed by the active [`PlaylistInputPolicy`].
    #[error("input category disallowed by playlist policy")]
    CategoryNotAllowed,
    /// Client attempted to spoof `NeutralFallback`, `Bot`, or `is_substituted`.
    #[error("spoofed command metadata rejected")]
    SpoofedCommand,
    /// Client sent non-zero `aim_assist` while playlist policy disables it.
    #[error("aim assist disabled by playlist policy")]
    UnauthorizedAimAssist,
    /// Client sent `aim_assist` exceeding playlist caps.
    #[error("aim assist exceeds playlist cap")]
    ExcessiveAimAssist,
}

/// Server receiver configuration and anti-tamper policy.
#[derive(Debug, Clone, Copy)]
pub struct ReceiverConfig {
    /// Authoritative session/world epoch.
    pub session_epoch: u64,
    /// Maximum future tick lead accepted ahead of `current_server_tick`.
    pub max_lead_ticks: u64,
    /// Maximum buffered future commands retained per seat.
    pub max_buffered_per_seat: usize,
    /// Maximum bundles accepted per seat per server tick.
    pub max_bundles_per_tick: u32,
    /// Maximum number of finalized receipts kept in bounded history.
    pub receipt_history_len: usize,
    /// Active playlist fairness and aim-assist validation policy.
    pub policy: PlaylistInputPolicy,
}

impl Default for ReceiverConfig {
    fn default() -> Self {
        Self {
            session_epoch: 0,
            max_lead_ticks: 8,
            max_buffered_per_seat: 16,
            max_bundles_per_tick: 4,
            receipt_history_len: 128,
            policy: PlaylistInputPolicy::default(),
        }
    }
}

/// Authoritative receipt emitted each time a seat tick is finalized.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FinalizedReceipt {
    /// Seat ID.
    pub seat: SeatId,
    /// Finalized simulation tick.
    pub tick: u64,
    /// Client sequence number, or `None` when the server substituted a command.
    pub sequence: Option<u32>,
    /// `true` if the server synthesized fallback input.
    pub is_substituted: bool,
    /// Client-reported rendered view tick (if provided).
    pub rendered_view_tick: Option<u64>,
    /// Connection generation active at finalization.
    pub connection_gen: ConnectionGen,
    /// Recorded input category.
    pub category: InputCategory,
}

/// Per-seat command ingestion and substitution telemetry.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SeatCommandStats {
    /// Total valid client commands buffered.
    pub accepted: u64,
    /// Total rejected commands or bundles.
    pub rejected: u64,
    /// Total ticks substituted with fallback input.
    pub substituted: u64,
    /// Total duplicate or obsolete sequence rejections.
    pub duplicates: u64,
    /// Total rate-limited bundles.
    pub rate_limited: u64,
    /// Last finalized client sequence number (`None` before first client command executes).
    pub last_acked_seq: Option<u32>,
    /// Last finalized tick index (`None` before first finalization).
    pub last_finalized_tick: Option<u64>,
}

#[derive(Debug)]
struct SeatQueue {
    connection_gen: ConnectionGen,
    connected: bool,
    has_finalized: bool,
    last_finalized_seq: u32,
    last_finalized_tick: Option<u64>,
    last_held_mask: u64,
    last_aim_q: (i32, i16),
    last_movement: Option<(u64, i16, i16)>,
    pending_disconnect_cancel_mask: u64,
    bundles_this_tick: u32,
    buffer: BTreeMap<u64, TickCommand>,
    stats: SeatCommandStats,
}

impl SeatQueue {
    fn new(connection_gen: ConnectionGen) -> Self {
        Self {
            connection_gen,
            connected: true,
            has_finalized: false,
            last_finalized_seq: 0,
            last_finalized_tick: None,
            last_held_mask: 0,
            last_aim_q: (0, 0),
            last_movement: None,
            pending_disconnect_cancel_mask: 0,
            bundles_this_tick: 0,
            buffer: BTreeMap::new(),
            stats: SeatCommandStats::default(),
        }
    }
}

/// Server-side authoritative command queue and finalizer keyed deterministically by [`SeatId`].
#[derive(Debug)]
pub struct ServerCommandReceiver {
    config: ReceiverConfig,
    seats: BTreeMap<SeatId, SeatQueue>,
    receipt_history: VecDeque<FinalizedReceipt>,
}

impl ServerCommandReceiver {
    /// Creates a new server receiver with the supplied config and playlist policy.
    pub fn new(config: ReceiverConfig) -> Self {
        Self {
            config,
            seats: BTreeMap::new(),
            receipt_history: VecDeque::new(),
        }
    }

    /// Registers a new seat or reconnects an existing seat with a strictly higher [`ConnectionGen`].
    ///
    /// Reconnecting preserves `last_finalized_tick`, `last_finalized_seq`, and cumulative stats,
    /// discards stale buffered commands from the old connection, and schedules `Canceled` edges for
    /// any bits that were held at disconnect.
    pub fn register_seat(
        &mut self,
        seat: SeatId,
        connection_gen: ConnectionGen,
    ) -> Result<(), CommandRejectReason> {
        if let Some(q) = self.seats.get_mut(&seat) {
            if connection_gen <= q.connection_gen {
                q.stats.rejected = q.stats.rejected.saturating_add(1);
                return Err(CommandRejectReason::ConnectionGenMismatch);
            }
            Self::clear_connection_input(q);
            q.connection_gen = connection_gen;
            q.connected = true;
            Ok(())
        } else {
            self.seats.insert(seat, SeatQueue::new(connection_gen));
            Ok(())
        }
    }

    /// Disconnects the current connection and neutralizes the seat at the next finalization.
    /// A delayed disconnect for an earlier connection leaves the replacement intact.
    pub fn disconnect_seat(&mut self, seat: SeatId, connection_gen: ConnectionGen) -> bool {
        let Some(queue) = self.seats.get_mut(&seat) else {
            return false;
        };
        if queue.connection_gen != connection_gen || !queue.connected {
            return false;
        }
        queue.connected = false;
        Self::clear_connection_input(queue);
        true
    }

    fn clear_connection_input(queue: &mut SeatQueue) {
        queue.pending_disconnect_cancel_mask |= queue.last_held_mask;
        queue.last_held_mask = 0;
        queue.last_movement = None;
        queue.buffer.clear();
        queue.bundles_this_tick = 0;
    }

    /// Resets per-seat bundle arrival counters at the start of a new server tick.
    pub fn reset_tick_rate_limits(&mut self) {
        for q in self.seats.values_mut() {
            q.bundles_this_tick = 0;
        }
    }

    /// Records one bundle arrival against `seat`'s per-tick rate limit.
    /// Returns `true` if allowed (`bundles_this_tick <= max_bundles_per_tick`), `false` if exceeded.
    pub fn record_bundle_arrival(&mut self, seat: SeatId) -> bool {
        let Some(q) = self.seats.get_mut(&seat) else {
            return false;
        };
        q.bundles_this_tick = q.bundles_this_tick.saturating_add(1);
        if q.bundles_this_tick > self.config.max_bundles_per_tick {
            q.stats.rate_limited = q.stats.rate_limited.saturating_add(1);
            q.stats.rejected = q.stats.rejected.saturating_add(1);
            false
        } else {
            true
        }
    }

    /// Decodes a raw wire bundle, increments `bundles_this_tick` exactly once, checks the rate
    /// limit, validates playlist policy, and ingests every command inside the bundle.
    pub fn ingest_bundle(
        &mut self,
        current_server_tick: u64,
        bytes: &[u8],
    ) -> Vec<Result<u64, CommandRejectReason>> {
        let bundle = match decode_input_bundle(bytes) {
            Ok(b) => b,
            Err(e) => {
                if bytes.len() >= crate::wire::BUNDLE_HEADER_BYTES {
                    let epoch = u64::from_le_bytes([
                        bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7], bytes[8],
                        bytes[9],
                    ]);
                    let conn_gen = ConnectionGen(u32::from_le_bytes([
                        bytes[10], bytes[11], bytes[12], bytes[13],
                    ]));
                    let seat = SeatId(u16::from_le_bytes([bytes[14], bytes[15]]));
                    if epoch == self.config.session_epoch
                        && let Some(q) = self.seats.get_mut(&seat)
                        && conn_gen == q.connection_gen
                    {
                        q.stats.rejected = q.stats.rejected.saturating_add(1);
                    }
                }
                return vec![Err(CommandRejectReason::Wire(e))];
            }
        };
        if bundle.session_epoch != self.config.session_epoch {
            if let Some(q) = self.seats.get_mut(&bundle.seat) {
                q.stats.rejected = q.stats.rejected.saturating_add(1);
            }
            return vec![Err(CommandRejectReason::EpochMismatch)];
        }
        let Some(q) = self.seats.get_mut(&bundle.seat) else {
            return vec![Err(CommandRejectReason::UnknownSeat)];
        };
        if !q.connected || bundle.connection_gen != q.connection_gen {
            q.stats.rejected = q.stats.rejected.saturating_add(1);
            return vec![Err(CommandRejectReason::ConnectionGenMismatch)];
        }

        q.bundles_this_tick = q.bundles_this_tick.saturating_add(1);
        if q.bundles_this_tick > self.config.max_bundles_per_tick {
            q.stats.rate_limited = q.stats.rate_limited.saturating_add(1);
            q.stats.rejected = q.stats.rejected.saturating_add(1);
            return vec![Err(CommandRejectReason::RateLimited)];
        }

        let mut results = Vec::with_capacity(bundle.commands.len());
        for cmd in bundle.commands {
            let tick = cmd.intended_tick;
            match self.ingest_command_inner(current_server_tick, cmd) {
                Ok(()) => results.push(Ok(tick)),
                Err(reason) => results.push(Err(reason)),
            }
        }
        results
    }

    /// Validates and buffers a single client command without incrementing `bundles_this_tick`.
    /// Prefer [`Self::ingest_bundle`] for networked datagrams.
    pub fn ingest_command(
        &mut self,
        current_server_tick: u64,
        cmd: TickCommand,
    ) -> Result<(), CommandRejectReason> {
        let Some(q) = self.seats.get(&cmd.seat) else {
            return Err(CommandRejectReason::UnknownSeat);
        };
        if q.bundles_this_tick > self.config.max_bundles_per_tick {
            return Err(CommandRejectReason::RateLimited);
        }
        self.ingest_command_inner(current_server_tick, cmd)
    }

    fn ingest_command_inner(
        &mut self,
        current_server_tick: u64,
        cmd: TickCommand,
    ) -> Result<(), CommandRejectReason> {
        if cmd.session_epoch != self.config.session_epoch {
            if let Some(q) = self.seats.get_mut(&cmd.seat) {
                q.stats.rejected = q.stats.rejected.saturating_add(1);
            }
            return Err(CommandRejectReason::EpochMismatch);
        }
        let Some(q) = self.seats.get_mut(&cmd.seat) else {
            return Err(CommandRejectReason::UnknownSeat);
        };
        if !q.connected || cmd.connection_gen != q.connection_gen {
            q.stats.rejected = q.stats.rejected.saturating_add(1);
            return Err(CommandRejectReason::ConnectionGenMismatch);
        }

        if let Err(err) = validate_policy(&self.config.policy, &cmd) {
            q.stats.rejected = q.stats.rejected.saturating_add(1);
            return Err(err);
        }
        if let Err(err) = cmd.validate() {
            q.stats.rejected = q.stats.rejected.saturating_add(1);
            return Err(CommandRejectReason::InvalidCommand(err));
        }
        if let Err(wire_err) = validate_command_invariants(&cmd) {
            q.stats.rejected = q.stats.rejected.saturating_add(1);
            return Err(match wire_err {
                WireError::InvalidCommand(c) => CommandRejectReason::InvalidCommand(c),
                other => CommandRejectReason::Wire(other),
            });
        }

        if let Some(last_tick) = q.last_finalized_tick
            && cmd.intended_tick <= last_tick
        {
            q.stats.rejected = q.stats.rejected.saturating_add(1);
            return Err(CommandRejectReason::AlreadyFinalized);
        }
        if cmd.intended_tick < current_server_tick {
            q.stats.rejected = q.stats.rejected.saturating_add(1);
            return Err(CommandRejectReason::TickStale);
        }
        if cmd.intended_tick > current_server_tick.saturating_add(self.config.max_lead_ticks) {
            q.stats.rejected = q.stats.rejected.saturating_add(1);
            return Err(CommandRejectReason::TickTooFarAhead);
        }

        // RFC-1982 dedup against finalized sequence (works even when last_finalized_seq == 0 and across u32::MAX wrap).
        if q.has_finalized && seq_le(cmd.sequence, q.last_finalized_seq) {
            q.stats.duplicates = q.stats.duplicates.saturating_add(1);
            q.stats.rejected = q.stats.rejected.saturating_add(1);
            return Err(CommandRejectReason::DuplicateSequence);
        }

        if q.buffer.contains_key(&cmd.intended_tick) {
            q.stats.duplicates = q.stats.duplicates.saturating_add(1);
            q.stats.rejected = q.stats.rejected.saturating_add(1);
            return Err(CommandRejectReason::DuplicateSequence);
        }

        // Check duplicate sequence and strict sequence↔intended_tick monotonicity against all buffered commands.
        for (&buf_tick, buf_cmd) in &q.buffer {
            if buf_cmd.sequence == cmd.sequence {
                q.stats.duplicates = q.stats.duplicates.saturating_add(1);
                q.stats.rejected = q.stats.rejected.saturating_add(1);
                return Err(CommandRejectReason::DuplicateSequence);
            }
            if buf_tick < cmd.intended_tick && !seq_gt(cmd.sequence, buf_cmd.sequence) {
                q.stats.rejected = q.stats.rejected.saturating_add(1);
                return Err(CommandRejectReason::SequenceTickOrderViolation);
            }
            if buf_tick > cmd.intended_tick && !seq_gt(buf_cmd.sequence, cmd.sequence) {
                q.stats.rejected = q.stats.rejected.saturating_add(1);
                return Err(CommandRejectReason::SequenceTickOrderViolation);
            }
        }

        if q.buffer.len() >= self.config.max_buffered_per_seat {
            q.stats.rejected = q.stats.rejected.saturating_add(1);
            return Err(CommandRejectReason::BufferFull);
        }

        q.buffer.insert(cmd.intended_tick, cmd);
        q.stats.accepted = q.stats.accepted.saturating_add(1);
        Ok(())
    }

    /// Finalizes exactly one command for `(seat, tick)`, returning `None` if `seat` is unknown or
    /// if `tick <= last_finalized_tick` (preventing double finalization).
    ///
    /// Holds movement for up to two missing ticks on the same connection and emits
    /// `ActionEdgeKind::Canceled` in deterministic combat-priority order, setting
    /// `edges_truncated = true` if more than 16 held bits required cancellation.
    pub fn finalize_tick_for_seat(&mut self, seat: SeatId, tick: u64) -> Option<TickCommand> {
        let q = self.seats.get_mut(&seat)?;
        if let Some(last) = q.last_finalized_tick
            && tick <= last
        {
            return None;
        }
        q.bundles_this_tick = 0;

        // Discard any obsolete buffered entries strictly earlier than `tick`.
        while let Some((&oldest_tick, _)) = q.buffer.first_key_value() {
            if oldest_tick < tick {
                q.buffer.pop_first();
            } else {
                break;
            }
        }

        let receipt;
        let cmd = if let Some(mut incoming) = q.buffer.remove(&tick) {
            if q.pending_disconnect_cancel_mask != 0 {
                let (mut cancel_edges, cancel_trunc) =
                    build_prioritized_cancels(q.pending_disconnect_cancel_mask);
                if cancel_trunc {
                    incoming.edges_truncated = true;
                }
                q.pending_disconnect_cancel_mask = 0;
                // Merge reconnect cancellations at subtick 0 ahead of fresh command edges.
                if !cancel_edges.is_empty() {
                    let existing = std::mem::take(&mut incoming.edges);
                    cancel_edges.extend(existing);
                    if cancel_edges.len() > quant::MAX_EDGES_PER_TICK {
                        incoming.edges_truncated = true;
                        cancel_edges.truncate(quant::MAX_EDGES_PER_TICK);
                    }
                    cancel_edges.sort_by_key(|e| e.subtick_offset_ns);
                    for (i, e) in cancel_edges.iter_mut().enumerate() {
                        e.order = i as u16;
                    }
                    incoming.edges = cancel_edges;
                }
            }
            q.has_finalized = true;
            q.last_finalized_seq = incoming.sequence;
            q.last_finalized_tick = Some(tick);
            q.last_held_mask = incoming.held_mask;
            q.last_aim_q = (incoming.aim_yaw_q, incoming.aim_pitch_q);
            q.last_movement = Some((tick, incoming.move_x_q, incoming.move_y_q));
            q.stats.last_acked_seq = Some(incoming.sequence);
            q.stats.last_finalized_tick = Some(tick);
            receipt = FinalizedReceipt {
                seat,
                tick,
                sequence: Some(incoming.sequence),
                is_substituted: false,
                rendered_view_tick: incoming.rendered_view_tick,
                connection_gen: q.connection_gen,
                category: incoming.category,
            };
            incoming
        } else {
            let cancel_mask = q.last_held_mask | q.pending_disconnect_cancel_mask;
            let (edges, truncated) = build_prioritized_cancels(cancel_mask);
            q.last_held_mask = 0;
            q.pending_disconnect_cancel_mask = 0;
            q.last_finalized_tick = Some(tick);
            q.stats.substituted = q.stats.substituted.saturating_add(1);
            q.stats.last_finalized_tick = Some(tick);

            let mut sub = TickCommand::neutral(
                self.config.session_epoch,
                q.connection_gen,
                0,
                seat,
                if q.has_finalized {
                    q.last_finalized_seq
                } else {
                    0
                },
                tick,
            );
            sub.aim_yaw_q = q.last_aim_q.0;
            sub.aim_pitch_q = q.last_aim_q.1;
            if let Some((last_tick, x, y)) = q.last_movement
                && tick - last_tick <= 2
            {
                sub.move_x_q = x;
                sub.move_y_q = y;
            }
            sub.edges = edges;
            sub.edges_truncated = truncated;
            sub.is_substituted = true;
            receipt = FinalizedReceipt {
                seat,
                tick,
                sequence: None,
                is_substituted: true,
                rendered_view_tick: None,
                connection_gen: q.connection_gen,
                category: InputCategory::NeutralFallback,
            };
            sub
        };

        if self.config.receipt_history_len > 0 {
            while self.receipt_history.len() >= self.config.receipt_history_len {
                self.receipt_history.pop_front();
            }
            self.receipt_history.push_back(receipt);
        }

        Some(cmd)
    }

    /// Returns bounded finalized receipt history ordered oldest-to-newest.
    pub fn receipt_history(&self) -> &VecDeque<FinalizedReceipt> {
        &self.receipt_history
    }

    /// Returns cumulative ingestion statistics for `seat`.
    pub fn seat_stats(&self, seat: SeatId) -> Option<&SeatCommandStats> {
        self.seats.get(&seat).map(|q| &q.stats)
    }

    /// Returns the last finalized client sequence number for `seat`, if any.
    pub fn last_acked_seq(&self, seat: SeatId) -> Option<u32> {
        self.seats.get(&seat).and_then(|q| q.stats.last_acked_seq)
    }

    /// Removes all queued commands strictly earlier than `tick`.
    pub fn prune_buffer_before(&mut self, tick: u64) {
        for q in self.seats.values_mut() {
            while let Some((&oldest_tick, _)) = q.buffer.first_key_value() {
                if oldest_tick < tick {
                    q.buffer.pop_first();
                } else {
                    break;
                }
            }
        }
    }
}

fn validate_policy(
    policy: &PlaylistInputPolicy,
    cmd: &TickCommand,
) -> Result<(), CommandRejectReason> {
    if cmd.is_substituted {
        return Err(CommandRejectReason::SpoofedCommand);
    }
    match cmd.category {
        InputCategory::KeyboardMouse => {
            if !policy.allow_kbm {
                return Err(CommandRejectReason::CategoryNotAllowed);
            }
        }
        InputCategory::Gamepad => {
            if !policy.allow_gamepad {
                return Err(CommandRejectReason::CategoryNotAllowed);
            }
        }
        InputCategory::Touch => {
            if !policy.allow_touch {
                return Err(CommandRejectReason::CategoryNotAllowed);
            }
        }
        InputCategory::TouchGyro => {
            if !policy.allow_gyro {
                return Err(CommandRejectReason::CategoryNotAllowed);
            }
        }
        InputCategory::Bot => {
            if !policy.allow_bot {
                return Err(CommandRejectReason::SpoofedCommand);
            }
        }
        InputCategory::NeutralFallback => {
            return Err(CommandRejectReason::SpoofedCommand);
        }
    }

    if cmd.aim_assist.yaw_q != 0 || cmd.aim_assist.pitch_q != 0 {
        if !policy.aim_assist.enabled {
            return Err(CommandRejectReason::UnauthorizedAimAssist);
        }
        let max_y = if policy.aim_assist.max_yaw_rad_per_tick.is_finite()
            && policy.aim_assist.max_yaw_rad_per_tick > 0.0
        {
            (f64::from(policy.aim_assist.max_yaw_rad_per_tick) * quant::ANGLE_STEPS_PER_RAD)
                .round_ties_even()
                .clamp(0.0, f64::from(quant::MAX_AIM_ASSIST_YAW_Q)) as i32
        } else {
            0
        };
        let max_p = if policy.aim_assist.max_pitch_rad_per_tick.is_finite()
            && policy.aim_assist.max_pitch_rad_per_tick > 0.0
        {
            (f64::from(policy.aim_assist.max_pitch_rad_per_tick) * quant::ANGLE_STEPS_PER_RAD)
                .round_ties_even()
                .clamp(0.0, f64::from(quant::MAX_AIM_ASSIST_PITCH_Q)) as i16
        } else {
            0
        };
        if !(-max_y..=max_y).contains(&cmd.aim_assist.yaw_q)
            || !(-max_p..=max_p).contains(&cmd.aim_assist.pitch_q)
        {
            return Err(CommandRejectReason::ExcessiveAimAssist);
        }
    }
    Ok(())
}

/// Builds deterministic priority-ordered `Canceled` edges for all held bits in `mask` (`2..64`).
/// Returns `(edges, truncated)` where `truncated == true` if more than 16 bits were set.
fn build_prioritized_cancels(mask: u64) -> (Vec<ActionEdge>, bool) {
    let mut actions = Vec::new();
    let remaining = mask & !0b11;
    if remaining == 0 {
        return (Vec::new(), false);
    }

    for bit in 2u32..64 {
        if (remaining & (1u64 << bit)) != 0
            && let Some(action) = bit_to_action(bit)
        {
            actions.push(action);
        }
    }

    actions.sort_by_key(|&a| (action_priority(a), a.bit_index().unwrap_or(63)));
    let truncated = actions.len() > quant::MAX_EDGES_PER_TICK;
    actions.truncate(quant::MAX_EDGES_PER_TICK);

    let edges = actions
        .into_iter()
        .enumerate()
        .map(|(i, action)| ActionEdge {
            action,
            kind: ActionEdgeKind::Canceled,
            subtick_offset_ns: 0,
            order: i as u16,
        })
        .collect();
    (edges, truncated)
}

const fn bit_to_action(bit: u32) -> Option<ActionId> {
    if bit < 2 || bit > 63 {
        return None;
    }
    ActionId::from_wire(bit as u8)
}

//! Authoritative server command receiver, deduplication, reordering, and missing-input substitution
//! (`docs/logic/09-multiplayer.md` §09.3).

use std::collections::{BTreeMap, HashMap};

use rg_contracts::{
    ActionEdge, ActionEdgeKind, ActionId, ConnectionGen, InputCategory, SeatId, Tick, TickCommand,
    WorldEpoch,
};

/// Configuration for [`ServerCommandReceiver`].
#[derive(Debug, Clone, Copy)]
pub struct ReceiverConfig {
    /// Expected world/session epoch.
    pub session_epoch: WorldEpoch,
    /// Maximum ticks ahead of current server tick allowed in a command (rejects speedhacks / future spam).
    pub max_future_lead_ticks: u64,
    /// Maximum buffered future commands per seat.
    pub max_buffer_len: usize,
    /// Maximum consecutive ticks to hold last movement axis when packets go missing (doc proposes 2).
    pub max_move_hold_ticks: u32,
    /// Maximum incoming bundles processed per seat per tick (rate limit).
    pub max_bundles_per_tick: u32,
}

impl Default for ReceiverConfig {
    fn default() -> Self {
        Self {
            session_epoch: WorldEpoch(0),
            max_future_lead_ticks: 12,
            max_buffer_len: 32,
            max_move_hold_ticks: 2,
            max_bundles_per_tick: 6,
        }
    }
}

/// Reason a single command or bundle was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandRejectReason {
    /// Unknown or unregistered seat.
    UnknownSeat,
    /// Wrong session/world epoch.
    WrongEpoch,
    /// Stale connection generation (seat reconnected on newer transport).
    StaleConnection,
    /// Sequence or tick was already finalized (duplicate / late packet).
    AlreadyFinalized,
    /// Intended tick exceeded `max_future_lead_ticks`.
    ExcessiveFutureLead,
    /// Seat exceeded per-tick packet rate limit.
    RateLimited,
    /// Buffer full.
    BufferFull,
}

/// Validation failure returned by receiver ingest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandValidationError {
    /// Seat that sent the packet.
    pub seat: SeatId,
    /// Sequence (if applicable).
    pub sequence: Option<u32>,
    /// Failure cause.
    pub reason: CommandRejectReason,
}

/// Receipt emitted whenever a server tick finalizes a seat command (including substitutions).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FinalizedReceipt {
    /// Seat index.
    pub seat: SeatId,
    /// Finalized server tick.
    pub server_tick: Tick,
    /// Last accepted command sequence acknowledged for client reconciliation.
    pub last_acked_seq: u32,
    /// `true` if the server substituted missing/disconnected input for this tick.
    pub substituted: bool,
}

/// Per-seat telemetry counters.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SeatCommandStats {
    /// Total valid commands buffered.
    pub accepted: u64,
    /// Total duplicates ignored/rejected.
    pub duplicates: u64,
    /// Total rejected invalid/stale commands.
    pub rejected: u64,
    /// Total ticks substituted due to loss or disconnect.
    pub substitutions: u64,
}

#[derive(Debug)]
struct SeatQueue {
    connection_gen: ConnectionGen,
    connected: bool,
    buffer: BTreeMap<u64, TickCommand>,
    last_finalized_seq: u32,
    last_finalized_tick: Option<Tick>,
    last_move_q: (i16, i16),
    last_held_mask: u64,
    last_aim_q: (i32, i16),
    missing_streak: u32,
    bundles_this_tick: u32,
    stats: SeatCommandStats,
}

impl SeatQueue {
    fn new(connection_gen: ConnectionGen) -> Self {
        Self {
            connection_gen,
            connected: true,
            buffer: BTreeMap::new(),
            last_finalized_seq: 0,
            last_finalized_tick: None,
            last_move_q: (0, 0),
            last_held_mask: 0,
            last_aim_q: (0, 0),
            missing_streak: 0,
            bundles_this_tick: 0,
            stats: SeatCommandStats::default(),
        }
    }
}

/// Authoritative server command buffer enforcing deduplication, strict connection-generation
/// validation, bounded reordering, and safe missing-input substitution (`docs/logic/09-multiplayer.md` §09.3).
#[derive(Debug)]
pub struct ServerCommandReceiver {
    config: ReceiverConfig,
    seats: HashMap<SeatId, SeatQueue>,
}

impl ServerCommandReceiver {
    /// Creates a new receiver with the given configuration.
    pub fn new(config: ReceiverConfig) -> Self {
        Self {
            config,
            seats: HashMap::new(),
        }
    }

    /// Registers or reconnects a seat with a new [`ConnectionGen`].
    ///
    /// Invalidates the previous connection generation and clears pending stale buffered commands.
    pub fn register_seat(&mut self, seat: SeatId, connection_gen: ConnectionGen) {
        self.seats.insert(seat, SeatQueue::new(connection_gen));
    }

    /// Marks a seat disconnected so subsequent ticks immediately emit neutral commands.
    pub fn mark_disconnected(&mut self, seat: SeatId) {
        if let Some(q) = self.seats.get_mut(&seat) {
            q.connected = false;
            q.buffer.clear();
            q.last_move_q = (0, 0);
        }
    }

    /// Ingests one decoded command for `current_server_tick`.
    pub fn ingest_command(
        &mut self,
        current_server_tick: Tick,
        cmd: TickCommand,
    ) -> Result<(), CommandValidationError> {
        let seat = cmd.seat;
        let seq = cmd.sequence;
        let Some(q) = self.seats.get_mut(&seat) else {
            return Err(CommandValidationError {
                seat,
                sequence: Some(seq),
                reason: CommandRejectReason::UnknownSeat,
            });
        };

        if cmd.session_epoch != self.config.session_epoch {
            q.stats.rejected += 1;
            return Err(CommandValidationError {
                seat,
                sequence: Some(seq),
                reason: CommandRejectReason::WrongEpoch,
            });
        }
        if cmd.connection_gen != q.connection_gen || !q.connected {
            q.stats.rejected += 1;
            return Err(CommandValidationError {
                seat,
                sequence: Some(seq),
                reason: CommandRejectReason::StaleConnection,
            });
        }
        if q.bundles_this_tick >= self.config.max_bundles_per_tick {
            q.stats.rejected += 1;
            return Err(CommandValidationError {
                seat,
                sequence: Some(seq),
                reason: CommandRejectReason::RateLimited,
            });
        }

        // Late or duplicate tick/sequence cannot reopen a finalized tick.
        if let Some(last_t) = q.last_finalized_tick {
            if cmd.intended_tick <= last_t {
                q.stats.duplicates += 1;
                return Err(CommandValidationError {
                    seat,
                    sequence: Some(seq),
                    reason: CommandRejectReason::AlreadyFinalized,
                });
            }
        }
        if seq <= q.last_finalized_seq && q.last_finalized_seq != 0 {
            q.stats.duplicates += 1;
            return Err(CommandValidationError {
                seat,
                sequence: Some(seq),
                reason: CommandRejectReason::AlreadyFinalized,
            });
        }

        if cmd.intended_tick.0 > current_server_tick.0.saturating_add(self.config.max_future_lead_ticks)
        {
            q.stats.rejected += 1;
            return Err(CommandValidationError {
                seat,
                sequence: Some(seq),
                reason: CommandRejectReason::ExcessiveFutureLead,
            });
        }

        if q.buffer.contains_key(&cmd.intended_tick.0) {
            q.stats.duplicates += 1;
            return Err(CommandValidationError {
                seat,
                sequence: Some(seq),
                reason: CommandRejectReason::AlreadyFinalized,
            });
        }

        if q.buffer.len() >= self.config.max_buffer_len {
            q.stats.rejected += 1;
            return Err(CommandValidationError {
                seat,
                sequence: Some(seq),
                reason: CommandRejectReason::BufferFull,
            });
        }

        q.stats.accepted += 1;
        q.buffer.insert(cmd.intended_tick.0, cmd);
        Ok(())
    }

    /// Counts an incoming network bundle against the seat's per-tick rate budget.
    pub fn record_bundle_arrival(&mut self, seat: SeatId) {
        if let Some(q) = self.seats.get_mut(&seat) {
            q.bundles_this_tick = q.bundles_this_tick.saturating_add(1);
        }
    }

    /// Finalizes exactly one command for `seat` on `server_tick`.
    ///
    /// If missing:
    /// - Connected seat: holds movement for up to `max_move_hold_ticks`, clears fire/look/edges,
    ///   then goes neutral.
    /// - Disconnected seat: immediately emits neutral command.
    /// - Any previously held action lost on substitution emits [`ActionEdgeKind::Canceled`]
    ///   (never a real `Released` edge, so charged actions cannot fire by packet loss!).
    pub fn finalize_tick_for_seat(
        &mut self,
        seat: SeatId,
        server_tick: Tick,
    ) -> Option<(TickCommand, FinalizedReceipt)> {
        let q = self.seats.get_mut(&seat)?;
        q.bundles_this_tick = 0;

        // Drop any stale buffered commands older than this tick.
        q.buffer.retain(|&t, _| t >= server_tick.0);

        if let Some(cmd) = q.buffer.remove(&server_tick.0) {
            q.last_finalized_seq = q.last_finalized_seq.max(cmd.sequence);
            q.last_finalized_tick = Some(server_tick);
            q.last_move_q = (cmd.move_x_q, cmd.move_y_q);
            q.last_held_mask = cmd.held_mask;
            q.last_aim_q = (cmd.aim_yaw_q, cmd.aim_pitch_q);
            q.missing_streak = 0;

            let receipt = FinalizedReceipt {
                seat,
                server_tick,
                last_acked_seq: q.last_finalized_seq,
                substituted: false,
            };
            return Some((cmd, receipt));
        }

        // Substitute missing command safely.
        q.missing_streak = q.missing_streak.saturating_add(1);
        q.stats.substitutions += 1;
        q.last_finalized_tick = Some(server_tick);

        let (move_x_q, move_y_q) = if q.connected && q.missing_streak <= self.config.max_move_hold_ticks {
            q.last_move_q
        } else {
            q.last_move_q = (0, 0);
            (0, 0)
        };

        // Emit synthetic Canceled edges for any previously held actions (never fire/release!).
        let mut edges = Vec::new();
        let prev_mask = q.last_held_mask;
        if prev_mask != 0 {
            let mut order = 0u16;
            for wire in 2u8..=63u8 {
                if let Some(action) = ActionId::from_wire(wire) {
                    if let Some(bit) = action.bit_index() {
                        if (prev_mask & (1u64 << bit)) != 0 {
                            edges.push(ActionEdge {
                                action,
                                kind: ActionEdgeKind::Canceled,
                                subtick_offset_ns: 0,
                                order,
                            });
                            order = order.saturating_add(1);
                            if edges.len() >= rg_contracts::input_handoff::quant::MAX_EDGES_PER_TICK {
                                break;
                            }
                        }
                    }
                }
            }
        }
        q.last_held_mask = 0;

        let sub = TickCommand {
            session_epoch: self.config.session_epoch,
            connection_gen: q.connection_gen,
            seat,
            sequence: q.last_finalized_seq,
            intended_tick: server_tick,
            category: InputCategory::NeutralFallback,
            move_x_q,
            move_y_q,
            look_yaw_delta_q: 0,
            look_pitch_delta_q: 0,
            aim_yaw_q: q.last_aim_q.0,
            aim_pitch_q: q.last_aim_q.1,
            edges,
            held_mask: 0,
            aim_assist: Default::default(),
            is_substituted: true,
        };

        let receipt = FinalizedReceipt {
            seat,
            server_tick,
            last_acked_seq: q.last_finalized_seq,
            substituted: true,
        };
        Some((sub, receipt))
    }

    /// Reads stats for a seat.
    pub fn stats(&self, seat: SeatId) -> Option<SeatCommandStats> {
        self.seats.get(&seat).map(|q| q.stats)
    }
}

//! Compact, bounded, panic-free binary wire codec for [`rg_core::TickCommand`] bundles.
//!
//! # Exact Wire Format (little-endian)
//!
//! - **Bundle header** (`BUNDLE_HEADER_BYTES = 16` B):
//!   - `version: u8` (1)
//!   - `count: u8` (1, must be in `1..=MAX_COMMANDS_PER_BUNDLE`)
//!   - `session_epoch: u64` (8)
//!   - `connection_gen: u32` (4)
//!   - `seat: u16` (2)
//! - **Per command base** (`COMMAND_BASE_BYTES = 45` B):
//!   - `sequence: u32` (4)
//!   - `focus_gen: u32` (4)
//!   - `intended_tick: u64` (8)
//!   - `category: u8` (1)
//!   - `edge_count: u8` (1, `0..=16`)
//!   - `flags: u8` (1; bit 0 = `has_aim_assist`, bit 1 = `has_rendered_view_tick`,
//!     bit 2 = `edges_truncated`, bits 3..=7 must be `0`)
//!   - `move_x_q: i16` (2)
//!   - `move_y_q: i16` (2)
//!   - `look_yaw_delta_q: i32` (4)
//!   - `look_pitch_delta_q: i32` (4)
//!   - `aim_yaw_q: i32` (4)
//!   - `aim_pitch_q: i16` (2)
//!   - `held_mask: u64` (8)
//! - **Optional `rendered_view_tick`** (`RENDERED_VIEW_TICK_BYTES = 8` B when bit 1 set): `u64`
//! - **Optional `aim_assist`** (`AIM_ASSIST_BYTES = 6` B when bit 0 set): `yaw_q: i32`, `pitch_q: i16`
//!   (non-canonical `(0, 0)` with flag set is rejected)
//! - **Each edge** (`EDGE_BYTES = 8` B):
//!   - `action: u8` (1, `0..=63`)
//!   - `kind: u8` (1, `0..=2`)
//!   - `subtick_offset_ns: u32` (4)
//!   - `order: u16` (2)
//!
//! Example exact sizes (no optional fields):
//! - `1 cmd, 0 edges`: `16 + 45 = 61` B
//! - `4 cmds, 0 edges`: `16 + 4 * 45 = 196` B
//! - `4 cmds, 2 edges`: `16 + 4 * (45 + 16) = 260` B
//! - `4 cmds, 2 edges + AA`: `16 + 4 * (45 + 16 + 6) = 284` B
//!
//! Total encoded bundle size is strictly capped at `MAX_BUNDLE_BYTES = 1200` B to remain inside
//! typical UDP/WebRTC safe MTU budgets without IP fragmentation.

use rg_core::{
    ActionEdge, ActionEdgeKind, ActionId, AimAssistAdjustment, CommandValidationError,
    ConnectionGen, InputCategory, SeatId, TickCommand, quant,
};
use thiserror::Error;

/// Current binary protocol version for input bundles.
pub const WIRE_VERSION: u8 = 1;
/// Maximum commands carried in a single bundle.
pub const MAX_COMMANDS_PER_BUNDLE: usize = 8;
/// Safe WebRTC/UDP MTU datagram ceiling in bytes.
pub const MAX_BUNDLE_BYTES: usize = 1200;
/// Exact encoded bundle header size in bytes.
pub const BUNDLE_HEADER_BYTES: usize = 16;
/// Exact fixed per-command base size in bytes (excluding optional fields and edges).
pub const COMMAND_BASE_BYTES: usize = 45;
/// Exact encoded size of optional `rendered_view_tick` in bytes.
pub const RENDERED_VIEW_TICK_BYTES: usize = 8;
/// Exact encoded size of optional `aim_assist` correction in bytes.
pub const AIM_ASSIST_BYTES: usize = 6;
/// Exact encoded size of one [`ActionEdge`] in bytes.
pub const EDGE_BYTES: usize = 8;

const FLAG_HAS_AIM_ASSIST: u8 = 1 << 0;
const FLAG_HAS_RENDERED_VIEW_TICK: u8 = 1 << 1;
const FLAG_EDGES_TRUNCATED: u8 = 1 << 2;
const FLAGS_ALLOWED_MASK: u8 =
    FLAG_HAS_AIM_ASSIST | FLAG_HAS_RENDERED_VIEW_TICK | FLAG_EDGES_TRUNCATED;

/// RFC-1982 serial number comparison: returns `true` if `a` is strictly newer than `b` (`u32`).
///
/// Half-range ambiguity (`a.wrapping_sub(b) == 0x8000_0000`) returns `false` in both directions.
#[inline]
pub const fn seq_gt(a: u32, b: u32) -> bool {
    (a.wrapping_sub(b) as i32) > 0
}

/// RFC-1982 serial number comparison: returns `true` if `a == b` or `a` is newer than `b`.
#[inline]
pub const fn seq_ge(a: u32, b: u32) -> bool {
    a == b || seq_gt(a, b)
}

/// RFC-1982 serial number comparison: returns `true` if `a` is equal to or older than `b`.
///
/// Note: for half-range ambiguous pairs (`diff == 0x8000_0000`), `!seq_gt(a, b)` returns `true`
/// so receivers reject absurd half-range jumps safely as stale/duplicate.
#[inline]
pub const fn seq_le(a: u32, b: u32) -> bool {
    !seq_gt(a, b)
}

/// Batch of strictly ordered commands sharing session, connection generation, and seat identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputBundle {
    /// World/session epoch.
    pub session_epoch: u64,
    /// Client connection generation.
    pub connection_gen: ConnectionGen,
    /// Owning seat ID.
    pub seat: SeatId,
    /// Commands sorted strictly ascending by RFC-1982 `sequence` and `intended_tick`.
    pub commands: Vec<TickCommand>,
}

/// Errors returned when encoding or decoding an [`InputBundle`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum WireError {
    /// Buffer ended before the declared header/command/edge payload finished.
    #[error("input bundle buffer is truncated")]
    Truncated,
    /// Input or encoded bundle exceeded [`MAX_BUNDLE_BYTES`].
    #[error("input bundle size {0} exceeds MTU ceiling")]
    BundleTooLarge(usize),
    /// Wire buffer contained unconsumed trailing bytes after the declared command count.
    #[error("input bundle contains {0} trailing byte(s)")]
    TrailingBytes(usize),
    /// Bundle version byte is unsupported.
    #[error("unsupported input wire version {0}")]
    UnsupportedVersion(u8),
    /// Bundle carried zero commands.
    #[error("input bundle must contain at least one command")]
    EmptyBundle,
    /// Bundle command count exceeded [`MAX_COMMANDS_PER_BUNDLE`].
    #[error("input bundle contains {0} commands (exceeds max)")]
    TooManyCommands(usize),
    /// Command edge count exceeded [`quant::MAX_EDGES_PER_TICK`].
    #[error("command contains {0} edges (exceeds max)")]
    TooManyEdges(usize),
    /// Encoded enum discriminant is invalid or unencodable on wire.
    #[error("invalid enum value in input bundle")]
    InvalidEnumValue,
    /// Reserved command flag bits were set.
    #[error("invalid reserved flag bits in input bundle: {0:#x}")]
    InvalidFlags(u8),
    /// `has_aim_assist` flag was set while `(yaw_q, pitch_q) == (0, 0)`.
    #[error("aim assist flag set with zero adjustment")]
    NonCanonicalAimAssist,
    /// A command field violated quantized range, unit-disk, or `held_mask` invariants.
    #[error("command value out of allowed wire range")]
    ValueOutOfRange,
    /// Command failed [`TickCommand::validate`].
    #[error("command validation failed")]
    InvalidCommand(CommandValidationError),
    /// Command sequence numbers, `intended_tick`s, or edge `(subtick_offset_ns, order)` were not strictly ascending.
    #[error("input bundle ordering invariant violated")]
    InvalidOrdering,
    /// Command header identity did not match its enclosing bundle header.
    #[error("command identity does not match bundle header")]
    IdentityMismatch,
    /// Client wire bundles cannot carry pre-substituted commands.
    #[error("substituted commands cannot be encoded on client wire")]
    CannotEncodeSubstituted,
}

/// Computes the exact wire byte length of one encoded command.
pub fn encoded_command_len(cmd: &TickCommand) -> usize {
    let mut len = COMMAND_BASE_BYTES;
    if cmd.rendered_view_tick.is_some() {
        len += RENDERED_VIEW_TICK_BYTES;
    }
    if cmd.aim_assist.yaw_q != 0 || cmd.aim_assist.pitch_q != 0 {
        len += AIM_ASSIST_BYTES;
    }
    len + cmd.edges.len().saturating_mul(EDGE_BYTES)
}

/// Computes the exact wire byte length of an [`InputBundle`].
pub fn encoded_bundle_len(bundle: &InputBundle) -> usize {
    let mut len = BUNDLE_HEADER_BYTES;
    for cmd in &bundle.commands {
        len = len.saturating_add(encoded_command_len(cmd));
    }
    len
}

/// Validates wire-level invariants on a single command without using `.abs()`.
pub(crate) fn validate_command_invariants(cmd: &TickCommand) -> Result<(), WireError> {
    cmd.validate().map_err(WireError::InvalidCommand)?;

    // Bits 0 and 1 represent continuous Move/Look axes and must never be marked held.
    if (cmd.held_mask & 0b11) != 0 {
        return Err(WireError::ValueOutOfRange);
    }

    // Reject impossible diagonals such as (32767, 32767) while permitting 1-step integer rounding.
    let mx = i64::from(cmd.move_x_q);
    let my = i64::from(cmd.move_y_q);
    let max_r = i64::from(quant::MAX_MOVE_Q) + 1;
    if mx * mx + my * my > max_r * max_r {
        return Err(WireError::ValueOutOfRange);
    }

    // Enforce strictly ascending (subtick_offset_ns, order) across edges.
    let mut prev_edge_key: Option<(u32, u16)> = None;
    for edge in &cmd.edges {
        let key = (edge.subtick_offset_ns, edge.order);
        if let Some(prev) = prev_edge_key
            && key <= prev
        {
            return Err(WireError::InvalidOrdering);
        }
        prev_edge_key = Some(key);
    }

    Ok(())
}

/// Serializes and strictly validates an [`InputBundle`] into wire bytes bounded by [`MAX_BUNDLE_BYTES`].
pub fn encode_input_bundle(bundle: &InputBundle) -> Result<Vec<u8>, WireError> {
    let count = bundle.commands.len();
    if count == 0 {
        return Err(WireError::EmptyBundle);
    }
    if count > MAX_COMMANDS_PER_BUNDLE {
        return Err(WireError::TooManyCommands(count));
    }

    let exact_len = encoded_bundle_len(bundle);
    if exact_len > MAX_BUNDLE_BYTES {
        return Err(WireError::BundleTooLarge(exact_len));
    }

    let mut out = Vec::with_capacity(exact_len);
    out.push(WIRE_VERSION);
    out.push(count as u8);
    out.extend_from_slice(&bundle.session_epoch.to_le_bytes());
    out.extend_from_slice(&bundle.connection_gen.0.to_le_bytes());
    out.extend_from_slice(&bundle.seat.0.to_le_bytes());

    let mut prev_seq: Option<u32> = None;
    let mut prev_tick: Option<u64> = None;

    for cmd in &bundle.commands {
        if cmd.session_epoch != bundle.session_epoch
            || cmd.connection_gen != bundle.connection_gen
            || cmd.seat != bundle.seat
        {
            return Err(WireError::IdentityMismatch);
        }
        if cmd.is_substituted {
            return Err(WireError::CannotEncodeSubstituted);
        }
        if let Some(ps) = prev_seq
            && !seq_gt(cmd.sequence, ps)
        {
            return Err(WireError::InvalidOrdering);
        }
        if let Some(pt) = prev_tick
            && cmd.intended_tick <= pt
        {
            return Err(WireError::InvalidOrdering);
        }
        prev_seq = Some(cmd.sequence);
        prev_tick = Some(cmd.intended_tick);

        validate_command_invariants(cmd)?;

        let has_aa = cmd.aim_assist.yaw_q != 0 || cmd.aim_assist.pitch_q != 0;
        let mut flags = 0u8;
        if has_aa {
            flags |= FLAG_HAS_AIM_ASSIST;
        }
        if cmd.rendered_view_tick.is_some() {
            flags |= FLAG_HAS_RENDERED_VIEW_TICK;
        }
        if cmd.edges_truncated {
            flags |= FLAG_EDGES_TRUNCATED;
        }

        out.extend_from_slice(&cmd.sequence.to_le_bytes());
        out.extend_from_slice(&cmd.focus_gen.to_le_bytes());
        out.extend_from_slice(&cmd.intended_tick.to_le_bytes());
        out.push(cmd.category as u8);
        out.push(cmd.edges.len() as u8);
        out.push(flags);
        out.extend_from_slice(&cmd.move_x_q.to_le_bytes());
        out.extend_from_slice(&cmd.move_y_q.to_le_bytes());
        out.extend_from_slice(&cmd.look_yaw_delta_q.to_le_bytes());
        out.extend_from_slice(&cmd.look_pitch_delta_q.to_le_bytes());
        out.extend_from_slice(&cmd.aim_yaw_q.to_le_bytes());
        out.extend_from_slice(&cmd.aim_pitch_q.to_le_bytes());
        out.extend_from_slice(&cmd.held_mask.to_le_bytes());

        if let Some(view_tick) = cmd.rendered_view_tick {
            out.extend_from_slice(&view_tick.to_le_bytes());
        }
        if has_aa {
            out.extend_from_slice(&cmd.aim_assist.yaw_q.to_le_bytes());
            out.extend_from_slice(&cmd.aim_assist.pitch_q.to_le_bytes());
        }
        for edge in &cmd.edges {
            let wire_action = edge
                .action
                .try_to_wire()
                .ok_or(WireError::InvalidEnumValue)?;
            out.push(wire_action);
            out.push(edge.kind as u8);
            out.extend_from_slice(&edge.subtick_offset_ns.to_le_bytes());
            out.extend_from_slice(&edge.order.to_le_bytes());
        }
    }

    debug_assert_eq!(out.len(), exact_len);
    Ok(out)
}

/// Decodes and strictly validates an [`InputBundle`] from wire bytes.
///
/// Rejects oversized datagrams, empty bundles, trailing bytes, reserved flag bits,
/// non-canonical zero aim assist, `i32::MIN`/`i16::MIN` extremes (without `.abs()`),
/// invalid enums, non-monotonic sequences/ticks, and misordered edges.
pub fn decode_input_bundle(bytes: &[u8]) -> Result<InputBundle, WireError> {
    if bytes.len() > MAX_BUNDLE_BYTES {
        return Err(WireError::BundleTooLarge(bytes.len()));
    }

    let mut r = Reader(bytes);
    let version = r.u8()?;
    if version != WIRE_VERSION {
        return Err(WireError::UnsupportedVersion(version));
    }
    let count = usize::from(r.u8()?);
    if count == 0 {
        return Err(WireError::EmptyBundle);
    }
    if count > MAX_COMMANDS_PER_BUNDLE {
        return Err(WireError::TooManyCommands(count));
    }
    let session_epoch = r.u64()?;
    let connection_gen = ConnectionGen(r.u32()?);
    let seat = SeatId(r.u16()?);

    let mut commands = Vec::with_capacity(count);
    let mut prev_seq: Option<u32> = None;
    let mut prev_tick: Option<u64> = None;

    for _ in 0..count {
        let sequence = r.u32()?;
        let focus_gen = r.u32()?;
        let intended_tick = r.u64()?;
        if let Some(ps) = prev_seq
            && !seq_gt(sequence, ps)
        {
            return Err(WireError::InvalidOrdering);
        }
        if let Some(pt) = prev_tick
            && intended_tick <= pt
        {
            return Err(WireError::InvalidOrdering);
        }
        prev_seq = Some(sequence);
        prev_tick = Some(intended_tick);

        let category = InputCategory::from_wire(r.u8()?).ok_or(WireError::InvalidEnumValue)?;
        let edge_count = usize::from(r.u8()?);
        if edge_count > quant::MAX_EDGES_PER_TICK {
            return Err(WireError::TooManyEdges(edge_count));
        }
        let flags = r.u8()?;
        if (flags & !FLAGS_ALLOWED_MASK) != 0 {
            return Err(WireError::InvalidFlags(flags));
        }
        let has_aa = (flags & FLAG_HAS_AIM_ASSIST) != 0;
        let has_view_tick = (flags & FLAG_HAS_RENDERED_VIEW_TICK) != 0;
        let edges_truncated = (flags & FLAG_EDGES_TRUNCATED) != 0;

        let move_x_q = r.i16()?;
        let move_y_q = r.i16()?;
        let look_yaw_delta_q = r.i32()?;
        let look_pitch_delta_q = r.i32()?;
        let aim_yaw_q = r.i32()?;
        let aim_pitch_q = r.i16()?;
        let held_mask = r.u64()?;

        let rendered_view_tick = if has_view_tick { Some(r.u64()?) } else { None };
        let aim_assist = if has_aa {
            let yaw_q = r.i32()?;
            let pitch_q = r.i16()?;
            if yaw_q == 0 && pitch_q == 0 {
                return Err(WireError::NonCanonicalAimAssist);
            }
            AimAssistAdjustment { yaw_q, pitch_q }
        } else {
            AimAssistAdjustment::default()
        };

        let mut edges = Vec::with_capacity(edge_count);
        for _ in 0..edge_count {
            let action = ActionId::from_wire(r.u8()?).ok_or(WireError::InvalidEnumValue)?;
            let kind = ActionEdgeKind::from_wire(r.u8()?).ok_or(WireError::InvalidEnumValue)?;
            let subtick_offset_ns = r.u32()?;
            let order = r.u16()?;
            edges.push(ActionEdge {
                action,
                kind,
                subtick_offset_ns,
                order,
            });
        }

        let cmd = TickCommand {
            session_epoch,
            connection_gen,
            focus_gen,
            seat,
            sequence,
            intended_tick,
            rendered_view_tick,
            category,
            move_x_q,
            move_y_q,
            look_yaw_delta_q,
            look_pitch_delta_q,
            aim_yaw_q,
            aim_pitch_q,
            edges,
            edges_truncated,
            held_mask,
            aim_assist,
            is_substituted: false,
        };
        validate_command_invariants(&cmd)?;
        commands.push(cmd);
    }

    if !r.is_empty() {
        return Err(WireError::TrailingBytes(r.remaining()));
    }

    Ok(InputBundle {
        session_epoch,
        connection_gen,
        seat,
        commands,
    })
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn remaining(&self) -> usize {
        self.0.len()
    }

    fn take<const N: usize>(&mut self) -> Result<[u8; N], WireError> {
        if self.0.len() < N {
            return Err(WireError::Truncated);
        }
        let (head, tail) = self.0.split_at(N);
        self.0 = tail;
        let mut arr = [0u8; N];
        arr.copy_from_slice(head);
        Ok(arr)
    }

    fn u8(&mut self) -> Result<u8, WireError> {
        Ok(self.take::<1>()?[0])
    }

    fn i16(&mut self) -> Result<i16, WireError> {
        Ok(i16::from_le_bytes(self.take::<2>()?))
    }

    fn u16(&mut self) -> Result<u16, WireError> {
        Ok(u16::from_le_bytes(self.take::<2>()?))
    }

    fn i32(&mut self) -> Result<i32, WireError> {
        Ok(i32::from_le_bytes(self.take::<4>()?))
    }

    fn u32(&mut self) -> Result<u32, WireError> {
        Ok(u32::from_le_bytes(self.take::<4>()?))
    }

    fn u64(&mut self) -> Result<u64, WireError> {
        Ok(u64::from_le_bytes(self.take::<8>()?))
    }
}

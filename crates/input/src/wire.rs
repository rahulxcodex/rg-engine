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
    /// Wire integrity checksum (CRC-32C) verification failed.
    #[error("input bundle checksum mismatch")]
    ChecksumMismatch,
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

/// Wire protocol version 2 (delta-compressed zigzag varints + CRC-32C integrity trailer).
pub const WIRE_VERSION_V2: u8 = 2;

fn crc32c(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0x82f6_3b78 & mask);
        }
    }
    !crc
}

fn push_varint_u64(out: &mut Vec<u8>, mut val: u64) {
    loop {
        let mut byte = (val & 0x7f) as u8;
        val >>= 7;
        if val != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if val == 0 {
            break;
        }
    }
}

fn read_varint_u64(r: &mut Reader<'_>) -> Result<u64, WireError> {
    let mut result = 0u64;
    let mut shift = 0u32;
    for _ in 0..10 {
        let b = r.u8()?;
        if shift == 63 && b > 1 {
            return Err(WireError::ValueOutOfRange);
        }
        result |= u64::from(b & 0x7f) << shift;
        if b & 0x80 == 0 {
            return Ok(result);
        }
        shift += 7;
    }
    Err(WireError::ValueOutOfRange)
}

const fn zigzag_i64(v: i64) -> u64 {
    ((v << 1) ^ (v >> 63)) as u64
}

const fn unzigzag_i64(u: u64) -> i64 {
    ((u >> 1) as i64) ^ (-((u & 1) as i64))
}

/// Encodes an [`InputBundle`] using `WIRE_VERSION_V2` lossless delta compression + CRC-32C trailer.
///
/// Compared to `WIRE_VERSION = 1`, steady-state held movement/aim packets shrink substantially
/// via per-field presence masks, zigzag LEB128 varints, and XOR `held_mask` encoding while
/// preserving every field of [`TickCommand`] identically.
pub fn encode_input_bundle_v2(bundle: &InputBundle) -> Result<Vec<u8>, WireError> {
    let count = bundle.commands.len();
    if count == 0 {
        return Err(WireError::EmptyBundle);
    }
    if count > MAX_COMMANDS_PER_BUNDLE {
        return Err(WireError::TooManyCommands(count));
    }

    let mut out = Vec::with_capacity(64);
    out.push(WIRE_VERSION_V2);
    push_varint_u64(&mut out, bundle.session_epoch);
    push_varint_u64(&mut out, u64::from(bundle.connection_gen.0));
    push_varint_u64(&mut out, u64::from(bundle.seat.0));
    out.push(count as u8);

    let mut prev_seq: Option<u32> = None;
    let mut prev_focus = 0u32;
    let mut prev_tick: Option<u64> = None;
    let mut prev_held = 0u64;
    let mut prev_mx = 0i16;
    let mut prev_my = 0i16;
    let mut prev_yaw = 0i32;
    let mut prev_pitch = 0i16;

    for (idx, cmd) in bundle.commands.iter().enumerate() {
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
        validate_command_invariants(cmd)?;

        let has_aa = cmd.aim_assist.yaw_q != 0 || cmd.aim_assist.pitch_q != 0;
        let mut mask = 0u16;
        if idx == 0 || cmd.sequence != prev_seq.unwrap_or(0).wrapping_add(1) {
            mask |= 1 << 0;
        }
        if idx == 0 || cmd.intended_tick != prev_tick.unwrap_or(0).saturating_add(1) {
            mask |= 1 << 1;
        }
        if cmd.focus_gen != prev_focus {
            mask |= 1 << 2;
        }
        if cmd.move_x_q != prev_mx || cmd.move_y_q != prev_my {
            mask |= 1 << 3;
        }
        if cmd.look_yaw_delta_q != 0 || cmd.look_pitch_delta_q != 0 {
            mask |= 1 << 4;
        }
        if cmd.aim_yaw_q != prev_yaw || cmd.aim_pitch_q != prev_pitch {
            mask |= 1 << 5;
        }
        if cmd.held_mask != prev_held {
            mask |= 1 << 6;
        }
        if !cmd.edges.is_empty() || cmd.edges_truncated {
            mask |= 1 << 7;
        }
        if cmd.rendered_view_tick.is_some() {
            mask |= 1 << 8;
        }
        if has_aa {
            mask |= 1 << 9;
        }

        out.extend_from_slice(&mask.to_le_bytes());
        if mask & (1 << 0) != 0 {
            push_varint_u64(&mut out, u64::from(cmd.sequence));
        }
        if mask & (1 << 1) != 0 {
            push_varint_u64(&mut out, cmd.intended_tick);
        }
        if mask & (1 << 2) != 0 {
            push_varint_u64(&mut out, u64::from(cmd.focus_gen));
        }
        if mask & (1 << 3) != 0 {
            push_varint_u64(
                &mut out,
                zigzag_i64(i64::from(cmd.move_x_q) - i64::from(prev_mx)),
            );
            push_varint_u64(
                &mut out,
                zigzag_i64(i64::from(cmd.move_y_q) - i64::from(prev_my)),
            );
        }
        if mask & (1 << 4) != 0 {
            push_varint_u64(&mut out, zigzag_i64(i64::from(cmd.look_yaw_delta_q)));
            push_varint_u64(&mut out, zigzag_i64(i64::from(cmd.look_pitch_delta_q)));
        }
        if mask & (1 << 5) != 0 {
            push_varint_u64(
                &mut out,
                zigzag_i64(i64::from(cmd.aim_yaw_q) - i64::from(prev_yaw)),
            );
            push_varint_u64(
                &mut out,
                zigzag_i64(i64::from(cmd.aim_pitch_q) - i64::from(prev_pitch)),
            );
        }
        if mask & (1 << 6) != 0 {
            push_varint_u64(&mut out, cmd.held_mask ^ prev_held);
        }
        if mask & (1 << 7) != 0 {
            let count_byte = (cmd.edges.len() as u8) | if cmd.edges_truncated { 0x80 } else { 0 };
            out.push(count_byte);
            for e in &cmd.edges {
                let wire_action = e.action.try_to_wire().ok_or(WireError::InvalidEnumValue)?;
                out.push(wire_action);
                out.push(e.kind as u8);
                push_varint_u64(&mut out, u64::from(e.subtick_offset_ns));
                push_varint_u64(&mut out, u64::from(e.order));
            }
        }
        if let Some(vt) = cmd.rendered_view_tick {
            push_varint_u64(&mut out, vt);
        }
        if has_aa {
            push_varint_u64(&mut out, zigzag_i64(i64::from(cmd.aim_assist.yaw_q)));
            push_varint_u64(&mut out, zigzag_i64(i64::from(cmd.aim_assist.pitch_q)));
        }
        out.push(cmd.category as u8);

        prev_seq = Some(cmd.sequence);
        prev_focus = cmd.focus_gen;
        prev_tick = Some(cmd.intended_tick);
        prev_held = cmd.held_mask;
        prev_mx = cmd.move_x_q;
        prev_my = cmd.move_y_q;
        prev_yaw = cmd.aim_yaw_q;
        prev_pitch = cmd.aim_pitch_q;
    }

    let crc = crc32c(&out);
    out.extend_from_slice(&crc.to_le_bytes());
    if out.len() > MAX_BUNDLE_BYTES {
        return Err(WireError::BundleTooLarge(out.len()));
    }
    Ok(out)
}

/// Decodes and CRC-32C-verifies a `WIRE_VERSION_V2` delta-compressed [`InputBundle`].
pub fn decode_input_bundle_v2(bytes: &[u8]) -> Result<InputBundle, WireError> {
    if bytes.len() < 5 {
        return Err(WireError::Truncated);
    }
    if bytes.len() > MAX_BUNDLE_BYTES {
        return Err(WireError::BundleTooLarge(bytes.len()));
    }
    let (payload, trailer) = bytes.split_at(bytes.len() - 4);
    let expected_crc = u32::from_le_bytes(trailer.try_into().unwrap());
    if crc32c(payload) != expected_crc {
        return Err(WireError::ChecksumMismatch);
    }

    let mut r = Reader(payload);
    let version = r.u8()?;
    if version != WIRE_VERSION_V2 {
        return Err(WireError::UnsupportedVersion(version));
    }
    let session_epoch = read_varint_u64(&mut r)?;
    let connection_gen = ConnectionGen(
        u32::try_from(read_varint_u64(&mut r)?).map_err(|_| WireError::ValueOutOfRange)?,
    );
    let seat =
        SeatId(u16::try_from(read_varint_u64(&mut r)?).map_err(|_| WireError::ValueOutOfRange)?);
    let count = usize::from(r.u8()?);
    if count == 0 {
        return Err(WireError::EmptyBundle);
    }
    if count > MAX_COMMANDS_PER_BUNDLE {
        return Err(WireError::TooManyCommands(count));
    }

    const V2_MASK_ALLOWED: u16 = (1 << 10) - 1;
    let mut commands = Vec::with_capacity(count);
    let mut prev_seq: Option<u32> = None;
    let mut prev_focus = 0u32;
    let mut prev_tick: Option<u64> = None;
    let mut prev_held = 0u64;
    let mut prev_mx = 0i16;
    let mut prev_my = 0i16;
    let mut prev_yaw = 0i32;
    let mut prev_pitch = 0i16;

    for idx in 0..count {
        let mask = r.u16()?;
        if (mask & !V2_MASK_ALLOWED) != 0 {
            return Err(WireError::InvalidFlags((mask >> 8) as u8));
        }
        let sequence = if mask & (1 << 0) != 0 {
            u32::try_from(read_varint_u64(&mut r)?).map_err(|_| WireError::ValueOutOfRange)?
        } else if idx == 0 {
            return Err(WireError::ValueOutOfRange);
        } else {
            prev_seq.unwrap_or(0).wrapping_add(1)
        };
        let intended_tick = if mask & (1 << 1) != 0 {
            read_varint_u64(&mut r)?
        } else if idx == 0 {
            return Err(WireError::ValueOutOfRange);
        } else {
            prev_tick.unwrap_or(0).saturating_add(1)
        };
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
        let focus_gen = if mask & (1 << 2) != 0 {
            u32::try_from(read_varint_u64(&mut r)?).map_err(|_| WireError::ValueOutOfRange)?
        } else {
            prev_focus
        };
        let (move_x_q, move_y_q) = if mask & (1 << 3) != 0 {
            let dx = unzigzag_i64(read_varint_u64(&mut r)?);
            let dy = unzigzag_i64(read_varint_u64(&mut r)?);
            (
                i16::try_from(i64::from(prev_mx) + dx).map_err(|_| WireError::ValueOutOfRange)?,
                i16::try_from(i64::from(prev_my) + dy).map_err(|_| WireError::ValueOutOfRange)?,
            )
        } else {
            (prev_mx, prev_my)
        };
        let (look_yaw_delta_q, look_pitch_delta_q) = if mask & (1 << 4) != 0 {
            (
                i32::try_from(unzigzag_i64(read_varint_u64(&mut r)?))
                    .map_err(|_| WireError::ValueOutOfRange)?,
                i32::try_from(unzigzag_i64(read_varint_u64(&mut r)?))
                    .map_err(|_| WireError::ValueOutOfRange)?,
            )
        } else {
            (0, 0)
        };
        let (aim_yaw_q, aim_pitch_q) = if mask & (1 << 5) != 0 {
            let dyaw = unzigzag_i64(read_varint_u64(&mut r)?);
            let dpitch = unzigzag_i64(read_varint_u64(&mut r)?);
            (
                i32::try_from(i64::from(prev_yaw) + dyaw)
                    .map_err(|_| WireError::ValueOutOfRange)?,
                i16::try_from(i64::from(prev_pitch) + dpitch)
                    .map_err(|_| WireError::ValueOutOfRange)?,
            )
        } else {
            (prev_yaw, prev_pitch)
        };
        let held_mask = if mask & (1 << 6) != 0 {
            prev_held ^ read_varint_u64(&mut r)?
        } else {
            prev_held
        };
        let (edges, edges_truncated) = if mask & (1 << 7) != 0 {
            let cb = r.u8()?;
            let trunc = cb & 0x80 != 0;
            let ec = usize::from(cb & 0x7f);
            if ec > quant::MAX_EDGES_PER_TICK {
                return Err(WireError::TooManyEdges(ec));
            }
            let mut list = Vec::with_capacity(ec);
            for _ in 0..ec {
                let action = ActionId::from_wire(r.u8()?).ok_or(WireError::InvalidEnumValue)?;
                let kind = ActionEdgeKind::from_wire(r.u8()?).ok_or(WireError::InvalidEnumValue)?;
                let subtick_offset_ns = u32::try_from(read_varint_u64(&mut r)?)
                    .map_err(|_| WireError::ValueOutOfRange)?;
                let order = u16::try_from(read_varint_u64(&mut r)?)
                    .map_err(|_| WireError::ValueOutOfRange)?;
                list.push(ActionEdge {
                    action,
                    kind,
                    subtick_offset_ns,
                    order,
                });
            }
            (list, trunc)
        } else {
            (Vec::new(), false)
        };
        let rendered_view_tick = if mask & (1 << 8) != 0 {
            Some(read_varint_u64(&mut r)?)
        } else {
            None
        };
        let aim_assist = if mask & (1 << 9) != 0 {
            let yaw_q = i32::try_from(unzigzag_i64(read_varint_u64(&mut r)?))
                .map_err(|_| WireError::ValueOutOfRange)?;
            let pitch_q = i16::try_from(unzigzag_i64(read_varint_u64(&mut r)?))
                .map_err(|_| WireError::ValueOutOfRange)?;
            if yaw_q == 0 && pitch_q == 0 {
                return Err(WireError::NonCanonicalAimAssist);
            }
            AimAssistAdjustment { yaw_q, pitch_q }
        } else {
            AimAssistAdjustment::default()
        };
        let category = InputCategory::from_wire(r.u8()?).ok_or(WireError::InvalidEnumValue)?;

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
        prev_seq = Some(cmd.sequence);
        prev_focus = cmd.focus_gen;
        prev_tick = Some(cmd.intended_tick);
        prev_held = cmd.held_mask;
        prev_mx = cmd.move_x_q;
        prev_my = cmd.move_y_q;
        prev_yaw = cmd.aim_yaw_q;
        prev_pitch = cmd.aim_pitch_q;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v2_codec_round_trips_and_compresses_steady_state() {
        let mut cmds = Vec::new();
        for i in 0..4u32 {
            cmds.push(TickCommand {
                session_epoch: 9,
                connection_gen: ConnectionGen(3),
                focus_gen: 2,
                seat: SeatId(1),
                sequence: 100 + i,
                intended_tick: 500 + u64::from(i),
                rendered_view_tick: if i == 3 { Some(499) } else { None },
                category: InputCategory::KeyboardMouse,
                move_x_q: 0,
                move_y_q: 32_767,
                look_yaw_delta_q: 0,
                look_pitch_delta_q: 0,
                aim_yaw_q: 10_000,
                aim_pitch_q: -250,
                edges: if i == 1 {
                    vec![ActionEdge {
                        action: ActionId::Fire,
                        kind: ActionEdgeKind::Pressed,
                        subtick_offset_ns: 2_500_000,
                        order: 0,
                    }]
                } else {
                    Vec::new()
                },
                edges_truncated: false,
                held_mask: 1u64 << ActionId::Sprint.bit_index().unwrap(),
                aim_assist: if i == 2 {
                    AimAssistAdjustment {
                        yaw_q: 12,
                        pitch_q: -3,
                    }
                } else {
                    AimAssistAdjustment::default()
                },
                is_substituted: false,
            });
        }
        let bundle = InputBundle {
            session_epoch: 9,
            connection_gen: ConnectionGen(3),
            seat: SeatId(1),
            commands: cmds,
        };
        let v1 = encode_input_bundle(&bundle).unwrap();
        let mut v2 = encode_input_bundle_v2(&bundle).unwrap();
        assert!(
            v2.len() < v1.len(),
            "v2={} should be smaller than v1={}",
            v2.len(),
            v1.len()
        );
        assert_eq!(decode_input_bundle_v2(&v2).unwrap(), bundle);
        v2[4] ^= 0x01;
        assert_eq!(
            decode_input_bundle_v2(&v2),
            Err(WireError::ChecksumMismatch)
        );
    }
}

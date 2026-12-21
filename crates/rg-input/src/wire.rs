//! Compact deterministic binary wire codec for overlapping input bundles (`docs/logic/09-multiplayer.md` §09.2–09.3).
//!
//! At 30 Hz sends carrying 2 new 60 Hz commands + a small redundant tail, the target payload
//! budget is **≤ 273 bytes per packet** on average. Each encoded command uses ~31 bytes base
//! (+ 7 bytes per discrete edge), easily fitting 4–6 commands well under 273 bytes!

use rg_contracts::{
    quant, ActionEdge, ActionEdgeKind, ActionId, AimAssistAdjustment, ConnectionGen, InputCategory,
    SeatId, Tick, TickCommand, WorldEpoch,
};

/// Wire format magic/version byte (`RG` input v1).
const WIRE_VERSION: u8 = 0x01;
/// Hard cap on commands per datagram bundle (rejects amplification/malformed payloads).
pub const MAX_COMMANDS_PER_BUNDLE: usize = 8;

/// Datagram payload containing sequenced commands (newest + recent redundant tail).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputBundle {
    /// Session/world epoch.
    pub session_epoch: WorldEpoch,
    /// Connection generation (rejects stale connections after reconnect).
    pub connection_gen: ConnectionGen,
    /// Owning seat.
    pub seat: SeatId,
    /// Commands ordered oldest-to-newest.
    pub commands: Vec<TickCommand>,
}

/// Errors returned when encoding or decoding an [`InputBundle`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WireError {
    /// Input slice was truncated.
    Truncated,
    /// Unsupported wire format version byte.
    UnsupportedVersion(u8),
    /// Too many commands in bundle (exceeds `MAX_COMMANDS_PER_BUNDLE`).
    TooManyCommands(usize),
    /// Too many edges in one command (exceeds `quant::MAX_EDGES_PER_TICK`).
    TooManyEdges(usize),
    /// Invalid enum byte in category, action, or edge kind.
    InvalidEnumValue,
    /// Look delta or move value exceeded protocol sanity bounds.
    ValueOutOfRange,
    /// Commands were not strictly consecutive/increasing in sequence or tick.
    InvalidOrdering,
    /// A command's epoch, connection generation, or seat did not match the bundle header.
    HeaderMismatch,
}

/// Encodes an [`InputBundle`] into a compact little-endian byte buffer.
pub fn encode_input_bundle(bundle: &InputBundle) -> Result<Vec<u8>, WireError> {
    if bundle.commands.len() > MAX_COMMANDS_PER_BUNDLE {
        return Err(WireError::TooManyCommands(bundle.commands.len()));
    }
    let mut out = Vec::with_capacity(16 + bundle.commands.len() * 40);
    out.push(WIRE_VERSION);
    out.push(bundle.commands.len() as u8);
    out.extend_from_slice(&bundle.session_epoch.0.to_le_bytes());
    out.extend_from_slice(&bundle.connection_gen.0.to_le_bytes());
    out.extend_from_slice(&bundle.seat.0.to_le_bytes());

    let mut prev_seq: Option<u32> = None;
    for cmd in &bundle.commands {
        if cmd.session_epoch != bundle.session_epoch
            || cmd.connection_gen != bundle.connection_gen
            || cmd.seat != bundle.seat
        {
            return Err(WireError::HeaderMismatch);
        }
        if let Some(ps) = prev_seq {
            if cmd.sequence <= ps {
                return Err(WireError::InvalidOrdering);
            }
        }
        prev_seq = Some(cmd.sequence);
        if cmd.edges.len() > quant::MAX_EDGES_PER_TICK {
            return Err(WireError::TooManyEdges(cmd.edges.len()));
        }
        if cmd.move_x_q == i16::MIN || cmd.move_y_q == i16::MIN {
            return Err(WireError::ValueOutOfRange);
        }
        if cmd.look_yaw_delta_q.abs() > quant::MAX_LOOK_DELTA_Q
            || cmd.look_pitch_delta_q.abs() > quant::MAX_LOOK_DELTA_Q
        {
            return Err(WireError::ValueOutOfRange);
        }

        out.extend_from_slice(&cmd.sequence.to_le_bytes());
        out.extend_from_slice(&cmd.intended_tick.0.to_le_bytes());
        out.push(cmd.category as u8);
        out.push(cmd.edges.len() as u8);
        out.extend_from_slice(&cmd.move_x_q.to_le_bytes());
        out.extend_from_slice(&cmd.move_y_q.to_le_bytes());
        out.extend_from_slice(&cmd.look_yaw_delta_q.to_le_bytes());
        out.extend_from_slice(&cmd.look_pitch_delta_q.to_le_bytes());
        out.extend_from_slice(&cmd.aim_yaw_q.to_le_bytes());
        out.extend_from_slice(&cmd.aim_pitch_q.to_le_bytes());
        out.extend_from_slice(&cmd.held_mask.to_le_bytes());
        let has_aa = cmd.aim_assist.yaw_q != 0 || cmd.aim_assist.pitch_q != 0;
        out.push(u8::from(has_aa));
        if has_aa {
            out.extend_from_slice(&cmd.aim_assist.yaw_q.to_le_bytes());
            out.extend_from_slice(&cmd.aim_assist.pitch_q.to_le_bytes());
        }
        for edge in &cmd.edges {
            out.push(edge.action.to_wire());
            out.push(edge.kind as u8);
            out.extend_from_slice(&edge.subtick_offset_ns.to_le_bytes());
            out.extend_from_slice(&edge.order.to_le_bytes());
        }
    }
    Ok(out)
}

/// Decodes and strictly validates an [`InputBundle`] from wire bytes.
pub fn decode_input_bundle(bytes: &[u8]) -> Result<InputBundle, WireError> {
    let mut r = Reader(bytes);
    let version = r.u8()?;
    if version != WIRE_VERSION {
        return Err(WireError::UnsupportedVersion(version));
    }
    let count = r.u8()? as usize;
    if count > MAX_COMMANDS_PER_BUNDLE {
        return Err(WireError::TooManyCommands(count));
    }
    let session_epoch = WorldEpoch(r.u64()?);
    let connection_gen = ConnectionGen(r.u32()?);
    let seat = SeatId(r.u16()?);

    let mut commands = Vec::with_capacity(count);
    let mut prev_seq: Option<u32> = None;

    for _ in 0..count {
        let sequence = r.u32()?;
        if let Some(ps) = prev_seq {
            if sequence <= ps {
                return Err(WireError::InvalidOrdering);
            }
        }
        prev_seq = Some(sequence);
        let intended_tick = Tick(r.u64()?);
        let category = InputCategory::from_wire(r.u8()?).ok_or(WireError::InvalidEnumValue)?;
        let edge_count = r.u8()? as usize;
        if edge_count > quant::MAX_EDGES_PER_TICK {
            return Err(WireError::TooManyEdges(edge_count));
        }
        let move_x_q = r.i16()?;
        let move_y_q = r.i16()?;
        if move_x_q == i16::MIN || move_y_q == i16::MIN {
            return Err(WireError::ValueOutOfRange);
        }
        let look_yaw_delta_q = r.i32()?;
        let look_pitch_delta_q = r.i32()?;
        if look_yaw_delta_q.abs() > quant::MAX_LOOK_DELTA_Q
            || look_pitch_delta_q.abs() > quant::MAX_LOOK_DELTA_Q
        {
            return Err(WireError::ValueOutOfRange);
        }
        let aim_yaw_q = r.i32()?;
        let aim_pitch_q = r.i16()?;
        let held_mask = r.u64()?;
        let has_aa = r.u8()?;
        let aim_assist = match has_aa {
            0 => AimAssistAdjustment::default(),
            1 => AimAssistAdjustment {
                yaw_q: r.i32()?,
                pitch_q: r.i16()?,
            },
            _ => return Err(WireError::InvalidEnumValue),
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

        commands.push(TickCommand {
            session_epoch,
            connection_gen,
            seat,
            sequence,
            intended_tick,
            category,
            move_x_q,
            move_y_q,
            look_yaw_delta_q,
            look_pitch_delta_q,
            aim_yaw_q,
            aim_pitch_q,
            edges,
            held_mask,
            aim_assist,
            is_substituted: false,
        });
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

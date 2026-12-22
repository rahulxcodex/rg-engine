//! Deterministic replay recording/playback and unacked client command history buffer.

use std::collections::VecDeque;

use rg_core::{ConnectionGen, SeatId, StateDigest, TICK_HZ, TickCommand};

use crate::wire::{
    InputBundle, MAX_COMMANDS_PER_BUNDLE, WireError, encode_input_bundle, encoded_bundle_len,
    MAX_BUNDLE_BYTES, seq_gt, seq_le,
};

/// Metadata header anchored to every recorded input replay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplayHeader {
    /// Replay format schema version.
    pub version: u32,
    /// Fixed simulation rate in Hz used when capturing commands.
    pub tick_hz: u32,
    /// Optional content/asset manifest digest for determinism checks.
    pub manifest_hash: u64,
    /// World/session RNG seed.
    pub seed: u64,
}

impl Default for ReplayHeader {
    fn default() -> Self {
        Self {
            version: 1,
            tick_hz: TICK_HZ,
            manifest_hash: 0,
            seed: 0,
        }
    }
}

/// One fixed-tick command paired with its simulation tick index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedInputFrame {
    /// Simulation tick index (`command.intended_tick`).
    pub tick: u64,
    /// Captured command.
    pub command: TickCommand,
}

/// Records fixed-tick [`TickCommand`] streams with a deterministic header and digest.
#[derive(Debug, Clone)]
pub struct InputReplayRecorder {
    header: ReplayHeader,
    frames: Vec<RecordedInputFrame>,
}

impl Default for InputReplayRecorder {
    fn default() -> Self {
        Self::new(ReplayHeader::default())
    }
}

impl InputReplayRecorder {
    /// Creates a new recorder with the supplied [`ReplayHeader`].
    pub fn new(header: ReplayHeader) -> Self {
        Self {
            header,
            frames: Vec::new(),
        }
    }

    /// Returns the replay header metadata.
    pub const fn header(&self) -> ReplayHeader {
        self.header
    }

    /// Appends a command to the replay log.
    pub fn record(&mut self, command: TickCommand) {
        let tick = command.intended_tick;
        self.frames.push(RecordedInputFrame { tick, command });
    }

    /// Returns all recorded frames.
    pub fn frames(&self) -> &[RecordedInputFrame] {
        &self.frames
    }

    /// Computes a deterministic 64-bit FNV-1a digest over the header and every recorded command.
    pub fn digest(&self) -> u64 {
        let mut d = StateDigest::new();
        d.write_u32(self.header.version);
        d.write_u32(self.header.tick_hz);
        d.write_u64(self.header.manifest_hash);
        d.write_u64(self.header.seed);
        d.write_u64(self.frames.len() as u64);
        for f in &self.frames {
            d.write_u64(f.tick);
            f.command.hash_into(&mut d);
        }
        d.finish()
    }
}

/// Plays back a recorded sequence of [`TickCommand`]s identically across headless hosts or frame rates.
#[derive(Debug, Clone)]
pub struct InputReplayPlayer {
    header: ReplayHeader,
    frames: Vec<RecordedInputFrame>,
    cursor: usize,
}

impl InputReplayPlayer {
    /// Creates a player from a recorder snapshot.
    pub fn from_recorder(recorder: &InputReplayRecorder) -> Self {
        Self {
            header: recorder.header,
            frames: recorder.frames.clone(),
            cursor: 0,
        }
    }

    /// Returns the replay header metadata.
    pub const fn header(&self) -> ReplayHeader {
        self.header
    }

    /// Returns the next recorded command and advances the cursor, or `None` at end of log.
    pub fn next_command(&mut self) -> Option<&TickCommand> {
        let cmd = self.frames.get(self.cursor).map(|f| &f.command);
        if cmd.is_some() {
            self.cursor += 1;
        }
        cmd
    }

    /// Rewinds playback to frame 0.
    pub fn rewind(&mut self) {
        self.cursor = 0;
    }

    /// Remaining unplayed frame count.
    pub fn remaining(&self) -> usize {
        self.frames.len().saturating_sub(self.cursor)
    }
}

/// Hash-chained rolling replay integrity digest detecting mid-stream frame edits, drops, or reordering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RollingReplayDigest {
    chain: u64,
    frames: u64,
}

impl Default for RollingReplayDigest {
    fn default() -> Self {
        Self::new(ReplayHeader::default())
    }
}

impl RollingReplayDigest {
    /// Seeds the rolling chain from a [`ReplayHeader`].
    pub fn new(header: ReplayHeader) -> Self {
        let mut d = StateDigest::new();
        d.write_u32(header.version);
        d.write_u32(header.tick_hz);
        d.write_u64(header.manifest_hash);
        d.write_u64(header.seed);
        Self {
            chain: d.finish(),
            frames: 0,
        }
    }

    /// Extends the chain with one fixed-tick [`TickCommand`].
    pub fn push(&mut self, tick: u64, command: &TickCommand) {
        let mut d = StateDigest::new();
        d.write_u64(self.chain);
        d.write_u64(self.frames);
        d.write_u64(tick);
        command.hash_into(&mut d);
        self.chain = d.finish();
        self.frames = self.frames.saturating_add(1);
    }

    /// Returns the current chained digest value.
    pub const fn digest(&self) -> u64 {
        self.chain
    }

    /// Returns total frames folded into the chain.
    pub const fn frame_count(&self) -> u64 {
        self.frames
    }
}

/// Client-side unacknowledged command ring buffer for reconciliation and 30 Hz bundle packing.
///
/// At a 60 Hz fixed tick rate, a 30 Hz network send cadence packs up to 2 newly generated commands
/// plus a configurable redundant tail of previously sent unacknowledged commands while honoring
/// [`MAX_COMMANDS_PER_BUNDLE`] and [`MAX_BUNDLE_BYTES`].
#[derive(Debug, Clone)]
pub struct InputBuffer {
    session_epoch: u64,
    connection_gen: ConnectionGen,
    seat: SeatId,
    max_history: usize,
    commands: VecDeque<TickCommand>,
    last_sent_seq: Option<u32>,
}

impl InputBuffer {
    /// Creates a bounded unacked command buffer for one seat connection.
    pub fn new(
        session_epoch: u64,
        connection_gen: ConnectionGen,
        seat: SeatId,
        max_history: usize,
    ) -> Self {
        Self {
            session_epoch,
            connection_gen,
            seat,
            max_history: max_history.max(8),
            commands: VecDeque::new(),
            last_sent_seq: None,
        }
    }

    /// Records a newly produced local [`TickCommand`] for future sending and reconciliation replay.
    pub fn push_command(&mut self, cmd: TickCommand) {
        while self.commands.len() >= self.max_history {
            self.commands.pop_front();
        }
        self.commands.push_back(cmd);
    }

    /// Discards all buffered commands with RFC-1982 sequence `<= acked_seq`,
    /// ignoring half-range ambiguous acks (`diff == 0x8000_0000`).
    pub fn acknowledge_up_to(&mut self, acked_seq: u32) {
        while let Some(front) = self.commands.front() {
            if acked_seq.wrapping_sub(front.sequence) == 0x8000_0000 {
                break;
            }
            if seq_le(front.sequence, acked_seq) {
                self.commands.pop_front();
            } else {
                break;
            }
        }
    }

    /// Iterates oldest-to-newest over unacknowledged commands for reconciliation replay.
    pub fn unacked(&self) -> impl Iterator<Item = &TickCommand> {
        self.commands.iter()
    }

    /// Number of unacknowledged commands currently buffered.
    pub fn len(&self) -> usize {
        self.commands.len()
    }

    /// Returns `true` when no unacknowledged commands are pending.
    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    /// Resets buffer state on reconnect with a new [`ConnectionGen`].
    pub fn reset_connection(&mut self, connection_gen: ConnectionGen) {
        self.connection_gen = connection_gen;
        self.commands.clear();
        self.last_sent_seq = None;
    }

    /// Packs up to `max_new` unsent commands (typically `2` at 30 Hz for 60 Hz sim) preceded by up
    /// to `redundant_tail` previously sent unacked commands, trimming older tail entries if needed
    /// to stay within [`MAX_COMMANDS_PER_BUNDLE`] and [`MAX_BUNDLE_BYTES`].
    pub fn pack_bundle(
        &mut self,
        max_new: usize,
        redundant_tail: usize,
    ) -> Option<InputBundle> {
        if self.commands.is_empty() || max_new == 0 {
            return None;
        }

        let first_new_idx = match self.last_sent_seq {
            None => 0,
            Some(last) => self
                .commands
                .iter()
                .position(|c| seq_gt(c.sequence, last))
                .unwrap_or(self.commands.len()),
        };

        let avail_new = self.commands.len().saturating_sub(first_new_idx);
        if avail_new == 0 {
            return None;
        }

        let take_new = avail_new.min(max_new).min(MAX_COMMANDS_PER_BUNDLE);
        let new_end = first_new_idx + take_new;
        let max_tail = redundant_tail.min(MAX_COMMANDS_PER_BUNDLE - take_new);
        let mut start = first_new_idx.saturating_sub(max_tail);

        let mut bundle = InputBundle {
            session_epoch: self.session_epoch,
            connection_gen: self.connection_gen,
            seat: self.seat,
            commands: self
                .commands
                .iter()
                .skip(start)
                .take(new_end - start)
                .cloned()
                .collect(),
        };

        // Drop oldest redundant entries first if edge density pushes past the MTU ceiling.
        while encoded_bundle_len(&bundle) > MAX_BUNDLE_BYTES && start < first_new_idx {
            bundle.commands.remove(0);
            start += 1;
        }

        if let Some(last) = bundle.commands.last() {
            self.last_sent_seq = Some(last.sequence);
        }
        Some(bundle)
    }

    /// Convenience helper encoding a 30 Hz bundle (up to 2 new commands + `redundant_tail`).
    pub fn encode_bundle_30hz(
        &mut self,
        redundant_tail: usize,
    ) -> Result<Option<Vec<u8>>, WireError> {
        match self.pack_bundle(2, redundant_tail) {
            Some(bundle) => encode_input_bundle(&bundle).map(Some),
            None => Ok(None),
        }
    }
}

//! Deterministic input replay recording and verification (`docs/logic/00-world.md` §00.4, `docs/logic/04-input.md` §04.4).

use rg_contracts::{StateDigest, TickCommand};

/// Single recorded frame storing the accepted or substituted command for replay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedInputFrame {
    /// Finalized tick command.
    pub command: TickCommand,
}

/// Records ordered [`TickCommand`]s and computes a deterministic owner digest.
#[derive(Debug, Default, Clone)]
pub struct InputReplayRecorder {
    /// Pinned tick rate (Hz).
    pub tick_hz: u64,
    frames: Vec<RecordedInputFrame>,
}

impl InputReplayRecorder {
    /// Creates a new replay recorder pinned to `tick_hz`.
    pub fn new(tick_hz: u64) -> Self {
        Self {
            tick_hz,
            frames: Vec::new(),
        }
    }

    /// Appends a finalized command.
    pub fn record(&mut self, command: TickCommand) {
        self.frames.push(RecordedInputFrame { command });
    }

    /// Returns all recorded frames.
    pub fn frames(&self) -> &[RecordedInputFrame] {
        &self.frames
    }

    /// Computes a deterministic 64-bit digest over all recorded commands.
    pub fn digest(&self) -> u64 {
        let mut d = StateDigest::new();
        d.write_u64(self.tick_hz);
        d.write_u64(self.frames.len() as u64);
        for f in &self.frames {
            f.command.hash_into(&mut d);
        }
        d.finish()
    }
}

/// Plays back a recorded sequence of [`TickCommand`]s identically across headless hosts or render rates.
#[derive(Debug, Clone)]
pub struct InputReplayPlayer {
    frames: Vec<RecordedInputFrame>,
    cursor: usize,
}

impl InputReplayPlayer {
    /// Creates a player from recorded frames.
    pub fn from_recorder(recorder: &InputReplayRecorder) -> Self {
        Self {
            frames: recorder.frames.clone(),
            cursor: 0,
        }
    }

    /// Returns the next command in order, or `None` at end of recording.
    pub fn next_command(&mut self) -> Option<&TickCommand> {
        let cmd = self.frames.get(self.cursor).map(|f| &f.command);
        if cmd.is_some() {
            self.cursor += 1;
        }
        cmd
    }

    /// Resets playback to frame 0.
    pub fn rewind(&mut self) {
        self.cursor = 0;
    }

    /// Remaining unplayed command count.
    pub fn remaining(&self) -> usize {
        self.frames.len().saturating_sub(self.cursor)
    }
}

//! The three small games with an audience: Two taps (I1), Short line (K4), and Float test (L2).

use serde::{Deserialize, Serialize};

/// Tap length for `Two taps · I1` (Inez).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TapSymbol {
    Short,
    Long,
}

/// State machine for `Two taps · I1` (opponent: Inez).
/// Rules: Repeat a sequence of 2–5 long/short taps (by timing or matching symbols).
/// Win 3 rounds before 2 misses.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TwoTapsGame {
    pub wins: u8,
    pub misses: u8,
    pub cup_decorated: bool,
    pub symbol_mode: bool,
}

impl TwoTapsGame {
    pub fn is_valid_sequence(seq: &[TapSymbol]) -> bool {
        (2..=5).contains(&seq.len())
    }

    /// Submits an attempt matching `target` against `input`.
    pub fn submit_round(&mut self, target: &[TapSymbol], input: &[TapSymbol]) -> bool {
        if self.outcome().is_some() || !Self::is_valid_sequence(target) {
            return false;
        }
        if target == input {
            self.wins = self.wins.saturating_add(1);
            if self.wins >= 3 {
                self.cup_decorated = true;
            }
            true
        } else {
            self.misses = self.misses.saturating_add(1);
            false
        }
    }

    pub fn outcome(&self) -> Option<bool> {
        if self.wins >= 3 {
            Some(true)
        } else if self.misses >= 2 {
            Some(false)
        } else {
            None
        }
    }
}

/// Elbow track tile orientation on the 3 × 3 `Short line · K4` board.
/// Connects two adjacent sides (N=0, E=1, S=2, W=3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ElbowRot {
    NE,
    ES,
    SW,
    WN,
}

impl ElbowRot {
    pub fn rotate_90(self) -> Self {
        match self {
            Self::NE => Self::ES,
            Self::ES => Self::SW,
            Self::SW => Self::WN,
            Self::WN => Self::NE,
        }
    }

    /// Returns whether this elbow opens to `(N, E, S, W)` sides.
    pub fn sides(self) -> [bool; 4] {
        match self {
            Self::NE => [true, true, false, false],
            Self::ES => [false, true, true, false],
            Self::SW => [false, false, true, true],
            Self::WN => [true, false, false, true],
        }
    }
}

/// Winner of `Short line · K4`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShortLineOutcome {
    PlayerWestEast,
    BoNorthSouth,
    Draw,
}

/// State machine for `Short line · K4` (opponent: Bo).
/// Rules: 3 × 3 track board; alternate rotating one elbow piece by 90°.
/// Player connects West to East before Bo connects North to South. 12 moves = draw.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShortLineGame {
    pub board: [[ElbowRot; 3]; 3],
    pub moves: u8,
    pub player_goes_first: bool,
    pub practice_card_stamped: bool,
}

impl Default for ShortLineGame {
    fn default() -> Self {
        Self {
            board: [[ElbowRot::NE; 3]; 3],
            moves: 0,
            player_goes_first: true,
            practice_card_stamped: false,
        }
    }
}

impl ShortLineGame {
    pub const MAX_MOVES: u8 = 12;

    /// Rotates tile `(row, col)` by 90° clockwise and stamps practice card on player win.
    pub fn rotate_tile(&mut self, row: usize, col: usize) -> bool {
        if row >= 3 || col >= 3 || self.outcome().is_some() {
            return false;
        }
        self.board[row][col] = self.board[row][col].rotate_90();
        self.moves += 1;
        if self.has_west_east_path() {
            self.practice_card_stamped = true;
        }
        true
    }

    fn connected(
        &self,
        starts: [(usize, usize); 3],
        start_side: usize,
        goal_col_or_row: usize,
        goal_side: usize,
        match_col: bool,
    ) -> bool {
        let mut seen = [[false; 3]; 3];
        let mut stack = Vec::new();
        for (r, c) in starts {
            if self.board[r][c].sides()[start_side] {
                seen[r][c] = true;
                stack.push((r, c));
            }
        }
        // Directions: N(-1,0, opp=S), E(0,1, opp=W), S(1,0, opp=N), W(0,-1, opp=E)
        const DIRS: [(i32, i32, usize, usize); 4] =
            [(-1, 0, 0, 2), (0, 1, 1, 3), (1, 0, 2, 0), (0, -1, 3, 1)];
        while let Some((r, c)) = stack.pop() {
            let at_goal = if match_col {
                c == goal_col_or_row
            } else {
                r == goal_col_or_row
            };
            if at_goal && self.board[r][c].sides()[goal_side] {
                return true;
            }
            let cur_sides = self.board[r][c].sides();
            for (dr, dc, side, opp) in DIRS {
                if !cur_sides[side] {
                    continue;
                }
                let nr = r as i32 + dr;
                let nc = c as i32 + dc;
                if (0..3).contains(&nr) && (0..3).contains(&nc) {
                    let (nr, nc) = (nr as usize, nc as usize);
                    if !seen[nr][nc] && self.board[nr][nc].sides()[opp] {
                        seen[nr][nc] = true;
                        stack.push((nr, nc));
                    }
                }
            }
        }
        false
    }

    /// True if connected tracks link the West edge to the East edge.
    pub fn has_west_east_path(&self) -> bool {
        self.connected([(0, 0), (1, 0), (2, 0)], 3, 2, 1, true)
    }

    /// True if connected tracks link the North edge to the South edge.
    pub fn has_north_south_path(&self) -> bool {
        self.connected([(0, 0), (0, 1), (0, 2)], 0, 2, 2, false)
    }

    /// Evaluates current game outcome (W–E win, N–S win, or Draw at 12 moves).
    pub fn outcome(&self) -> Option<ShortLineOutcome> {
        if self.has_west_east_path() {
            Some(ShortLineOutcome::PlayerWestEast)
        } else if self.has_north_south_path() {
            Some(ShortLineOutcome::BoNorthSouth)
        } else if self.moves >= Self::MAX_MOVES {
            Some(ShortLineOutcome::Draw)
        } else {
            None
        }
    }

    pub fn is_draw(&self) -> bool {
        self.outcome() == Some(ShortLineOutcome::Draw)
    }

    /// On draw, player goes first on the rematch.
    pub fn finish_draw(&mut self) {
        if self.is_draw() {
            self.player_goes_first = true;
        }
    }
}

/// State machine for `Float test · L2` (opponent: Ota).
/// Rules: 3 sealed floats, 2 directional gates; guide at least 2 to the matching
/// colored and numbered slip in one tide cycle (untimed option advances one step per input).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FloatTestGame {
    pub gates: [bool; 2],
    pub untimed_mode: bool,
    pub step: u8,
    pub matched_floats: u8,
    pub skiff_named: bool,
}

impl FloatTestGame {
    pub const REQUIRED_MATCHES: u8 = 2;
    pub const TOTAL_FLOATS: u8 = 3;
    /// Target slip assignments for floats 0, 1, 2 (gate0 controls float0/1, gate1 controls float1/2).
    pub const TARGET_SLIPS: [bool; 3] = [true, false, true];

    pub fn toggle_gate(&mut self, gate: usize) -> bool {
        if gate >= 2 {
            return false;
        }
        self.gates[gate] = !self.gates[gate];
        true
    }

    /// Routes all 3 floats deterministically through `self.gates` and counts matches.
    pub fn routed_matches(&self) -> u8 {
        let slips = [self.gates[0], self.gates[0] ^ self.gates[1], self.gates[1]];
        slips
            .iter()
            .zip(Self::TARGET_SLIPS.iter())
            .filter(|(a, b)| a == b)
            .count() as u8
    }

    /// Releases the 3 floats through the current gate configuration and updates win state.
    pub fn run_cycle(&mut self) -> bool {
        let matches = self.routed_matches();
        self.matched_floats = matches;
        if self.untimed_mode {
            self.step = self.step.saturating_add(1);
        }
        let won = self.matched_floats >= Self::REQUIRED_MATCHES;
        if won {
            self.skiff_named = true;
        }
        won
    }
}

//! I4 · Deni's Line Cottage — the 10 × 12 m first environmental prototype.
//!
//! Tracks room graph, 5 quiet-vs-costly choices, persistent physical state,
//! and the final tableau outcome.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Physical footprint of Deni's cottage (meters).
pub const COTTAGE_WIDTH_M: f64 = 10.0;
pub const COTTAGE_DEPTH_M: f64 = 12.0;

/// Connected interior spaces in Deni's cottage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CottageRoom {
    Mudroom,
    SittingRoom,
    Kitchen,
    Pantry,
    Bathroom,
    RearHall,
    Bedroom,
    SewingRoom,
    ShedRoof,
}

impl CottageRoom {
    /// All 9 connected spaces in the floor plan.
    pub const ALL: [Self; 9] = [
        Self::Mudroom,
        Self::SittingRoom,
        Self::Kitchen,
        Self::Pantry,
        Self::Bathroom,
        Self::RearHall,
        Self::Bedroom,
        Self::SewingRoom,
        Self::ShedRoof,
    ];
}

/// The five quiet-vs-costly decisions inside Deni's cottage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CottageChoice {
    /// Porch: knock twice after reading bell plate (quiet) vs force swollen door (costly).
    Porch { quiet_knock: bool },
    /// Kitchen: lift ladle off line before drawer (quiet) vs pull hard (costly).
    Kitchen { quiet_ladle: bool },
    /// Sitting room: turn radio volume down (quiet) vs leave high as decoy (costly).
    SittingRoom { quiet_volume: bool },
    /// Stair: avoid loose tread by darker nail heads (quiet) vs let it creak (costly).
    Stair { quiet_step: bool },
    /// Bedroom: return Deni's meter to case (quiet) vs borrow it for shortcut now (costly).
    Bedroom { return_meter: bool },
}

/// Ownership state of Deni's meter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MeterOwner {
    InCase,
    BorrowedByLev,
    ReturnedToDeni,
}

/// Persistent world state for I4 Deni's cottage.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CottageState {
    /// Door angle band in degrees (0 = shut, 90 = open).
    pub door_angle_deg: u8,
    pub latch_intact: bool,
    pub broken_pane: bool,
    pub open_drawers: BTreeSet<String>,
    pub alarm_armed: bool,
    pub power_on: bool,
    pub meter_owner: MeterOwner,
    pub looted_slots: BTreeSet<String>,
    pub refuge_occupied: bool,
    pub deni_returned: bool,
    pub radio_volume_high: bool,
    pub answering_call_triggered: bool,
    pub sleeper_alerted: bool,
    pub upstairs_watcher_lured: bool,
    pub shortcut_revealed_early: bool,
    pub deni_asks_for_meter: bool,
}

impl Default for CottageState {
    fn default() -> Self {
        Self {
            door_angle_deg: 0,
            latch_intact: true,
            broken_pane: false,
            open_drawers: BTreeSet::new(),
            alarm_armed: true,
            power_on: false,
            meter_owner: MeterOwner::InCase,
            looted_slots: BTreeSet::new(),
            refuge_occupied: false,
            deni_returned: false,
            radio_volume_high: false,
            answering_call_triggered: false,
            sleeper_alerted: false,
            upstairs_watcher_lured: false,
            shortcut_revealed_early: false,
            deni_asks_for_meter: false,
        }
    }
}

/// Final tableau description derived from persisted cottage state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CottageTableau {
    pub receiver_finished: bool,
    pub handwritten_iou: bool,
    pub door_needs_repair: bool,
    pub fresh_boot_prints: bool,
}

impl CottageState {
    /// Applies one of the five quiet-vs-costly choices and updates persistent state.
    pub fn apply_choice(&mut self, choice: CottageChoice) {
        match choice {
            CottageChoice::Porch { quiet_knock } => {
                if quiet_knock {
                    self.door_angle_deg = 45;
                } else {
                    self.door_angle_deg = 90;
                    self.latch_intact = false;
                }
            }
            CottageChoice::Kitchen { quiet_ladle } => {
                self.open_drawers.insert("kitchen_drawer".into());
                if !quiet_ladle {
                    self.sleeper_alerted = true;
                }
            }
            CottageChoice::SittingRoom { quiet_volume } => {
                self.radio_volume_high = !quiet_volume;
                if !quiet_volume {
                    self.answering_call_triggered = true;
                }
            }
            CottageChoice::Stair { quiet_step } => {
                if !quiet_step {
                    self.upstairs_watcher_lured = true;
                }
            }
            CottageChoice::Bedroom { return_meter } => {
                if return_meter {
                    self.meter_owner = MeterOwner::InCase;
                } else {
                    self.meter_owner = MeterOwner::BorrowedByLev;
                    self.shortcut_revealed_early = true;
                    self.deni_asks_for_meter = true;
                }
            }
        }
    }

    /// Marks Deni as having returned home (leaving fresh boot prints).
    pub fn mark_deni_return(&mut self) {
        self.deni_returned = true;
    }

    /// Derives the final tableau rendered on re-entry.
    pub fn final_tableau(&self) -> CottageTableau {
        let meter_missing = self.meter_owner == MeterOwner::BorrowedByLev;
        CottageTableau {
            receiver_finished: !meter_missing,
            handwritten_iou: meter_missing,
            door_needs_repair: !self.latch_intact,
            fresh_boot_prints: self.deni_returned,
        }
    }
}

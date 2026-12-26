//! Impact trail — all 9 meteorite fragments (R01–R09), order-independent collection,
//! 8 facets maximum, and empty recess state on revisit.

use crate::valley::{AnchorId, DistrictId::*};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Physical shard specs from the Blender brief.
pub const SHARD_LENGTH_MM: f64 = 35.0;
pub const WRIST_SPLINTER_MM: f64 = 4.0;
pub const DIRECTION_CUE_RANGE_M: f64 = 8.0;
pub const PROP_HINT_DELAY_S: u32 = 30;
pub const INSPECT_REACH_M: f64 = 1.8;
/// Maximum facets earnable across R02–R09 (R01 unlocks Knock + 100 charge, 0 facets).
pub const MAX_FACETS: u8 = 8;

/// Static definition for one of the 9 impact trail fragment sites.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FragmentSite {
    pub id: &'static str,
    pub index: u8,
    pub first_lead_mission: u8,
    pub anchor: AnchorId,
    pub site: &'static str,
    pub clue: &'static str,
    pub action: &'static str,
    pub return_route: &'static str,
    pub grants_knock: bool,
    pub grants_facets: u8,
}

/// All 9 impact trail fragments (R01–R09).
pub const FRAGMENT_SITES: [FragmentSite; 9] = [
    FragmentSite {
        id: "R01",
        index: 1,
        first_lead_mission: 1,
        anchor: AnchorId::new(I, 1),
        site: "Intake tray",
        clue: "The tray hums through the split cuff.",
        action: "Lift the first wristband. A black chip sticks to Lev's palm.",
        return_route: "The pharmacy copy resolves the same intake event.",
        grants_knock: true,
        grants_facets: 0,
    },
    FragmentSite {
        id: "R02",
        index: 2,
        first_lead_mission: 5,
        anchor: AnchorId::new(J, 2),
        site: "Tin alley",
        clue: "One gutter keeps ringing after the wind drops.",
        action: "Pin the loose gutter and slide the chip out of its elbow.",
        return_route: "Use the arcade ladder above the chute.",
        grants_knock: false,
        grants_facets: 1,
    },
    FragmentSite {
        id: "R03",
        index: 3,
        first_lead_mission: 10,
        anchor: AnchorId::new(L, 3),
        site: "Grounded boat",
        clue: "A compass leans toward an empty locker.",
        action: "Read the reflected number and open its matching drawer.",
        return_route: "Reach the dry cabin from the skylight.",
        grants_knock: false,
        grants_facets: 1,
    },
    FragmentSite {
        id: "R04",
        index: 4,
        first_lead_mission: 13,
        anchor: AnchorId::new(H, 2),
        site: "Paper press",
        clue: "A blank sheet has a crescent dent.",
        action: "Stop the rollers and turn the inspection drum by hand.",
        return_route: "Use the exterior service wheel behind the office.",
        grants_knock: false,
        grants_facets: 1,
    },
    FragmentSite {
        id: "R05",
        index: 5,
        first_lead_mission: 17,
        anchor: AnchorId::new(E, 2),
        site: "Survey rim",
        clue: "One fleck glints off the survey line.",
        action: "Align two marks on the mirror and lift the cracked stone.",
        return_route: "Return by the lower pine shelf.",
        grants_knock: false,
        grants_facets: 1,
    },
    FragmentSite {
        id: "R06",
        index: 6,
        first_lead_mission: 21,
        anchor: AnchorId::new(A, 4),
        site: "Listening post",
        clue: "The empty chair leaves a fourth scrape.",
        action: "Roll the chair onto chalk and check the short caster.",
        return_route: "Climb from the service cabin with the chair parked.",
        grants_knock: false,
        grants_facets: 1,
    },
    FragmentSite {
        id: "R07",
        index: 7,
        first_lead_mission: 25,
        anchor: AnchorId::new(D, 2),
        site: "Counterweight hall",
        clue: "One flag rises against the stroke.",
        action: "Lock the inspection arm at slack and open the flag housing.",
        return_route: "Use the fixed landing above the bypass.",
        grants_knock: false,
        grants_facets: 1,
    },
    FragmentSite {
        id: "R08",
        index: 8,
        first_lead_mission: 29,
        anchor: AnchorId::new(G, 4),
        site: "Relay tenement",
        clue: "An unplugged receiver scratches its cradle.",
        action: "Trace the scuff across balconies to a chipped insulator.",
        return_route: "Take the fire stairs after the call ends.",
        grants_knock: false,
        grants_facets: 1,
    },
    FragmentSite {
        id: "R09",
        index: 9,
        first_lead_mission: 35,
        anchor: AnchorId::new(B, 4),
        site: "Firebreak",
        clue: "A pine casts a broken shadow across the horn plate.",
        action: "Sight along the plate and peel a strip of charred bark.",
        return_route: "Use the shed ramp after the horns move.",
        grants_knock: false,
        grants_facets: 1,
    },
];

/// Outcome of inspecting a fragment recess.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollectOutcome {
    Collected {
        knock_unlocked: bool,
        charge_set: Option<u8>,
        facets_gained: u8,
    },
    EmptyRecess,
    InvalidId,
}

/// Persistent order-independent fragment hunt state.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FragmentHuntState {
    pub collected: BTreeSet<u8>,
    pub facets_earned: u8,
    pub knock_unlocked: bool,
    pub initial_charge_granted: bool,
}

impl FragmentHuntState {
    /// Collects a fragment site (1..=9) independent of collection order.
    /// Revisiting an already-collected site shows an empty recess and grants nothing.
    pub fn collect(&mut self, index: u8) -> CollectOutcome {
        let Some(site) = FRAGMENT_SITES.iter().find(|s| s.index == index) else {
            return CollectOutcome::InvalidId;
        };
        if !self.collected.insert(index) {
            return CollectOutcome::EmptyRecess;
        }
        let mut charge_set = None;
        if site.grants_knock {
            self.knock_unlocked = true;
            if !self.initial_charge_granted {
                self.initial_charge_granted = true;
                charge_set = Some(100);
            }
        }
        let gain = site.grants_facets.min(MAX_FACETS - self.facets_earned);
        self.facets_earned += gain;
        CollectOutcome::Collected {
            knock_unlocked: site.grants_knock,
            charge_set,
            facets_gained: gain,
        }
    }

    /// True if revisiting `index` shows an empty recess.
    pub fn is_empty_recess(&self, index: u8) -> bool {
        self.collected.contains(&index)
    }
}

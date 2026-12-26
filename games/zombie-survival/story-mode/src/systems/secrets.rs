//! PA speaker network rules, all 12 district secrets, reward cards, and all 12 easter eggs.

use crate::valley::atlas::DISTRICTS;
use crate::valley::{
    AnchorId,
    DistrictId::{self, *},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Lifecycle state for clues, secrets, and easter eggs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClueState {
    #[default]
    Untouched,
    Solved,
    Collected,
}

/// Specification for a district's secret puzzle and reward.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecretSpec {
    pub district: DistrictId,
    pub anchor: AnchorId,
    pub title: &'static str,
    pub clue: &'static str,
    pub solution_and_reward: &'static str,
}

/// Specification for a district's easter egg and payoff.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EasterEggSpec {
    pub district: DistrictId,
    pub anchor: AnchorId,
    pub trigger: &'static str,
    pub payoff: &'static str,
}

/// Double-sided 15 × 10 cm reward paper card dimensions (centimeters).
pub const REWARD_CARD_SIZE_CM: (u8, u8) = (15, 10);

/// Inspectable front/back specification for a district reward card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RewardCardSpec {
    pub district: DistrictId,
    pub width_cm: u8,
    pub height_cm: u8,
    pub front_title: &'static str,
    pub inspect_back_note: &'static str,
}

/// Returns the double-sided 15 × 10 cm reward card descriptor for a district secret.
pub fn reward_card_for(district: DistrictId) -> Option<RewardCardSpec> {
    let spec = SECRETS.iter().find(|s| s.district == district)?;
    Some(RewardCardSpec {
        district,
        width_cm: REWARD_CARD_SIZE_CM.0,
        height_cm: REWARD_CARD_SIZE_CM.1,
        front_title: spec.title,
        inspect_back_note: spec.solution_and_reward,
    })
}

/// All 12 district secrets (A–L).
pub const SECRETS: [SecretSpec; 12] = [
    SecretSpec {
        district: A,
        anchor: AnchorId::new(A, 2),
        title: "Thirteenth locker",
        clue: "Twelve hooks cast thirteen shadows.",
        solution_and_reward: "Swing the loose hook into the beam and open the wall panel. Find a hand-stitched glove finish.",
    },
    SecretSpec {
        district: B,
        anchor: AnchorId::new(B, 3),
        title: "Clean room",
        clue: "A reel label shows a tree with two trunks.",
        solution_and_reward: "Line up the studio mirrors with the forked pine. Slide out the hidden reel for Ana’s first weather report.",
    },
    SecretSpec {
        district: C,
        anchor: AnchorId::new(C, 2),
        title: "No room 6",
        clue: "A guest register skips a number.",
        solution_and_reward: "Read the floor relief upside down and pull the room 9 trolley. Enter a dry linen cache with a trauma pad.",
    },
    SecretSpec {
        district: D,
        anchor: AnchorId::new(D, 3),
        title: "A dry note",
        clue: "One stair rings hollow underfoot.",
        solution_and_reward: "Read the underside plate from the basket and open its matching inspection door. Unlock the old dam model for the journal.",
    },
    SecretSpec {
        district: E,
        anchor: AnchorId::new(E, 2),
        title: "Long noon",
        clue: "Two survey stakes have arrows pointing away from the pit.",
        solution_and_reward: "Align their sight line at any hour using the lens projection. Lift a stone under the bent pine for a brass sight finish.",
    },
    SecretSpec {
        district: F,
        anchor: AnchorId::new(F, 4),
        title: "Balcony B",
        clue: "The usher’s map shows one extra seat.",
        solution_and_reward: "Fold seat B12 and inspect the ticket underneath. Open the projection booth to view the town before the storm.",
    },
    SecretSpec {
        district: G,
        anchor: AnchorId::new(G, 2),
        title: "Nobody home",
        clue: "A switch tag lists the same extension twice.",
        solution_and_reward: "Connect the two ends through G4. A cupboard clicks open on the landing. Find a tenant’s route map.",
    },
    SecretSpec {
        district: H,
        anchor: AnchorId::new(H, 2),
        title: "Negative space",
        clue: "A print block has a backwards tree.",
        solution_and_reward: "Press it onto a clean scrap and follow the arrow to the pulp bin. Recover a rare copper grip finish.",
    },
    SecretSpec {
        district: I,
        anchor: AnchorId::new(I, 3),
        title: "Lost wash",
        clue: "An embroidered shirt has a numbered hem.",
        solution_and_reward: "Find the matching drum and turn the wheel to the stitched knot. Recover a family photo and 8 tickets.",
    },
    SecretSpec {
        district: J,
        anchor: AnchorId::new(J, 1),
        title: "Missing loaf",
        clue: "The baker’s ledger is one loaf short every Thursday.",
        solution_and_reward: "Weigh the display loaf against a tin. A hidden bread drawer contains the stove’s coffee mug finish.",
    },
    SecretSpec {
        district: K,
        anchor: AnchorId::new(K, 3),
        title: "Unclaimed",
        clue: "A suitcase tag names a platform that never opened.",
        solution_and_reward: "Set the carousel to the rail plan’s dotted spur. Retrieve an unused ticket and a luggage patch.",
    },
    SecretSpec {
        district: L,
        anchor: AnchorId::new(L, 4),
        title: "Tide clock",
        clue: "The lock mural shows a fish under a yellow tooth.",
        solution_and_reward: "Turn the dial until the tooth meets the fish and follow the exposed plank. Find a waterproof field notebook.",
    },
];

/// All 12 district easter eggs (A–L).
pub const EASTER_EGGS: [EasterEggSpec; 12] = [
    EasterEggSpec {
        district: A,
        anchor: AnchorId::new(A, 3),
        trigger: "Straighten three pairs of muddy boots.",
        payoff: "Tavi quietly turns one pair backward on the next visit.",
    },
    EasterEggSpec {
        district: B,
        anchor: AnchorId::new(B, 2),
        trigger: "Aim the survey lens at all three weather vanes in a storm.",
        payoff: "One points down at a handwritten apology from the roofer.",
    },
    EasterEggSpec {
        district: C,
        anchor: AnchorId::new(C, 3),
        trigger: "Return a rubber duck to the marked high-water line.",
        payoff: "It floats past the same window in the last storm.",
    },
    EasterEggSpec {
        district: D,
        anchor: AnchorId::new(D, 1),
        trigger: "Count eight test drums twice without moving them.",
        payoff: "Rafi writes “still eight” on the test board.",
    },
    EasterEggSpec {
        district: E,
        anchor: AnchorId::new(E, 4),
        trigger: "Turn both idle handwheels to point at the painted frog.",
        payoff: "A second painted frog appears on the drain cover.",
    },
    EasterEggSpec {
        district: F,
        anchor: AnchorId::new(F, 3),
        trigger: "Leave a damp towel on the reserved chair.",
        payoff: "The baths return it folded into the shape of a boat.",
    },
    EasterEggSpec {
        district: G,
        anchor: AnchorId::new(G, 3),
        trigger: "Ring the door marked “bell out of order” twice.",
        payoff: "A hand changes the card to “intermittent.”",
    },
    EasterEggSpec {
        district: H,
        anchor: AnchorId::new(H, 1),
        trigger: "Flash a parked truck’s lights at its reflection.",
        payoff: "The security mirror reveals a tiny painted driver waving.",
    },
    EasterEggSpec {
        district: I,
        anchor: AnchorId::new(I, 2),
        trigger: "Stand on the quiet pad for exactly five seconds after M08.",
        payoff: "The dispatcher says “Too early.” A tiny paper helicopter drops from the board.",
    },
    EasterEggSpec {
        district: J,
        anchor: AnchorId::new(J, 2),
        trigger: "Throw an empty bottle into the sorted glass bin.",
        payoff: "A handwritten scorecard updates from zero to one.",
    },
    EasterEggSpec {
        district: K,
        anchor: AnchorId::new(K, 4),
        trigger: "Stamp an empty practice card five times.",
        payoff: "Bo asks if the card survived all five waves.",
    },
    EasterEggSpec {
        district: L,
        anchor: AnchorId::new(L, 1),
        trigger: "Sit in the beached skiff and row in place.",
        payoff: "Ota calls out the shortest crossing on record.",
    },
];

/// Required repetition count for multi-step district easter eggs.
pub fn egg_required_steps(d: DistrictId) -> u8 {
    match d {
        A => 3, // straighten 3 pairs of muddy boots
        B => 3, // aim survey lens at 3 weather vanes in a storm
        D => 2, // count 8 test drums twice
        E => 2, // turn both idle handwheels to frog
        G => 2, // ring "bell out of order" twice
        I => 5, // stand on quiet pad for 5 seconds after M08
        K => 5, // stamp empty practice card 5 times
        _ => 1,
    }
}

/// PA speaker network node state (warm/falling needle, crowd destination preserved).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaSpeakerNode {
    pub anchor: AnchorId,
    pub is_refuge_threshold_box: bool,
    /// True for the anchor immediately clockwise of the refuge (horn facing away).
    pub facing_away_clockwise: bool,
    /// True for the remaining two anchors in a district (isolated horn).
    pub is_isolated_horn: bool,
    pub wired_to: Option<AnchorId>,
    /// True if needle is warm (unavailable) rather than cooled/ready.
    pub needle_warm: bool,
    /// Active cooling ticks remaining before needle falls to ready.
    pub cooling_ticks: u32,
    pub last_crowd_destination: Option<AnchorId>,
}

impl PaSpeakerNode {
    /// Fires the speaker, marking the needle warm (unavailable) until cooled.
    pub fn trigger(&mut self, crowd_dest: AnchorId, cooldown_ticks: u32) -> bool {
        if self.needle_warm {
            return false;
        }
        self.needle_warm = true;
        self.cooling_ticks = cooldown_ticks;
        self.last_crowd_destination = Some(crowd_dest);
        true
    }

    /// Advances cooling by `ticks`; needle falls back to ready when it reaches zero.
    pub fn cool(&mut self, ticks: u32) {
        if self.needle_warm {
            self.cooling_ticks = self.cooling_ticks.saturating_sub(ticks);
            if self.cooling_ticks == 0 {
                self.needle_warm = false;
            }
        }
    }
}

/// Persistent state for PA network, secrets, and easter eggs.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretsState {
    pub secret_states: BTreeMap<DistrictId, ClueState>,
    pub egg_states: BTreeMap<DistrictId, ClueState>,
    pub pa_nodes: BTreeMap<String, PaSpeakerNode>,
    #[serde(default)]
    pub egg_progress: BTreeMap<DistrictId, u8>,
    #[serde(default)]
    pub tavi_turned_boot_backward: bool,
}

impl SecretsState {
    pub fn anchor_key(a: AnchorId) -> String {
        format!("{}{}", a.district.code(), a.number)
    }

    /// Initializes the first wired PA pair (I1 ↔ I4) plus the I2/I3 horn roles.
    pub fn init_west_road_pa(&mut self) {
        // I1 is West Road's refuge threshold box; I4 is the first wired partner.
        self.pa_nodes.insert(
            Self::anchor_key(AnchorId::new(I, 1)),
            PaSpeakerNode {
                anchor: AnchorId::new(I, 1),
                is_refuge_threshold_box: true,
                facing_away_clockwise: false,
                is_isolated_horn: false,
                wired_to: Some(AnchorId::new(I, 4)),
                needle_warm: false,
                cooling_ticks: 0,
                last_crowd_destination: None,
            },
        );
        self.pa_nodes.insert(
            Self::anchor_key(AnchorId::new(I, 2)),
            PaSpeakerNode {
                anchor: AnchorId::new(I, 2),
                is_refuge_threshold_box: false,
                facing_away_clockwise: true,
                is_isolated_horn: false,
                wired_to: None,
                needle_warm: false,
                cooling_ticks: 0,
                last_crowd_destination: None,
            },
        );
        self.pa_nodes.insert(
            Self::anchor_key(AnchorId::new(I, 3)),
            PaSpeakerNode {
                anchor: AnchorId::new(I, 3),
                is_refuge_threshold_box: false,
                facing_away_clockwise: false,
                is_isolated_horn: true,
                wired_to: None,
                needle_warm: false,
                cooling_ticks: 0,
                last_crowd_destination: None,
            },
        );
        self.pa_nodes.insert(
            Self::anchor_key(AnchorId::new(I, 4)),
            PaSpeakerNode {
                anchor: AnchorId::new(I, 4),
                is_refuge_threshold_box: false,
                facing_away_clockwise: false,
                is_isolated_horn: true,
                wired_to: Some(AnchorId::new(I, 1)),
                needle_warm: false,
                cooling_ticks: 0,
                last_crowd_destination: None,
            },
        );
    }

    /// Initializes PA speaker nodes across all 12 districts (48 anchors) from `valley::atlas`:
    /// - Refuge gets the threshold box.
    /// - Next anchor clockwise along the district's walking loop gets the horn facing away.
    /// - Remaining two anchors get isolated horns.
    /// - I1 ↔ I4 is wired as the first pair.
    pub fn init_all_district_pa(&mut self) {
        for d in &DISTRICTS {
            let lp = d.walking_loop;
            let ref_idx = lp.iter().position(|&a| a == d.refuge).unwrap_or(0);
            let cw_idx = (ref_idx + 1) % 4;
            for (idx, &anchor) in lp.iter().enumerate() {
                let key = Self::anchor_key(anchor);
                if self.pa_nodes.contains_key(&key) {
                    continue;
                }
                let is_refuge = idx == ref_idx;
                let facing_away = idx == cw_idx;
                let is_isolated = !is_refuge && !facing_away;
                self.pa_nodes.insert(
                    key,
                    PaSpeakerNode {
                        anchor,
                        is_refuge_threshold_box: is_refuge,
                        facing_away_clockwise: facing_away,
                        is_isolated_horn: is_isolated,
                        wired_to: None,
                        needle_warm: false,
                        cooling_ticks: 0,
                        last_crowd_destination: None,
                    },
                );
            }
        }
        self.wire_pa_pair(AnchorId::new(I, 1), AnchorId::new(I, 4));
    }

    /// Wires two PA anchors together bidirectionally (overhead or marked conduit).
    pub fn wire_pa_pair(&mut self, a: AnchorId, b: AnchorId) -> bool {
        let ka = Self::anchor_key(a);
        let kb = Self::anchor_key(b);
        if !self.pa_nodes.contains_key(&ka) || !self.pa_nodes.contains_key(&kb) {
            return false;
        }
        if let Some(na) = self.pa_nodes.get_mut(&ka) {
            na.wired_to = Some(b);
        }
        if let Some(nb) = self.pa_nodes.get_mut(&kb) {
            nb.wired_to = Some(a);
        }
        true
    }

    /// Triggers a PA node, warming its needle and preserving the last crowd destination.
    pub fn trigger_pa(
        &mut self,
        anchor: AnchorId,
        crowd_dest: AnchorId,
        cooldown_ticks: u32,
    ) -> bool {
        let Some(node) = self.pa_nodes.get_mut(&Self::anchor_key(anchor)) else {
            return false;
        };
        node.trigger(crowd_dest, cooldown_ticks)
    }

    /// Cools all warm PA needles by `ticks` without clearing `last_crowd_destination`.
    pub fn cool_all_pa(&mut self, ticks: u32) {
        for node in self.pa_nodes.values_mut() {
            node.cool(ticks);
        }
    }

    /// Returns the preserved crowd destination for a PA node (survives boundary crossings).
    pub fn crowd_destination(&self, anchor: AnchorId) -> Option<AnchorId> {
        self.pa_nodes
            .get(&Self::anchor_key(anchor))
            .and_then(|n| n.last_crowd_destination)
    }

    /// Rejects any attempt to route player Resonance power to a story bell.
    pub fn route_power_to_story_bell(_power_id: u32, _bell: AnchorId) -> bool {
        false
    }

    /// Advances a district secret state: Untouched → Solved → Collected.
    pub fn solve_secret(&mut self, d: DistrictId) -> bool {
        let entry = self.secret_states.entry(d).or_default();
        if *entry == ClueState::Untouched {
            *entry = ClueState::Solved;
            true
        } else {
            false
        }
    }

    pub fn collect_secret(&mut self, d: DistrictId) -> bool {
        let entry = self.secret_states.entry(d).or_default();
        if *entry == ClueState::Solved {
            *entry = ClueState::Collected;
            true
        } else {
            false
        }
    }

    /// Advances a multi-step easter egg trigger; solves the egg when reaching its required count.
    pub fn advance_egg_step(&mut self, d: DistrictId) -> ClueState {
        let cur = self.egg_state(d);
        if cur != ClueState::Untouched {
            return cur;
        }
        let need = egg_required_steps(d);
        let prog = self.egg_progress.entry(d).or_default();
        *prog = prog.saturating_add(1);
        if *prog >= need {
            self.egg_states.insert(d, ClueState::Solved);
            ClueState::Solved
        } else {
            ClueState::Untouched
        }
    }

    /// Triggers an easter egg once (Untouched → Solved).
    pub fn trigger_egg(&mut self, d: DistrictId) -> bool {
        let entry = self.egg_states.entry(d).or_default();
        if *entry == ClueState::Untouched {
            *entry = ClueState::Solved;
            self.egg_progress.insert(d, egg_required_steps(d));
            true
        } else {
            false
        }
    }

    /// Applies next-visit return payoffs (e.g., A3 Tavi quietly turns one pair of boots backward).
    pub fn on_next_visit(&mut self) {
        if self.egg_state(A) == ClueState::Solved {
            self.tavi_turned_boot_backward = true;
        }
    }

    pub fn secret_state(&self, d: DistrictId) -> ClueState {
        self.secret_states.get(&d).copied().unwrap_or_default()
    }

    pub fn egg_state(&self, d: DistrictId) -> ClueState {
        self.egg_states.get(&d).copied().unwrap_or_default()
    }
}

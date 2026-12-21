//! Authoritative room-portal acoustic propagation (Dijkstra) and AI hearing stimulus computation
//! (`docs/logic/03-audio.md` §03.2).
//!
//! Strict invariants:
//! - Disclosure filtering runs **FIRST** (before distance, pan, or portal loss is computed).
//!   Hidden objectives produce `None`; coarse-region events carry zero exact transform/distance.
//! - Zero dependence on audio devices, voice budgets, mute flags, or player volume sliders.
//!   Running muted, unmuted, or headlessly produces identical AI hearing observations.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

use rg_contracts::{
    AcousticOccluder, DisclosureLevel, DisclosureOracle, PortalAcousticState, PortalId, RegionId,
    RoomId, SeatId, TeamId, Tick, Vec3,
};

use crate::occurrence::{SoundOccurrenceKind, WorldSoundEvent};

/// Result of propagating a sound between two rooms through the [`PortalGraph`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropagationResult {
    /// Total nonnegative portal transmission loss in decibels.
    pub portal_loss_db: f32,
    /// Path travel distance along room portals in meters.
    pub path_distance_m: f32,
    /// `true` if the search budget expired before reaching the target room (conservative fallback used).
    pub budget_exhausted: bool,
    /// `true` if no portal path connects the rooms.
    pub unreachable: bool,
}

#[derive(Debug, Clone, Copy)]
struct HeapNode {
    cost_db: f32,
    distance_m: f32,
    room: RoomId,
}

impl PartialEq for HeapNode {
    fn eq(&self, other: &Self) -> bool {
        self.cost_db == other.cost_db && self.room == other.room
    }
}
impl Eq for HeapNode {}

impl Ord for HeapNode {
    fn cmp(&self, other: &Self) -> Ordering {
        // Min-heap by total transmission loss dB, tie by room ID for determinism.
        other
            .cost_db
            .total_cmp(&self.cost_db)
            .then_with(|| other.room.cmp(&self.room))
    }
}

impl PartialOrd for HeapNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Room-portal graph with nonnegative transmission losses, dynamic door interpolation,
/// bounded visited rooms, and revision-keyed path caching (`docs/logic/03-audio.md` §03.2).
#[derive(Debug, Clone)]
pub struct PortalGraph {
    portals: HashMap<PortalId, PortalAcousticState>,
    adjacency: HashMap<RoomId, Vec<PortalId>>,
    graph_revision: u64,
    cache: HashMap<(RoomId, RoomId, u64), PropagationResult>,
    /// Maximum rooms visited per Dijkstra search before returning conservative blocked path.
    pub max_visited_rooms: usize,
    /// Conservative loss returned when search budget expires or rooms are disconnected.
    pub conservative_blocked_loss_db: f32,
}

impl Default for PortalGraph {
    fn default() -> Self {
        Self::new(64)
    }
}

impl PortalGraph {
    /// Creates an empty portal graph with bounded visited-room budget.
    pub fn new(max_visited_rooms: usize) -> Self {
        Self {
            portals: HashMap::new(),
            adjacency: HashMap::new(),
            graph_revision: 1,
            cache: HashMap::new(),
            max_visited_rooms: max_visited_rooms.max(1),
            conservative_blocked_loss_db: 40.0,
        }
    }

    /// Inserts or updates a portal (door opening/closing). Bumps `graph_revision` and invalidates stale cache entries.
    pub fn upsert_portal(&mut self, state: PortalAcousticState) {
        let changed = self
            .portals
            .get(&state.portal)
            .map(|old| old != &state)
            .unwrap_or(true);
        if !changed {
            return;
        }
        self.portals.insert(state.portal, state);
        self.rebuild_adjacency();
        self.graph_revision = self.graph_revision.saturating_add(1);
        self.cache.clear();
    }

    /// Convenience helper to animate a doorway opening fraction `[0.0, 1.0]`.
    pub fn set_portal_open_fraction(&mut self, portal: PortalId, open_fraction: f32) {
        if let Some(p) = self.portals.get_mut(&portal) {
            let clamped = open_fraction.clamp(0.0, 1.0);
            if (p.open_fraction - clamped).abs() > 1e-5 {
                p.open_fraction = clamped;
                p.portal_revision = p.portal_revision.saturating_add(1);
                self.graph_revision = self.graph_revision.saturating_add(1);
                self.cache.clear();
            }
        }
    }

    /// Current revision counter.
    #[inline]
    pub const fn graph_revision(&self) -> u64 {
        self.graph_revision
    }

    fn rebuild_adjacency(&mut self) {
        self.adjacency.clear();
        for (&pid, p) in &self.portals {
            self.adjacency.entry(p.room_a).or_default().push(pid);
            self.adjacency.entry(p.room_b).or_default().push(pid);
        }
        for list in self.adjacency.values_mut() {
            list.sort_unstable();
        }
    }

    /// Computes least-loss legal acoustic path between `from_room` and `to_room` via Dijkstra.
    pub fn shortest_loss_path(
        &mut self,
        from_room: RoomId,
        from_pos: Vec3,
        to_room: RoomId,
        to_pos: Vec3,
    ) -> PropagationResult {
        if from_room == to_room {
            return PropagationResult {
                portal_loss_db: 0.0,
                path_distance_m: from_pos.distance(to_pos),
                budget_exhausted: false,
                unreachable: false,
            };
        }

        let key = (from_room, to_room, self.graph_revision);
        if let Some(&cached) = self.cache.get(&key) {
            return cached;
        }

        let mut dist_db: HashMap<RoomId, f32> = HashMap::new();
        let mut heap = BinaryHeap::new();
        dist_db.insert(from_room, 0.0);
        heap.push(HeapNode {
            cost_db: 0.0,
            distance_m: 0.0,
            room: from_room,
        });

        let mut visited = 0usize;
        let mut result = PropagationResult {
            portal_loss_db: self.conservative_blocked_loss_db,
            path_distance_m: from_pos.distance(to_pos),
            budget_exhausted: false,
            unreachable: true,
        };

        while let Some(node) = heap.pop() {
            if let Some(&best) = dist_db.get(&node.room) {
                if node.cost_db > best + 1e-5 {
                    continue;
                }
            }
            visited += 1;
            if node.room == to_room {
                result = PropagationResult {
                    portal_loss_db: node.cost_db.max(0.0),
                    path_distance_m: node.distance_m.max(from_pos.distance(to_pos)),
                    budget_exhausted: false,
                    unreachable: false,
                };
                break;
            }
            if visited >= self.max_visited_rooms {
                result = PropagationResult {
                    portal_loss_db: self.conservative_blocked_loss_db,
                    path_distance_m: from_pos.distance(to_pos),
                    budget_exhausted: true,
                    unreachable: false,
                };
                break;
            }

            if let Some(neighbors) = self.adjacency.get(&node.room) {
                for &pid in neighbors {
                    let Some(p) = self.portals.get(&pid) else {
                        continue;
                    };
                    let next_room = if p.room_a == node.room {
                        p.room_b
                    } else {
                        p.room_a
                    };
                    let edge_loss = p.current_loss_db();
                    let next_cost = node.cost_db + edge_loss;
                    let step_dist = if node.room == from_room {
                        from_pos.distance(p.position)
                    } else {
                        1.0
                    };
                    let next_dist = node.distance_m + step_dist;
                    let is_better = dist_db
                        .get(&next_room)
                        .map(|&old| next_cost + 1e-5 < old)
                        .unwrap_or(true);
                    if is_better {
                        dist_db.insert(next_room, next_cost);
                        heap.push(HeapNode {
                            cost_db: next_cost,
                            distance_m: next_dist,
                            room: next_room,
                        });
                    }
                }
            }
        }

        // Cache deterministic room-pair loss only when distance isn't sensitive (same room topology rev).
        self.cache.insert(key, result);
        result
    }
}

/// Coarse activity class delivered to AI hearing memory (`docs/logic/08-ai.md` §08.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HearingStimulusClass {
    /// Footstep or landing sound.
    Movement,
    /// Weapon shot or reload mechanism.
    Weapon,
    /// Melee contact or swing.
    Melee,
    /// Throwable or active ability.
    HazardOrAbility,
    /// Speech or dialogue.
    Speech,
}

impl HearingStimulusClass {
    /// Classifies an occurrence kind.
    pub fn from_occurrence(kind: SoundOccurrenceKind) -> Self {
        match kind {
            SoundOccurrenceKind::Footstep { .. } | SoundOccurrenceKind::Landing { .. } => {
                Self::Movement
            }
            SoundOccurrenceKind::WeaponShot { .. } | SoundOccurrenceKind::WeaponReload { .. } => {
                Self::Weapon
            }
            SoundOccurrenceKind::Melee { .. } => Self::Melee,
            SoundOccurrenceKind::ThrowableOrAbility { .. } => Self::HazardOrAbility,
            SoundOccurrenceKind::Speech { .. } => Self::Speech,
            SoundOccurrenceKind::Ambience { .. } => Self::Movement,
        }
    }
}

/// Quantized acoustic observation delivered to an AI guard/bot.
///
/// Never contains an unseen actor's live transform when policy restricts precision to `CoarseRegion`!
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HearingStimulus {
    /// Simulation tick of observation.
    pub tick: Tick,
    /// Activity category.
    pub class: HearingStimulusClass,
    /// Coarse region (always populated when available or required by disclosure).
    pub region: Option<RegionId>,
    /// Approximate perceived position ONLY when disclosure granted `Exact`.
    pub approx_position: Option<Vec3>,
    /// Uncertainty radius in meters (grows as signal margin above threshold shrinks).
    pub uncertainty_radius_m: f32,
    /// Perceived level above threshold in dB (quantized to whole 1 dB steps).
    pub margin_db_quantized: i16,
    /// Whether this observation came from a coarse-region-only disclosure rule.
    pub region_only: bool,
}

/// Configuration for [`SoundPropagationEngine`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HearingConfig {
    /// Ambient noise floor masking threshold in dB.
    pub ambient_masking_db: f32,
    /// Minimum margin above masking floor required for an AI agent to register the cue.
    pub agent_threshold_db: f32,
    /// Maximum uncertainty radius (meters) at zero margin.
    pub max_uncertainty_m: f32,
    /// Minimum uncertainty radius (meters) for strong nearby signals.
    pub min_uncertainty_m: f32,
}

impl Default for HearingConfig {
    fn default() -> Self {
        Self {
            ambient_masking_db: 0.0,
            agent_threshold_db: 40.0,
            max_uncertainty_m: 12.0,
            min_uncertainty_m: 1.5,
        }
    }
}

/// Computes authorized attenuation and AI hearing stimuli identically whether audio output is
/// muted, unmuted, or running on a headless Linux match server.
#[derive(Debug, Clone)]
pub struct SoundPropagationEngine {
    /// Portal graph used for room-to-room transmission loss.
    pub portals: PortalGraph,
    /// Hearing thresholds and uncertainty bounds.
    pub config: HearingConfig,
}

impl Default for SoundPropagationEngine {
    fn default() -> Self {
        Self::new(PortalGraph::default(), HearingConfig::default())
    }
}

impl SoundPropagationEngine {
    /// Creates a new propagation engine.
    pub fn new(portals: PortalGraph, config: HearingConfig) -> Self {
        Self { portals, config }
    }

    /// Computes inverse-square free-field sound level in dB:
    /// `L(d) = L_ref - 20 * log10(max(d, r_ref) / r_ref)`.
    ///
    /// Example (`docs/logic/03-audio.md` §03.2):
    /// `70 dB @ 1 m`, distance `10 m` → `70 - 20 * log10(10) = 50 dB`.
    #[inline]
    pub fn free_field_level_db(loudness_db_at_ref: f32, ref_radius_m: f32, distance_m: f32) -> f32 {
        let r_ref = ref_radius_m.max(0.01);
        let d = distance_m.max(r_ref);
        loudness_db_at_ref - 20.0 * (d / r_ref).log10()
    }

    /// Evaluates whether an AI listener can hear `event`, returning a quantized [`HearingStimulus`].
    ///
    /// Checks `disclosure` **FIRST**. If `Hidden`, returns `None` immediately without computing
    /// distance, portals, or occlusion. If `CoarseRegion`, returns a nondirectional observation
    /// without exact position, distance, or pan.
    #[allow(clippy::too_many_arguments)]
    pub fn evaluate_hearing(
        &mut self,
        event: &WorldSoundEvent,
        listener_seat: SeatId,
        listener_team: Option<TeamId>,
        listener_pos: Vec3,
        listener_room: RoomId,
        disclosure: &dyn DisclosureOracle,
        occluder: &dyn AcousticOccluder,
    ) -> Option<HearingStimulus> {
        let decision = disclosure.authorize(
            event.source_team,
            event.source_owner_seat,
            event.audience,
            event.world_position,
            event.coarse_region,
            listener_seat,
            listener_team,
        );

        match decision.level {
            DisclosureLevel::Hidden => None,
            DisclosureLevel::CoarseRegion { region } => Some(HearingStimulus {
                tick: event.tick,
                class: HearingStimulusClass::from_occurrence(event.kind),
                region: Some(region),
                approx_position: None,
                uncertainty_radius_m: self.config.max_uncertainty_m,
                margin_db_quantized: 0,
                region_only: true,
            }),
            DisclosureLevel::Exact { position } => {
                let dist = listener_pos.distance(position);
                if dist > event.max_range_m {
                    return None;
                }
                let free_db = Self::free_field_level_db(
                    event.loudness_db_at_ref,
                    event.reference_radius_m,
                    dist,
                );
                let portal_res = self
                    .portals
                    .shortest_loss_path(event.room, position, listener_room, listener_pos);
                let direct_loss_db = if event.room == listener_room {
                    occluder.trace_occlusion_loss_db(position, listener_pos).max(0.0)
                } else {
                    0.0
                };
                let total_loss_db = portal_res.portal_loss_db + direct_loss_db;
                let received_db = free_db - total_loss_db - self.config.ambient_masking_db;
                let margin_db = received_db - self.config.agent_threshold_db;
                if margin_db < 0.0 || !margin_db.is_finite() {
                    return None;
                }

                // Uncertainty grows as margin shrinks toward 0 dB.
                let clarity = (margin_db / 24.0).clamp(0.0, 1.0);
                let uncertainty = self.config.max_uncertainty_m
                    + (self.config.min_uncertainty_m - self.config.max_uncertainty_m) * clarity;

                Some(HearingStimulus {
                    tick: event.tick,
                    class: HearingStimulusClass::from_occurrence(event.kind),
                    region: event.coarse_region,
                    approx_position: Some(position),
                    uncertainty_radius_m: uncertainty,
                    margin_db_quantized: margin_db.round() as i16,
                    region_only: false,
                })
            }
        }
    }
}

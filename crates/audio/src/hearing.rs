//! Authoritative room-portal acoustic propagation and AI hearing engine.
//!
//! Zero dependence on audio devices, voice budgets, mute flags, or player volume sliders.
//! Running muted, unmuted, or headlessly produces identical deterministic AI hearing observations.

use core::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap};

use glam::Vec3;
use rg_core::{
    AcousticOccluder, DisclosureLevel, DisclosureOracle, PortalAcousticState, PortalId, RegionId,
    RoomId, SeatId, TeamId,
};

use crate::mixer::MIN_REF_RADIUS_M;
use crate::occurrence::{SoundOccurrenceKind, WorldSoundEvent};

/// Default distance weighting applied to inter-portal hops during Dijkstra routing (dB/m).
pub const DEFAULT_DISTANCE_COST_DB_PER_M: f32 = 0.25;
/// Maximum cached room-pair portal paths before clearing old entries.
pub const MAX_PORTAL_CACHE_ENTRIES: usize = 1024;
const LOSS_CACHE_EPS_DB: f32 = 0.05;

#[inline]
fn normalize_zero(v: f32) -> f32 {
    if v == 0.0 { 0.0 } else { v }
}

/// Result of propagating a sound between two rooms through the [`PortalGraph`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropagationResult {
    /// Total nonnegative portal transmission loss in decibels.
    pub portal_loss_db: f32,
    /// Full path distance in meters (`from_pos -> entry_portal -> ... -> exit_portal -> to_pos`).
    pub path_distance_m: f32,
    /// World position of the first portal leaving `from_room` (if cross-room and reachable).
    pub entry_portal_pos: Option<Vec3>,
    /// World position of the last portal entering `to_room` (if cross-room and reachable).
    pub exit_portal_pos: Option<Vec3>,
    /// `true` if the search budget expired before reaching the target room.
    pub budget_exhausted: bool,
    /// `true` if no portal path connects the two rooms (completely sealed / unreachable).
    pub unreachable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct CachedPortalPath {
    portal_loss_db: f32,
    intermediate_dist_m: f32,
    entry_portal_pos: Option<Vec3>,
    exit_portal_pos: Option<Vec3>,
    budget_exhausted: bool,
    unreachable: bool,
}

#[derive(Debug, Clone, Copy)]
struct HeapNode {
    weighted_cost: f32,
    portal_loss_db: f32,
    intermediate_dist_m: f32,
    entry_portal_pos: Option<Vec3>,
    exit_portal_pos: Option<Vec3>,
    room: RoomId,
}

impl HeapNode {
    fn new(
        weighted_cost: f32,
        portal_loss_db: f32,
        intermediate_dist_m: f32,
        entry_portal_pos: Option<Vec3>,
        exit_portal_pos: Option<Vec3>,
        room: RoomId,
    ) -> Self {
        Self {
            weighted_cost: normalize_zero(weighted_cost),
            portal_loss_db: normalize_zero(portal_loss_db),
            intermediate_dist_m: normalize_zero(intermediate_dist_m),
            entry_portal_pos,
            exit_portal_pos,
            room,
        }
    }
}

impl PartialEq for HeapNode {
    fn eq(&self, other: &Self) -> bool {
        self.weighted_cost.total_cmp(&other.weighted_cost) == Ordering::Equal
            && self.portal_loss_db.total_cmp(&other.portal_loss_db) == Ordering::Equal
            && self.room == other.room
    }
}

impl Eq for HeapNode {}

impl Ord for HeapNode {
    fn cmp(&self, other: &Self) -> Ordering {
        // Min-heap by weighted (portal_loss + distance_cost), tie-break loss then room ID.
        other
            .weighted_cost
            .total_cmp(&self.weighted_cost)
            .then_with(|| other.portal_loss_db.total_cmp(&self.portal_loss_db))
            .then_with(|| other.room.cmp(&self.room))
    }
}

impl PartialOrd for HeapNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Deterministic room-portal graph with weighted Dijkstra routing, real Euclidean inter-portal
/// distances, bounded visited rooms, and revision-keyed position-independent room-pair caching.
///
/// The cache stores only `(portal_loss_db, intermediate_dist_m, entry_portal_pos, exit_portal_pos)`
/// per `(from_room, to_room, graph_revision)`. Endpoint distances `from_pos -> entry_portal_pos`
/// and `exit_portal_pos -> to_pos` are always added freshly at lookup time.
#[derive(Debug, Clone)]
pub struct PortalGraph {
    portals: BTreeMap<PortalId, PortalAcousticState>,
    adjacency: BTreeMap<RoomId, Vec<PortalId>>,
    graph_revision: u64,
    cache: BTreeMap<(RoomId, RoomId, u64), CachedPortalPath>,
    /// Maximum rooms visited per Dijkstra search before returning conservative blocked fallback.
    pub max_visited_rooms: usize,
    /// Conservative loss returned when search budget expires or rooms are disconnected.
    pub conservative_blocked_loss_db: f32,
    /// Distance penalty per inter-portal meter used when choosing between parallel paths.
    pub distance_cost_db_per_m: f32,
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
            portals: BTreeMap::new(),
            adjacency: BTreeMap::new(),
            graph_revision: 1,
            cache: BTreeMap::new(),
            max_visited_rooms: max_visited_rooms.max(1),
            conservative_blocked_loss_db: PortalAcousticState::FALLBACK_BLOCKED_LOSS_DB,
            distance_cost_db_per_m: DEFAULT_DISTANCE_COST_DB_PER_M,
        }
    }

    /// Inserts or updates a portal. Non-finite portal positions are ignored safely.
    pub fn upsert_portal(&mut self, state: PortalAcousticState) {
        if !state.position.is_finite() {
            return;
        }
        let changed = self
            .portals
            .get(&state.portal)
            .is_none_or(|old| old != &state);
        if !changed {
            return;
        }
        self.portals.insert(state.portal, state);
        self.rebuild_adjacency();
        self.bump_revision();
    }

    /// Updates a doorway opening fraction `[0.0, 1.0]`, invalidating the cache only when loss
    /// changes materially (`>= 0.05 dB`) or the door hits exact open/closed endpoints.
    pub fn set_portal_open_fraction(&mut self, portal: PortalId, open_fraction: f32) {
        let Some(p) = self.portals.get_mut(&portal) else {
            return;
        };
        let clamped = if open_fraction.is_finite() {
            open_fraction.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let old_loss = p.current_loss_db();
        let hit_endpoint = (clamped == 0.0 && p.open_fraction != 0.0)
            || (clamped == 1.0 && p.open_fraction != 1.0);
        if !hit_endpoint && (p.open_fraction - clamped).abs() <= 1e-4 {
            return;
        }
        p.open_fraction = clamped;
        let new_loss = p.current_loss_db();
        if hit_endpoint || (new_loss - old_loss).abs() >= LOSS_CACHE_EPS_DB {
            p.portal_revision = p.portal_revision.saturating_add(1);
            self.bump_revision();
        }
    }

    /// Current revision counter.
    #[inline]
    pub const fn graph_revision(&self) -> u64 {
        self.graph_revision
    }

    fn bump_revision(&mut self) {
        self.graph_revision = self.graph_revision.saturating_add(1);
        self.cache.clear();
    }

    fn rebuild_adjacency(&mut self) {
        self.adjacency.clear();
        for (&pid, p) in &self.portals {
            self.adjacency.entry(p.room_a).or_default().push(pid);
            if p.room_b != p.room_a {
                self.adjacency.entry(p.room_b).or_default().push(pid);
            }
        }
        for list in self.adjacency.values_mut() {
            list.sort_unstable();
        }
    }

    fn finalize_result(
        cached: CachedPortalPath,
        from_pos: Vec3,
        to_pos: Vec3,
    ) -> PropagationResult {
        let path_distance_m = if cached.unreachable || cached.budget_exhausted {
            from_pos.distance(to_pos)
        } else if let (Some(entry), Some(exit)) = (cached.entry_portal_pos, cached.exit_portal_pos)
        {
            from_pos.distance(entry) + cached.intermediate_dist_m + exit.distance(to_pos)
        } else {
            from_pos.distance(to_pos)
        };
        PropagationResult {
            portal_loss_db: cached.portal_loss_db,
            path_distance_m,
            entry_portal_pos: cached.entry_portal_pos,
            exit_portal_pos: cached.exit_portal_pos,
            budget_exhausted: cached.budget_exhausted,
            unreachable: cached.unreachable,
        }
    }

    /// Computes least-cost legal acoustic path between `(from_room, from_pos)` and `(to_room, to_pos)`.
    pub fn shortest_loss_path(
        &mut self,
        from_room: RoomId,
        from_pos: Vec3,
        to_room: RoomId,
        to_pos: Vec3,
    ) -> PropagationResult {
        if !from_pos.is_finite() || !to_pos.is_finite() {
            return PropagationResult {
                portal_loss_db: self.conservative_blocked_loss_db,
                path_distance_m: f32::INFINITY,
                entry_portal_pos: None,
                exit_portal_pos: None,
                budget_exhausted: false,
                unreachable: true,
            };
        }
        if from_room == to_room {
            return PropagationResult {
                portal_loss_db: 0.0,
                path_distance_m: from_pos.distance(to_pos),
                entry_portal_pos: None,
                exit_portal_pos: None,
                budget_exhausted: false,
                unreachable: false,
            };
        }

        let key = (from_room, to_room, self.graph_revision);
        if let Some(&cached) = self.cache.get(&key) {
            return Self::finalize_result(cached, from_pos, to_pos);
        }

        let dist_weight = if self.distance_cost_db_per_m.is_finite() {
            self.distance_cost_db_per_m.max(0.0)
        } else {
            DEFAULT_DISTANCE_COST_DB_PER_M
        };

        let mut best_cost: BTreeMap<RoomId, f32> = BTreeMap::new();
        let mut heap = BinaryHeap::new();
        best_cost.insert(from_room, 0.0);
        heap.push(HeapNode::new(0.0, 0.0, 0.0, None, None, from_room));

        let mut visited = 0usize;
        let mut cached = CachedPortalPath {
            portal_loss_db: self.conservative_blocked_loss_db,
            intermediate_dist_m: 0.0,
            entry_portal_pos: None,
            exit_portal_pos: None,
            budget_exhausted: false,
            unreachable: true,
        };

        while let Some(node) = heap.pop() {
            if best_cost
                .get(&node.room)
                .is_some_and(|&best| node.weighted_cost > best + 1e-5)
            {
                continue;
            }
            visited += 1;
            if node.room == to_room {
                cached = CachedPortalPath {
                    portal_loss_db: node.portal_loss_db.max(0.0),
                    intermediate_dist_m: node.intermediate_dist_m.max(0.0),
                    entry_portal_pos: node.entry_portal_pos,
                    exit_portal_pos: node.exit_portal_pos,
                    budget_exhausted: false,
                    unreachable: false,
                };
                break;
            }
            if visited >= self.max_visited_rooms {
                cached = CachedPortalPath {
                    portal_loss_db: self.conservative_blocked_loss_db,
                    intermediate_dist_m: 0.0,
                    entry_portal_pos: None,
                    exit_portal_pos: None,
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
                    let hop_dist = node
                        .exit_portal_pos
                        .map_or(0.0, |prev| prev.distance(p.position));
                    let next_loss = node.portal_loss_db + edge_loss;
                    let next_inter_dist = node.intermediate_dist_m + hop_dist;
                    let next_weighted = node.weighted_cost + edge_loss + hop_dist * dist_weight;
                    let entry_pos = node.entry_portal_pos.or(Some(p.position));

                    let is_better = best_cost
                        .get(&next_room)
                        .is_none_or(|&old| next_weighted + 1e-5 < old);
                    if is_better {
                        best_cost.insert(next_room, next_weighted);
                        heap.push(HeapNode::new(
                            next_weighted,
                            next_loss,
                            next_inter_dist,
                            entry_pos,
                            Some(p.position),
                            next_room,
                        ));
                    }
                }
            }
        }

        if self.cache.len() >= MAX_PORTAL_CACHE_ENTRIES {
            self.cache.clear();
        }
        self.cache.insert(key, cached);
        Self::finalize_result(cached, from_pos, to_pos)
    }
}

/// Coarse activity class delivered to AI hearing memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HearingStimulusClass {
    /// Footstep, landing, or ambience sound.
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
    pub const fn from_occurrence(kind: SoundOccurrenceKind) -> Self {
        match kind {
            SoundOccurrenceKind::Footstep { .. }
            | SoundOccurrenceKind::Landing { .. }
            | SoundOccurrenceKind::Ambience { .. } => Self::Movement,
            SoundOccurrenceKind::WeaponShot { .. } | SoundOccurrenceKind::WeaponReload { .. } => {
                Self::Weapon
            }
            SoundOccurrenceKind::Melee { .. } => Self::Melee,
            SoundOccurrenceKind::ThrowableOrAbility { .. } => Self::HazardOrAbility,
            SoundOccurrenceKind::Speech { .. } => Self::Speech,
        }
    }
}

/// Quantized acoustic observation delivered to an AI guard/bot.
///
/// Never leaks an unseen actor's exact transform under `CoarseRegion`, and quantizes/noises
/// `approx_position` deterministically when `uncertainty_radius_m` is nonzero under `Exact`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HearingStimulus {
    /// Simulation tick of observation.
    pub tick: u64,
    /// Activity category.
    pub class: HearingStimulusClass,
    /// Coarse region (always populated when required by disclosure).
    pub region: Option<RegionId>,
    /// Deterministically quantized/noised perceived position ONLY when disclosure granted `Exact`.
    pub approx_position: Option<Vec3>,
    /// Uncertainty radius in meters (grows as signal margin above threshold shrinks).
    pub uncertainty_radius_m: f32,
    /// Perceived level above threshold in dB (quantized to whole 1 dB steps).
    pub margin_db_quantized: i16,
    /// Whether this observation came from a nondirectional coarse-region disclosure rule.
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

fn deterministic_unit_hash(tick: u64, order: u32, seat: u16, salt: u64) -> f32 {
    let mut z = tick
        ^ (u64::from(order) << 17)
        ^ (u64::from(seat) << 41)
        ^ salt.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^= z >> 31;
    // Uniform in [-1.0, 1.0].
    let u = ((z >> 40) as f32) / ((1u32 << 24) as f32);
    u * 2.0 - 1.0
}

fn quantize_perceived_position(
    position: Vec3,
    uncertainty_m: f32,
    tick: u64,
    order: u32,
    seat: u16,
) -> Vec3 {
    let safe_u = uncertainty_m.max(0.0);
    if safe_u <= 1e-4 {
        return position;
    }
    // Snap to a deterministic coarse cell + bounded deterministic jitter within `uncertainty_m`.
    let cell = (safe_u * 0.5).max(0.25);
    let qx = (position.x / cell).round() * cell;
    let qy = (position.y / cell).round() * cell;
    let qz = (position.z / cell).round() * cell;
    let jx = deterministic_unit_hash(tick, order, seat, 1) * (safe_u * 0.25);
    let jz = deterministic_unit_hash(tick, order, seat, 2) * (safe_u * 0.25);
    let candidate = Vec3::new(qx + jx, qy, qz + jz);
    let delta = candidate - position;
    let max_offset = safe_u;
    if delta.length() > max_offset {
        position + delta.normalize() * max_offset
    } else {
        candidate
    }
}

/// Computes authorized attenuation and AI hearing stimuli identically whether audio output is
/// muted, unmuted, or running on a headless Linux match server.
#[derive(Debug, Clone)]
pub struct SoundPropagationEngine {
    /// Portal graph used for room-to-room transmission loss and path distance.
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
    #[inline]
    pub fn free_field_level_db(loudness_db_at_ref: f32, ref_radius_m: f32, distance_m: f32) -> f32 {
        let r_ref = if ref_radius_m.is_finite() {
            ref_radius_m.max(MIN_REF_RADIUS_M)
        } else {
            1.0
        };
        let d = if distance_m.is_finite() {
            distance_m.max(r_ref)
        } else {
            return f32::NEG_INFINITY;
        };
        loudness_db_at_ref - 20.0 * (d / r_ref).log10()
    }

    /// Evaluates whether an AI listener can hear `event`, returning a quantized [`HearingStimulus`].
    ///
    /// Rules:
    /// - Calls `disclosure.authorize(...)` **first**. `Hidden` returns `None` immediately.
    /// - `ListenerLocal` is strictly player-local and returns `None` for AI hearing.
    /// - `CoarseRegion` returns a nondirectional hint (`region_only: true`, `approx_position: None`)
    ///   without inspecting world position, distance, portals, or occlusion (zero oracle leak!).
    /// - `Exact` rejects unreachable sealed rooms, uses `portal_res.path_distance_m`, checks
    ///   `dist >= event.max_range_m`, traces occlusion across both same-room and portal-path
    ///   segments, and deterministically quantizes/noises `approx_position` by uncertainty radius.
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
            DisclosureLevel::Hidden | DisclosureLevel::ListenerLocal => None,
            DisclosureLevel::CoarseRegion { region } => {
                if !event.loudness_db_at_ref.is_finite() {
                    return None;
                }
                Some(HearingStimulus {
                    tick: event.tick,
                    class: HearingStimulusClass::from_occurrence(event.kind),
                    region: Some(region),
                    approx_position: None,
                    uncertainty_radius_m: self.config.max_uncertainty_m,
                    margin_db_quantized: 0,
                    region_only: true,
                })
            }
            DisclosureLevel::Exact { position } => {
                if !position.is_finite()
                    || !listener_pos.is_finite()
                    || !event.max_range_m.is_finite()
                    || !event.loudness_db_at_ref.is_finite()
                {
                    return None;
                }
                let portal_res = self.portals.shortest_loss_path(
                    event.room,
                    position,
                    listener_room,
                    listener_pos,
                );
                if portal_res.unreachable {
                    return None;
                }
                let dist = portal_res.path_distance_m;
                if !dist.is_finite() || dist >= event.max_range_m {
                    return None;
                }

                let free_db = Self::free_field_level_db(
                    event.loudness_db_at_ref,
                    event.reference_radius_m,
                    dist,
                );
                let direct_loss_db = crate::engine::trace_path_occlusion_db(
                    occluder,
                    event.room,
                    position,
                    listener_room,
                    listener_pos,
                    &portal_res,
                );
                let total_loss_db = portal_res.portal_loss_db + direct_loss_db;
                let received_db = free_db - total_loss_db - self.config.ambient_masking_db;
                let margin_db = received_db - self.config.agent_threshold_db;
                if !margin_db.is_finite() || margin_db < 0.0 {
                    return None;
                }

                let clarity = (margin_db / 24.0).clamp(0.0, 1.0);
                let uncertainty = self.config.max_uncertainty_m
                    + (self.config.min_uncertainty_m - self.config.max_uncertainty_m) * clarity;
                let approx = quantize_perceived_position(
                    position,
                    uncertainty,
                    event.tick,
                    event.event_id.order,
                    listener_seat.0,
                );

                Some(HearingStimulus {
                    tick: event.tick,
                    class: HearingStimulusClass::from_occurrence(event.kind),
                    region: event.coarse_region,
                    approx_position: Some(approx),
                    uncertainty_radius_m: uncertainty,
                    margin_db_quantized: margin_db.round() as i16,
                    region_only: false,
                })
            }
        }
    }
}

/// Extended portal acoustic geometry enabling area-weighted energy-domain transmission
/// (`-10*log10((1-f)*T_closed + f*T_open)`) and edge-diffraction loss without changing
/// [`rg_core::PortalAcousticState::current_loss_db`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PortalGeometry {
    /// Closed-door transmission loss in dB (`>= 0`).
    pub closed_loss_db: f32,
    /// Open-portal loss in dB (`>= 0`).
    pub open_loss_db: f32,
    /// Fraction of portal opening in `[0.0, 1.0]`.
    pub open_fraction: f32,
    /// Normalized portal face normal.
    pub normal: Vec3,
}

impl PortalGeometry {
    /// Computes physically motivated energy-domain transmission loss (dB) plus mild
    /// off-axis diffraction attenuation for grazing listener angles.
    pub fn effective_loss_db(&self, dir_to_listener: Vec3) -> f32 {
        let f = self.open_fraction.clamp(0.0, 1.0);
        let t_closed = 10.0_f32.powf(-self.closed_loss_db.max(0.0) / 10.0);
        let t_open = 10.0_f32.powf(-self.open_loss_db.max(0.0) / 10.0);
        let t_eff = ((1.0 - f) * t_closed + f * t_open).max(1e-6);
        let trans_db = -10.0 * t_eff.log10();
        let diff_db = if let (Some(n), Some(d)) =
            (self.normal.try_normalize(), dir_to_listener.try_normalize())
        {
            (1.0 - n.dot(d).abs()).clamp(0.0, 1.0) * 4.5 * (1.0 - 0.5 * f)
        } else {
            0.0
        };
        (trans_db + diff_db).max(0.0)
    }
}

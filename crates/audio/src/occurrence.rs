//! Simulation-side acoustic occurrence emission and exact stride-based footstep clock.
//!
//! Headless-safe: requires no audio device, no sound banks, and no client volume state.

use std::collections::BTreeMap;

use glam::Vec3;
use rg_core::{
    ActionInstanceId, ActionOrigin, AudiencePolicy, CueKey, EntityId, EventId, RegionId, RoomId,
    SeatId, SoundBankId, SubtitleKey, SurfaceId, SystemId, TeamId,
};

/// Maximum whole-stride crossings permitted per segment to guard against corrupt huge lengths.
pub const MAX_CROSSINGS_PER_SEGMENT: usize = 16;

/// Alternating foot emitted by [`StepAccumulator`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Foot {
    /// Left foot contact.
    Left,
    /// Right foot contact.
    Right,
}

impl Foot {
    fn toggle(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

/// Movement gait controlling stride length, loudness, and audible cutoff range.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Gait {
    /// Normal walking pace.
    #[default]
    Walk,
    /// High-speed sprinting.
    Sprint,
    /// Deliberate crouch-walking.
    CrouchWalk,
}

/// Character posture affecting footstep loudness and cutoff range.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stance {
    /// Upright standing posture.
    #[default]
    Standing,
    /// Crouched low posture.
    Crouching,
    /// Prone posture.
    Prone,
}

/// Accepted physics travel segment handed to [`StepAccumulator`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionSegment {
    /// Segment start position in world meters.
    pub start: Vec3,
    /// Segment end position in world meters.
    pub end: Vec3,
    /// Arc distance traveled in meters.
    pub length: f32,
    /// Ground contact material surface ID.
    pub surface: SurfaceId,
    /// `true` for teleports or respawns (resets stride phase without emitting steps).
    pub is_teleport: bool,
    /// `false` for carried platform drift or slide displacement that shouldn't advance stride.
    pub counts_toward_stride: bool,
}

/// Physics motion summary for one actor over one fixed simulation tick.
///
/// Mirrors `rg_physics::MotionReport` without coupling `rg-audio` to heavy collision crates:
/// map `report.ground_segments` via [`motion_step_from_ground_segments`], pass `report.landing_speed`,
/// and provide the touchdown contact position when landing.
#[derive(Debug, Clone, PartialEq)]
pub struct MotionStepReport {
    /// Simulation tick index.
    pub tick: u64,
    /// Moving actor identity.
    pub actor: EntityId,
    /// Monotonic actor generation (bumped on respawn).
    pub actor_gen: u32,
    /// Actor gait during this tick.
    pub gait: Gait,
    /// Actor stance during this tick.
    pub stance: Stance,
    /// Grounded state prior to this tick.
    pub grounded_before: bool,
    /// Grounded state after this tick.
    pub grounded_after: bool,
    /// Downward impact speed in m/s when transitioning airborne to grounded.
    pub landing_impact_speed: f32,
    /// World-space touchdown point for `Landing` emission (never guessed as `Vec3::ZERO`).
    pub touchdown_point: Option<Vec3>,
    /// Ground surface struck at touchdown.
    pub landing_surface: Option<SurfaceId>,
    /// `true` when the actor teleported or respawned this tick.
    pub teleported_or_respawned: bool,
    /// Ordered ground segments traversed during this tick.
    pub segments: Vec<MotionSegment>,
}

/// Adapter helper converting `(from, to, surface)` ground segments (matching
/// `rg_physics::GroundSegment`) into a [`MotionStepReport`].
#[allow(clippy::too_many_arguments)]
pub fn motion_step_from_ground_segments(
    tick: u64,
    actor: EntityId,
    actor_gen: u32,
    gait: Gait,
    stance: Stance,
    grounded_before: bool,
    grounded_after: bool,
    landing_speed: Option<f32>,
    ground_segments: &[(Vec3, Vec3, SurfaceId)],
) -> MotionStepReport {
    let segments: Vec<MotionSegment> = ground_segments
        .iter()
        .map(|&(from, to, surface)| MotionSegment {
            start: from,
            end: to,
            length: from.distance(to),
            surface,
            is_teleport: false,
            counts_toward_stride: true,
        })
        .collect();
    let touchdown_point = landing_speed
        .and_then(|_| segments.first().map(|s| s.start));
    let landing_surface = landing_speed
        .and_then(|_| segments.first().map(|s| s.surface));
    MotionStepReport {
        tick,
        actor,
        actor_gen,
        gait,
        stance,
        grounded_before,
        grounded_after,
        landing_impact_speed: landing_speed.unwrap_or(0.0),
        touchdown_point,
        landing_surface,
        teleported_or_respawned: false,
        segments,
    }
}

/// Logical sound layer within one occurrence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u16)]
pub enum SoundLayerKind {
    /// Primary close transient (shot crack, footfall sole, impact).
    Primary = 0,
    /// Mechanical / equipment layer (bolt click, gear rattle).
    Mechanical = 1,
    /// Distant report / exterior crack.
    DistantReport = 2,
    /// Room tail / acoustic decay layer.
    RoomTail = 3,
}

/// Category of simulation sound occurrence.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SoundOccurrenceKind {
    /// Footstep emitted on a whole stride crossing.
    Footstep {
        /// Left or right foot.
        foot: Foot,
        /// Contact surface material.
        surface: SurfaceId,
        /// Actor gait at crossing.
        gait: Gait,
        /// Actor stance at crossing.
        stance: Stance,
    },
    /// Landing impact after airborne travel.
    Landing {
        /// Contact surface material.
        surface: SurfaceId,
        /// Downward impact speed (m/s).
        impact_speed: f32,
    },
    /// Accepted firearm shot (emits multi-layer cues under one occurrence).
    WeaponShot {
        /// Fire report bank.
        bank: SoundBankId,
        /// Weapon-authored hearing range override in meters.
        hearing_range_m: f32,
    },
    /// Weapon reload milestone cue.
    WeaponReload {
        /// Foley bank.
        bank: SoundBankId,
        /// Reload stage/milestone index.
        stage: u16,
    },
    /// Melee swing (`confirmed_hit == false` selects `swish_bank` and never leaks hit bank).
    Melee {
        /// Hit impact bank used only when `confirmed_hit == true`.
        bank: SoundBankId,
        /// Distinct swish bank used when `confirmed_hit == false`.
        swish_bank: Option<SoundBankId>,
        /// Surface struck if confirmed.
        surface: Option<SurfaceId>,
        /// `true` only when authority confirmed contact.
        confirmed_hit: bool,
    },
    /// Throwable or ability lifecycle cue.
    ThrowableOrAbility {
        /// Bank identifier.
        bank: SoundBankId,
        /// Whether this is a high-priority hazard (e.g., grenade fuse warning).
        is_hazard: bool,
        /// Whether this cue loops continuously (eligible for silent virtualization).
        looping: bool,
    },
    /// Dialogue / speech cue with subtitle fallback.
    Speech {
        /// Voice bank.
        bank: SoundBankId,
        /// Localization subtitle key.
        subtitle: SubtitleKey,
    },
    /// Room ambience loop activation.
    Ambience {
        /// Ambience bank.
        bank: SoundBankId,
    },
}

impl SoundOccurrenceKind {
    /// Compact stable `CueKey::kind` tag.
    pub const fn kind_tag(self) -> u16 {
        match self {
            Self::Footstep { .. } => 1,
            Self::Landing { .. } => 2,
            Self::WeaponShot { .. } => 3,
            Self::WeaponReload { .. } => 4,
            Self::Melee { .. } => 5,
            Self::ThrowableOrAbility { .. } => 6,
            Self::Speech { .. } => 7,
            Self::Ambience { .. } => 8,
        }
    }
}

/// Simulation-emitted acoustic event handed to both AI Hearing and Presentation Mixer.
#[derive(Debug, Clone, PartialEq)]
pub struct WorldSoundEvent {
    /// Committed event ID.
    pub event_id: EventId,
    /// Deduplication key shared between prediction and confirmation.
    pub cue_key: CueKey,
    /// Producing actor (if any).
    pub source_actor: Option<EntityId>,
    /// Source actor generation (prevents post-respawn leaks).
    pub source_gen: u32,
    /// Team affiliation of the source.
    pub source_team: Option<TeamId>,
    /// Owner seat (for local predictions / owner-only cues).
    pub source_owner_seat: Option<SeatId>,
    /// Explicit audience restriction evaluated before disclosure oracle rules.
    pub audience: AudiencePolicy,
    /// World-space emission point (meters) filtered by `DisclosureOracle` before reaching listeners.
    pub world_position: Vec3,
    /// Acoustic room containing the source.
    pub room: RoomId,
    /// Coarse region label for region-only hints.
    pub coarse_region: Option<RegionId>,
    /// Source loudness at reference radius (default 1 m), in dB SPL.
    pub loudness_db_at_ref: f32,
    /// Reference radius in meters (default `1.0`).
    pub reference_radius_m: f32,
    /// Maximum audible/hearing cutoff range in meters.
    pub max_range_m: f32,
    /// Occurrence descriptor.
    pub kind: SoundOccurrenceKind,
    /// Optional subtitle key for captions/accessibility.
    pub subtitle_key: Option<SubtitleKey>,
    /// Whether this event represents a local client prediction awaiting confirmation.
    pub is_predicted: bool,
    /// Layer descriptors emitted for this event.
    pub layers: Vec<SoundLayerKind>,
    /// Simulation tick index.
    pub tick: u64,
    /// Priority (higher survives busy mixes and caption caps).
    pub priority: u8,
}

/// Alias matching design documentation terminology.
pub type SoundOccurrence = WorldSoundEvent;

/// Configuration for [`StepAccumulator`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepAccumulatorConfig {
    /// World epoch for generated event and action IDs.
    pub world_epoch: u64,
    /// Stride distance for walking (meters).
    pub walk_stride_m: f32,
    /// Stride distance for crouch-walking (meters).
    pub crouch_stride_m: f32,
    /// Stride distance for sprinting (meters).
    pub sprint_stride_m: f32,
    /// Minimum downward impact speed (m/s) that emits a landing sound.
    pub landing_threshold_mps: f32,
    /// Default loudness (dB at 1 m) for walking footsteps.
    pub walk_loudness_db: f32,
    /// Default loudness (dB at 1 m) for sprinting footsteps.
    pub sprint_loudness_db: f32,
    /// Default loudness (dB at 1 m) for crouching footsteps.
    pub crouch_loudness_db: f32,
}

impl Default for StepAccumulatorConfig {
    fn default() -> Self {
        Self {
            world_epoch: 0,
            walk_stride_m: 1.0,
            crouch_stride_m: 0.75,
            sprint_stride_m: 1.45,
            landing_threshold_mps: 2.0,
            walk_loudness_db: 70.0,
            sprint_loudness_db: 80.0,
            crouch_loudness_db: 48.0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct ActorStrideState {
    actor_gen: u32,
    phase_fraction: f64,
    next_foot: Foot,
    occurrence_counter: u32,
}

impl ActorStrideState {
    const fn new(actor_gen: u32) -> Self {
        Self {
            actor_gen,
            phase_fraction: 0.0,
            next_foot: Foot::Left,
            occurrence_counter: 0,
        }
    }
}

/// Deterministic stride-based footstep and landing occurrence emitter.
#[derive(Debug, Clone)]
pub struct StepAccumulator {
    config: StepAccumulatorConfig,
    actors: BTreeMap<EntityId, ActorStrideState>,
    next_event_order: u32,
}

impl StepAccumulator {
    /// Creates a new step accumulator.
    pub fn new(config: StepAccumulatorConfig) -> Self {
        Self {
            config,
            actors: BTreeMap::new(),
            next_event_order: 0,
        }
    }

    /// Clears all actor stride state and event ordering (called on checkpoint restore).
    pub fn clear(&mut self) {
        self.actors.clear();
        self.next_event_order = 0;
    }

    /// Directly sets an actor's initial stride phase fraction `[0.0, 1.0)`.
    pub fn set_phase_fraction(&mut self, actor: EntityId, actor_gen: u32, phase: f64) {
        let entry = self
            .actors
            .entry(actor)
            .or_insert_with(|| ActorStrideState::new(actor_gen));
        entry.actor_gen = actor_gen;
        entry.phase_fraction = if phase.is_finite() {
            phase.clamp(0.0, 0.999_999)
        } else {
            0.0
        };
    }

    /// Reads an actor's current retained stride phase fraction `[0.0, 1.0)`.
    pub fn phase_fraction(&self, actor: EntityId) -> f64 {
        self.actors.get(&actor).map_or(0.0, |s| s.phase_fraction)
    }

    /// Resets stride state for an actor (teleport or respawn).
    pub fn reset_actor(&mut self, actor: EntityId, new_actor_gen: u32) {
        self.actors.insert(actor, ActorStrideState::new(new_actor_gen));
    }

    /// Returns stride length in meters for `(gait, stance)`.
    pub fn stride_length_m(&self, gait: Gait, stance: Stance) -> f64 {
        let base = match (gait, stance) {
            (_, Stance::Crouching | Stance::Prone) | (Gait::CrouchWalk, _) => {
                self.config.crouch_stride_m
            }
            (Gait::Sprint, _) => self.config.sprint_stride_m,
            _ => self.config.walk_stride_m,
        };
        if base.is_finite() {
            f64::from(base).max(0.1)
        } else {
            1.0
        }
    }

    fn loudness_for(&self, gait: Gait, stance: Stance) -> f32 {
        match (gait, stance) {
            (_, Stance::Crouching | Stance::Prone) | (Gait::CrouchWalk, _) => {
                self.config.crouch_loudness_db
            }
            (Gait::Sprint, _) => self.config.sprint_loudness_db,
            _ => self.config.walk_loudness_db,
        }
    }

    fn max_range_for(gait: Gait, stance: Stance) -> f32 {
        match (gait, stance) {
            (_, Stance::Crouching | Stance::Prone) | (Gait::CrouchWalk, _) => 10.0,
            (Gait::Sprint, _) => 32.0,
            _ => 22.0,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_step_event(
        config: StepAccumulatorConfig,
        next_event_order: &mut u32,
        state: &mut ActorStrideState,
        report: &MotionStepReport,
        source_team: Option<TeamId>,
        room: RoomId,
        coarse_region: Option<RegionId>,
        cross_pos: Vec3,
        surface: SurfaceId,
        loudness: f32,
        max_range_m: f32,
    ) -> WorldSoundEvent {
        let foot = state.next_foot;
        state.next_foot = foot.toggle();
        state.phase_fraction = 0.0;

        let occ = state.occurrence_counter;
        state.occurrence_counter = state.occurrence_counter.wrapping_add(1);
        let order = *next_event_order;
        *next_event_order = next_event_order.wrapping_add(1);

        let kind = SoundOccurrenceKind::Footstep {
            foot,
            surface,
            gait: report.gait,
            stance: report.stance,
        };
        let action = ActionInstanceId {
            epoch: config.world_epoch,
            actor: report.actor,
            actor_gen: report.actor_gen,
            origin: ActionOrigin::System { seq: 0 },
            ordinal: 1,
        };
        WorldSoundEvent {
            event_id: EventId {
                epoch: config.world_epoch,
                tick: report.tick,
                system: SystemId::Audio,
                order,
            },
            cue_key: CueKey::for_action(
                action,
                kind.kind_tag(),
                0,
                occ,
                SoundLayerKind::Primary as u16,
                0,
            ),
            source_actor: Some(report.actor),
            source_gen: report.actor_gen,
            source_team,
            source_owner_seat: None,
            audience: AudiencePolicy::Public,
            world_position: cross_pos,
            room,
            coarse_region,
            loudness_db_at_ref: loudness,
            reference_radius_m: 1.0,
            max_range_m,
            kind,
            subtitle_key: None,
            is_predicted: false,
            layers: vec![SoundLayerKind::Primary, SoundLayerKind::Mechanical],
            tick: report.tick,
            priority: 45,
        }
    }

    /// Processes a [`MotionStepReport`] and emits indexed footstep and landing occurrences.
    ///
    /// Guarantees:
    /// - Scaled epsilon (`1e-6 * stride_len`) consistently across crossing and remainder checks.
    /// - Capped at [`MAX_CROSSINGS_PER_SEGMENT`] per segment against corrupt segment lengths.
    /// - Exact boundary hits defer attribution to the arriving segment (even if zero-length).
    /// - Stance (`Crouching`/`Prone`) reduces `max_range_m` even when `gait == Gait::Walk`.
    pub fn process_motion(
        &mut self,
        report: &MotionStepReport,
        source_team: Option<TeamId>,
        room: RoomId,
        coarse_region: Option<RegionId>,
    ) -> Vec<WorldSoundEvent> {
        let stride_len = self.stride_length_m(report.gait, report.stance);
        let loudness = self.loudness_for(report.gait, report.stance);
        let max_range_m = Self::max_range_for(report.gait, report.stance);
        let eps = 1e-6_f64 * stride_len;
        let eps_phase = 1e-6_f64;

        let mut out = Vec::new();
        let state = self
            .actors
            .entry(report.actor)
            .or_insert_with(|| ActorStrideState::new(report.actor_gen));

        if state.actor_gen != report.actor_gen || report.teleported_or_respawned {
            *state = ActorStrideState::new(report.actor_gen);
            return out;
        }

        // Landing event uses explicit touchdown point (or first segment start, never phantom origin).
        if !report.grounded_before
            && report.grounded_after
            && report.landing_impact_speed.is_finite()
            && report.landing_impact_speed >= self.config.landing_threshold_mps
        {
            let pos_opt = report
                .touchdown_point
                .or_else(|| report.segments.first().map(|s| s.start))
                .filter(|p| p.is_finite());
            if let Some(pos) = pos_opt {
                let surface = report
                    .landing_surface
                    .or_else(|| report.segments.first().map(|s| s.surface))
                    .unwrap_or_default();
                let occ = state.occurrence_counter;
                state.occurrence_counter = state.occurrence_counter.wrapping_add(1);
                let order = self.next_event_order;
                self.next_event_order = self.next_event_order.wrapping_add(1);
                let landing_loudness = (self.config.walk_loudness_db
                    + (report.landing_impact_speed - self.config.landing_threshold_mps) * 2.5)
                    .clamp(55.0, 96.0);
                let kind = SoundOccurrenceKind::Landing {
                    surface,
                    impact_speed: report.landing_impact_speed,
                };
                let action = ActionInstanceId {
                    epoch: self.config.world_epoch,
                    actor: report.actor,
                    actor_gen: report.actor_gen,
                    origin: ActionOrigin::System { seq: 0 },
                    ordinal: 2,
                };
                out.push(WorldSoundEvent {
                    event_id: EventId {
                        epoch: self.config.world_epoch,
                        tick: report.tick,
                        system: SystemId::Audio,
                        order,
                    },
                    cue_key: CueKey::for_action(
                        action,
                        kind.kind_tag(),
                        0,
                        occ,
                        SoundLayerKind::Primary as u16,
                        0,
                    ),
                    source_actor: Some(report.actor),
                    source_gen: report.actor_gen,
                    source_team,
                    source_owner_seat: None,
                    audience: AudiencePolicy::Public,
                    world_position: pos,
                    room,
                    coarse_region,
                    loudness_db_at_ref: landing_loudness,
                    reference_radius_m: 1.0,
                    max_range_m: 35.0,
                    kind,
                    subtitle_key: None,
                    is_predicted: false,
                    layers: vec![SoundLayerKind::Primary, SoundLayerKind::Mechanical],
                    tick: report.tick,
                    priority: 55,
                });
            }
        }

        let seg_count = report.segments.len();
        for (idx, seg) in report.segments.iter().enumerate() {
            if seg.is_teleport {
                state.phase_fraction = 0.0;
                continue;
            }
            if !seg.counts_toward_stride {
                continue;
            }
            if !seg.start.is_finite()
                || !seg.end.is_finite()
                || !seg.length.is_finite()
                || seg.length < 0.0
            {
                continue;
            }

            let has_arriving_seg = report.segments[idx + 1..]
                .iter()
                .find(|next| next.is_teleport || next.counts_toward_stride)
                .is_some_and(|next| !next.is_teleport && next.counts_toward_stride);

            // Handle deferred exact-boundary attribution arriving at this segment (including length == 0).
            if state.phase_fraction >= 1.0 - eps_phase {
                out.push(Self::emit_step_event(
                    self.config,
                    &mut self.next_event_order,
                    state,
                    report,
                    source_team,
                    room,
                    coarse_region,
                    seg.start,
                    seg.surface,
                    loudness,
                    max_range_m,
                ));
            }

            let seg_len = f64::from(seg.length);
            if seg_len <= 0.0 {
                continue;
            }

            let mut seg_cursor = 0.0_f64;
            let mut crossings = 0usize;
            while seg_cursor < seg_len && crossings < MAX_CROSSINGS_PER_SEGMENT {
                let remaining_seg = seg_len - seg_cursor;
                let needed_m = (1.0 - state.phase_fraction).max(0.0) * stride_len;

                if remaining_seg + eps >= needed_m {
                    // Exact end-of-segment hit with an arriving segment defers to arriving surface.
                    let at_exact_end = (remaining_seg - needed_m).abs() <= eps;
                    if at_exact_end && has_arriving_seg && idx + 1 < seg_count {
                        state.phase_fraction = 1.0;
                        break;
                    }

                    let cross_dist = needed_m.min(remaining_seg);
                    seg_cursor += cross_dist;
                    let t = (seg_cursor / seg_len).clamp(0.0, 1.0) as f32;
                    let cross_pos = seg.start.lerp(seg.end, t);
                    out.push(Self::emit_step_event(
                        self.config,
                        &mut self.next_event_order,
                        state,
                        report,
                        source_team,
                        room,
                        coarse_region,
                        cross_pos,
                        seg.surface,
                        loudness,
                        max_range_m,
                    ));
                    crossings += 1;

                    if (remaining_seg - cross_dist).abs() <= eps {
                        seg_cursor = seg_len;
                    }
                } else {
                    state.phase_fraction += remaining_seg / stride_len;
                    break;
                }
            }
        }

        out
    }

    /// Builds a multi-layer weapon shot occurrence sharing one `ActionInstanceId` between client
    /// prediction and server confirmation so confirmation never double-plays.
    #[allow(clippy::too_many_arguments)]
    pub fn emit_weapon_shot(
        &mut self,
        tick: u64,
        action: ActionInstanceId,
        occurrence: u32,
        source_actor: EntityId,
        source_gen: u32,
        source_team: Option<TeamId>,
        world_position: Vec3,
        room: RoomId,
        bank: SoundBankId,
        loudness_db_at_ref: f32,
        hearing_range_m: f32,
        is_predicted: bool,
    ) -> WorldSoundEvent {
        let order = self.next_event_order;
        self.next_event_order = self.next_event_order.wrapping_add(1);
        let kind = SoundOccurrenceKind::WeaponShot {
            bank,
            hearing_range_m,
        };
        WorldSoundEvent {
            event_id: EventId {
                epoch: self.config.world_epoch,
                tick,
                system: SystemId::Audio,
                order,
            },
            cue_key: CueKey::for_action(
                action,
                kind.kind_tag(),
                1,
                occurrence,
                SoundLayerKind::Primary as u16,
                0,
            ),
            source_actor: Some(source_actor),
            source_gen,
            source_team,
            source_owner_seat: None,
            audience: AudiencePolicy::Public,
            world_position,
            room,
            coarse_region: None,
            loudness_db_at_ref,
            reference_radius_m: 1.0,
            max_range_m: if hearing_range_m.is_finite() {
                hearing_range_m.max(1.0)
            } else {
                1.0
            },
            kind,
            subtitle_key: None,
            is_predicted,
            layers: vec![
                SoundLayerKind::Primary,
                SoundLayerKind::Mechanical,
                SoundLayerKind::DistantReport,
                SoundLayerKind::RoomTail,
            ],
            tick,
            priority: 85,
        }
    }
}

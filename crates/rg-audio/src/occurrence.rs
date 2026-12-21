//! Simulation-side acoustic occurrence emission and exact stride-based footstep clock
//! (`docs/logic/03-audio.md` §03.1).
//!
//! Headless-safe: requires no audio device, no sound banks, and no client volume state.

use std::collections::HashMap;

use rg_contracts::{
    ActionInstanceId, ActorId, AudiencePolicy, CueKey, EventId, Gait, MotionStepReport, RegionId,
    RoomId, SoundBankId, Stance, SubtitleKey, SurfaceMaterialId, SystemId, TeamId, Tick, Vec3,
};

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

/// Logical sound layer within one occurrence (`docs/logic/03-audio.md` §03.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
        surface: SurfaceMaterialId,
        /// Actor gait at crossing.
        gait: Gait,
        /// Actor stance at crossing.
        stance: Stance,
    },
    /// Landing impact after airborne travel.
    Landing {
        /// Contact surface material.
        surface: SurfaceMaterialId,
        /// Downward impact speed (m/s).
        impact_speed: f32,
    },
    /// Accepted firearm shot (emits multi-layer cues under one occurrence).
    WeaponShot {
        /// Fire report bank.
        bank: SoundBankId,
        /// Optional weapon-authored hearing range override (supports quiet/suppressed guns like P4/S4!).
        hearing_range_m: f32,
    },
    /// Weapon reload milestone cue.
    WeaponReload {
        /// Foley bank.
        bank: SoundBankId,
        /// Reload stage/milestone index.
        stage: u16,
    },
    /// Melee swing (`confirmed_hit == false` plays swish only; never leaks miss as hit).
    Melee {
        /// Swing or hit bank.
        bank: SoundBankId,
        /// Surface struck if confirmed.
        surface: Option<SurfaceMaterialId>,
        /// `true` only when authority confirmed contact.
        confirmed_hit: bool,
    },
    /// Throwable or ability lifecycle cue.
    ThrowableOrAbility {
        /// Bank identifier.
        bank: SoundBankId,
        /// Whether this is a high-priority hazard (e.g., grenade fuse warning).
        is_hazard: bool,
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

/// Simulation-emitted acoustic event handed to both AI Hearing and Presentation Mixer.
#[derive(Debug, Clone, PartialEq)]
pub struct WorldSoundEvent {
    /// Committed event ID.
    pub event_id: EventId,
    /// Deduplication key shared between prediction and confirmation.
    pub cue_key: CueKey,
    /// Producing actor (if any).
    pub source_actor: Option<ActorId>,
    /// Source actor generation (prevents post-respawn leaks).
    pub source_gen: u32,
    /// Team affiliation of the source.
    pub source_team: Option<TeamId>,
    /// Owner seat (for local predictions / owner-only cues).
    pub source_owner_seat: Option<rg_contracts::SeatId>,
    /// Who is allowed to hear this event before disclosure checks.
    pub audience: AudiencePolicy,
    /// Exact world-space emission point (meters) — filtered by `DisclosureOracle` before reaching listeners!
    pub world_position: Vec3,
    /// Acoustic room containing the source.
    pub room: RoomId,
    /// Coarse region label for region-only hints.
    pub coarse_region: Option<RegionId>,
    /// Source loudness at reference radius (1 m by default), in dB SPL.
    pub loudness_db_at_ref: f32,
    /// Reference radius (meters, default 1.0).
    pub reference_radius_m: f32,
    /// Maximum audible/hearing cutoff range (meters).
    pub max_range_m: f32,
    /// Occurrence descriptor.
    pub kind: SoundOccurrenceKind,
    /// Optional subtitle key for captions/accessibility.
    pub subtitle_key: Option<SubtitleKey>,
    /// Whether this event represents a local client prediction awaiting confirmation.
    pub is_predicted: bool,
    /// Layer descriptors emitted for this event.
    pub layers: Vec<SoundLayerKind>,
    /// Tick at which this occurrence happened.
    pub tick: Tick,
    /// Priority (higher survives busy mixes and caption caps).
    pub priority: u8,
}

/// Alias matching doc terminology.
pub type SoundOccurrence = WorldSoundEvent;

/// Configuration for [`StepAccumulator`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepAccumulatorConfig {
    /// World epoch for generated event IDs.
    pub world_epoch: u64,
    /// Stride distance for walking (meters, default `1.0`).
    pub walk_stride_m: f32,
    /// Stride distance for crouch-walking (meters, default `0.75`).
    pub crouch_stride_m: f32,
    /// Stride distance for sprinting (meters, default `1.45`).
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
    /// Fraction of one stride `[0.0, 1.0)` — preserved smoothly across gait changes!
    phase_fraction: f64,
    next_foot: Foot,
    occurrence_counter: u32,
}

impl ActorStrideState {
    fn new(actor_gen: u32) -> Self {
        Self {
            actor_gen,
            phase_fraction: 0.0,
            next_foot: Foot::Left,
            occurrence_counter: 0,
        }
    }
}

/// Stride-based footstep and landing occurrence emitter (`docs/logic/03-audio.md` §03.1).
///
/// Reproduces exact boundary math:
/// - Starting at `phase = 0.90` on a `1.0 m` stride:
///   moving `6 cm` on stone (`0.96`) then `7 cm` on metal (`1.03`) crosses `4 cm` into metal,
///   emitting **one metal step** and retaining `0.03`!
#[derive(Debug, Clone)]
pub struct StepAccumulator {
    config: StepAccumulatorConfig,
    actors: HashMap<ActorId, ActorStrideState>,
    next_event_order: u32,
}

impl StepAccumulator {
    /// Creates a new step accumulator.
    pub fn new(config: StepAccumulatorConfig) -> Self {
        Self {
            config,
            actors: HashMap::new(),
            next_event_order: 0,
        }
    }

    /// Directly sets an actor's initial stride phase fraction (useful for tests/checkpoint restore).
    pub fn set_phase_fraction(&mut self, actor: ActorId, actor_gen: u32, phase: f64) {
        let entry = self
            .actors
            .entry(actor)
            .or_insert_with(|| ActorStrideState::new(actor_gen));
        entry.actor_gen = actor_gen;
        entry.phase_fraction = phase.clamp(0.0, 0.999_999);
    }

    /// Reads an actor's current retained stride phase fraction `[0.0, 1.0)`.
    pub fn phase_fraction(&self, actor: ActorId) -> f64 {
        self.actors.get(&actor).map(|s| s.phase_fraction).unwrap_or(0.0)
    }

    /// Resets stride state for an actor (called on teleport or respawn).
    pub fn reset_actor(&mut self, actor: ActorId, new_actor_gen: u32) {
        self.actors.insert(actor, ActorStrideState::new(new_actor_gen));
    }

    /// Returns the stride length in meters for the given gait/stance.
    pub fn stride_length_m(&self, gait: Gait, stance: Stance) -> f64 {
        let base = match (gait, stance) {
            (_, Stance::Crouching | Stance::Prone) | (Gait::CrouchWalk, _) => {
                self.config.crouch_stride_m
            }
            (Gait::Sprint, _) => self.config.sprint_stride_m,
            _ => self.config.walk_stride_m,
        };
        (base as f64).max(0.1)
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

    /// Processes a physics [`MotionStepReport`] and emits indexed footstep & landing occurrences.
    pub fn process_motion(
        &mut self,
        report: &MotionStepReport,
        source_team: Option<TeamId>,
        room: RoomId,
        coarse_region: Option<RegionId>,
    ) -> Vec<WorldSoundEvent> {
        let stride_len = self.stride_length_m(report.gait, report.stance);
        let loudness = self.loudness_for(report.gait, report.stance);
        let mut out = Vec::new();
        let state = self
            .actors
            .entry(report.actor)
            .or_insert_with(|| ActorStrideState::new(report.actor_gen));

        // Reset on respawn/generation change or explicit teleport.
        if state.actor_gen != report.actor_gen || report.teleported_or_respawned {
            *state = ActorStrideState::new(report.actor_gen);
            return out;
        }

        // Landing event (airborne -> grounded above threshold) emits separately from stride steps.
        if !report.grounded_before
            && report.grounded_after
            && report.landing_impact_speed.is_finite()
            && report.landing_impact_speed >= self.config.landing_threshold_mps
        {
            if let Some(surface) = report.support_material {
                let pos = report
                    .segments
                    .last()
                    .map(|s| s.end)
                    .unwrap_or(Vec3::ZERO);
                let occ = state.occurrence_counter;
                state.occurrence_counter = state.occurrence_counter.wrapping_add(1);
                let order = self.next_event_order;
                self.next_event_order = self.next_event_order.wrapping_add(1);
                let landing_loudness = (self.config.walk_loudness_db
                    + (report.landing_impact_speed - self.config.landing_threshold_mps) * 2.5)
                    .clamp(55.0, 96.0);
                out.push(WorldSoundEvent {
                    event_id: EventId {
                        epoch: self.config.world_epoch,
                        tick: report.tick,
                        system: SystemId::Audio,
                        order,
                    },
                    cue_key: CueKey {
                        action: ActionInstanceId {
                            world_epoch: self.config.world_epoch,
                            actor_gen: report.actor_gen,
                            initiating_seq: 0,
                            action_ordinal: 2, // Landing stream
                        },
                        stage: 0,
                        occurrence: occ,
                        layer: SoundLayerKind::Primary as u16,
                    },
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
                    kind: SoundOccurrenceKind::Landing {
                        surface,
                        impact_speed: report.landing_impact_speed,
                    },
                    subtitle_key: None,
                    is_predicted: false,
                    layers: vec![SoundLayerKind::Primary, SoundLayerKind::Mechanical],
                    tick: report.tick,
                    priority: 55,
                });
            }
        }

        // Process each accepted ground segment in exact order.
        for seg in &report.segments {
            if seg.is_teleport {
                state.phase_fraction = 0.0;
                continue;
            }
            if !seg.counts_toward_stride() {
                continue;
            }

            let seg_len = seg.length as f64;
            let mut seg_cursor = 0.0_f64;
            // Small epsilon to handle binary float representations like 0.98 + 0.02 = 0.999999999...
            let eps = 1e-6_f64;

            while seg_cursor < seg_len {
                let remaining_seg = seg_len - seg_cursor;
                let needed_m = ((1.0 - state.phase_fraction).max(0.0)) * stride_len;

                if remaining_seg + eps >= needed_m {
                    // Whole stride crossing inside this segment!
                    let cross_dist = needed_m.min(remaining_seg);
                    seg_cursor += cross_dist;
                    let t = if seg_len > 1e-12 {
                        (seg_cursor / seg_len).clamp(0.0, 1.0) as f32
                    } else {
                        1.0
                    };
                    let cross_pos = seg.start.lerp(seg.end, t);
                    let foot = state.next_foot;
                    state.next_foot = foot.toggle();
                    state.phase_fraction = 0.0;

                    let occ = state.occurrence_counter;
                    state.occurrence_counter = state.occurrence_counter.wrapping_add(1);
                    let order = self.next_event_order;
                    self.next_event_order = self.next_event_order.wrapping_add(1);

                    out.push(WorldSoundEvent {
                        event_id: EventId {
                            epoch: self.config.world_epoch,
                            tick: report.tick,
                            system: SystemId::Audio,
                            order,
                        },
                        cue_key: CueKey {
                            action: ActionInstanceId {
                                world_epoch: self.config.world_epoch,
                                actor_gen: report.actor_gen,
                                initiating_seq: 0,
                                action_ordinal: 1, // Footstep stream
                            },
                            stage: 0,
                            occurrence: occ,
                            layer: SoundLayerKind::Primary as u16,
                        },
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
                        max_range_m: match report.gait {
                            Gait::Sprint => 32.0,
                            Gait::CrouchWalk => 10.0,
                            _ => 22.0,
                        },
                        kind: SoundOccurrenceKind::Footstep {
                            foot,
                            surface: seg.surface,
                            gait: report.gait,
                            stance: report.stance,
                        },
                        subtitle_key: None,
                        is_predicted: false,
                        layers: vec![SoundLayerKind::Primary, SoundLayerKind::Mechanical],
                        tick: report.tick,
                        priority: 45,
                    });
                    // Snap microscopic negative remainder to zero.
                    if (remaining_seg - cross_dist).abs() <= eps * stride_len {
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

    /// Helper to build a multi-layer weapon shot occurrence (shares one `ActionInstanceId`
    /// between client prediction and server confirmation so confirmation never double-plays!).
    #[allow(clippy::too_many_arguments)]
    pub fn emit_weapon_shot(
        &mut self,
        tick: Tick,
        action: ActionInstanceId,
        occurrence: u32,
        source_actor: ActorId,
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
        WorldSoundEvent {
            event_id: EventId {
                epoch: self.config.world_epoch,
                tick,
                system: SystemId::Audio,
                order,
            },
            cue_key: CueKey {
                action,
                stage: 1,
                occurrence,
                layer: SoundLayerKind::Primary as u16,
            },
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
            max_range_m: hearing_range_m.max(1.0),
            kind: SoundOccurrenceKind::WeaponShot {
                bank,
                hearing_range_m,
            },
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

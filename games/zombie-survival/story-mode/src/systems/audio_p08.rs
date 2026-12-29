//! Phase 08 — Audio and immersion deterministic contracts (items 104–113).
//!
//! Gameplay simulation and hearing are strictly independent of audio playback or muting.
//! This module models spatialization, ambience scheduling, footsteps, gunfire voices,
//! infected vocal palettes, reverb zones, portal occlusion, bar-quantized adaptive score,
//! 5-bus mixing/ducking/limiting, and player exertion sound debouncing.

use crate::systems::physics_p07::{SeededRng, Vec3};
use serde::{Deserialize, Serialize};

/// Audio bus categories required by the Phase 08 mix architecture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AudioBus {
    Speech,
    Action,
    Ambience,
    Score,
    Ui,
}

// ---------------------------------------------------------------------------
// 104 · Spatial sound — Listener axes (+X east, +Z north) and rolloff curve
// ---------------------------------------------------------------------------

/// Listener pose in world metres (+X east, +Y up, +Z north).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct AudioListener {
    pub position: Vec3,
    /// Unit horizontal forward direction.
    pub forward: Vec3,
}

impl AudioListener {
    pub fn new(position: Vec3, forward: Vec3) -> Self {
        let f = Vec3::new(forward.x, 0.0, forward.z).normalized();
        Self {
            position,
            forward: if f.len_sq() > 0.5 {
                f
            } else {
                Vec3::new(0.0, 0.0, 1.0)
            },
        }
    }

    /// Right-hand compass vector (+X east when facing +Z north).
    pub fn right(&self) -> Vec3 {
        Vec3::new(self.forward.z, 0.0, -self.forward.x)
    }

    /// Computes stereo pan in `[-1, 1]` (-1 left, +1 right) and inverse-distance attenuation in dB.
    pub fn spatialize(&self, source: Vec3, ref_dist_m: f64, rolloff: f64) -> (f64, f64) {
        let delta = source.sub(self.position);
        let dist = delta.len().max(ref_dist_m);
        let dir = Vec3::new(delta.x, 0.0, delta.z).normalized();
        let pan = dir.dot(self.right()).clamp(-1.0, 1.0);
        // Inverse-distance model: gain = ref / (ref + rolloff * (dist - ref))
        let gain = ref_dist_m / (ref_dist_m + rolloff * (dist - ref_dist_m));
        let atten_db = 20.0 * gain.max(1e-6).log10();
        (pan, atten_db)
    }
}

// ---------------------------------------------------------------------------
// 105 · Ambience — Non-repeating seeded one-shot & crossfade scheduler
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WeatherBed {
    Clear,
    Overcast,
    Rain,
    Wind,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AmbienceScheduler {
    pub last_one_shot: Option<usize>,
    pub bed_crossfade_s: f64,
    pub next_event_tick: u64,
    pub rng: SeededRng,
}

impl AmbienceScheduler {
    pub fn new(seed: u64) -> Self {
        Self {
            last_one_shot: None,
            bed_crossfade_s: 2.5,
            next_event_tick: 600,
            rng: SeededRng::new(seed),
        }
    }

    /// Returns the index of the next distinct ambience one-shot if due at `tick`.
    pub fn step(&mut self, tick: u64, palette_len: usize) -> Option<usize> {
        if palette_len == 0 || tick < self.next_event_tick {
            return None;
        }
        let mut pick = (self.rng.next_u64() as usize) % palette_len;
        if palette_len > 1 && self.last_one_shot == Some(pick) {
            pick = (pick + 1) % palette_len;
        }
        self.last_one_shot = Some(pick);
        let gap_ticks = 900 + (self.rng.next_u64() % 1800); // 15–45 s
        self.next_event_tick = tick + gap_ticks;
        Some(pick)
    }
}

// ---------------------------------------------------------------------------
// 106 · Footsteps — Surface, speed, and load mapping
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FootstepSurface {
    Asphalt,
    Gravel,
    Soil,
    Mud,
    Wood,
    Metal,
    Water,
    Glass,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FootstepEvent {
    pub surface: FootstepSurface,
    pub speed_mps: f64,
    pub load_kg: f64,
    pub gain_db: f64,
    pub onset_tick: u64,
}

pub fn build_footstep_event(
    surface: FootstepSurface,
    speed_mps: f64,
    load_kg: f64,
    plant_tick: u64,
) -> FootstepEvent {
    let speed_factor = (speed_mps / 4.0).clamp(0.25, 1.5);
    let load_factor = 1.0 + (load_kg / 40.0).clamp(0.0, 0.35);
    let linear = (0.35 * speed_factor * load_factor).clamp(0.05, 1.0);
    FootstepEvent {
        surface,
        speed_mps,
        load_kg,
        gain_db: 20.0 * linear.log10(),
        onset_tick: plant_tick,
    }
}

// ---------------------------------------------------------------------------
// 107 · Gunfire — Transient, mechanical, tail layers + voice pool reservation
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GunfireLayers {
    pub transient: bool,
    pub mechanical: bool,
    pub indoor_tail: bool,
    pub distant_tail: bool,
    pub voice_slot: usize,
    pub onset_tick: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GunfireVoicePool {
    pub capacity: usize,
    pub active_until_tick: Vec<u64>,
}

impl GunfireVoicePool {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(4),
            active_until_tick: vec![0; capacity.max(4)],
        }
    }

    /// Reserves a non-clipping voice slot (oldest stolen only when all busy).
    pub fn trigger(&mut self, tick: u64, indoor: bool, tail_ticks: u64) -> GunfireLayers {
        let mut chosen = 0;
        let mut earliest = u64::MAX;
        for (i, &until) in self.active_until_tick.iter().enumerate() {
            if until <= tick {
                chosen = i;
                break;
            }
            if until < earliest {
                earliest = until;
                chosen = i;
            }
        }
        self.active_until_tick[chosen] = tick + tail_ticks;
        GunfireLayers {
            transient: true,
            mechanical: true,
            indoor_tail: indoor,
            distant_tail: !indoor,
            voice_slot: chosen,
            onset_tick: tick,
        }
    }
}

// ---------------------------------------------------------------------------
// 108 · Infected audio — 10-archetype vocal palettes with warning priority
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InfectedVocalArchetype {
    Walker,
    Runner,
    Breaker,
    Brute,
    Wader,
    Listener,
    Sleeper,
    Clinger,
    BellCarrier,
    Shadow,
}

impl InfectedVocalArchetype {
    pub const ALL: [Self; 10] = [
        Self::Walker,
        Self::Runner,
        Self::Breaker,
        Self::Brute,
        Self::Wader,
        Self::Listener,
        Self::Sleeper,
        Self::Clinger,
        Self::BellCarrier,
        Self::Shadow,
    ];

    pub const fn palette_id(self) -> &'static str {
        match self {
            Self::Walker => "inf_walker",
            Self::Runner => "inf_runner",
            Self::Breaker => "inf_breaker",
            Self::Brute => "inf_brute",
            Self::Wader => "inf_wader",
            Self::Listener => "inf_listener",
            Self::Sleeper => "inf_sleeper",
            Self::Clinger => "inf_clinger",
            Self::BellCarrier => "inf_bell_carrier",
            Self::Shadow => "inf_shadow",
        }
    }

    /// Warning cues always have protected priority over idle/effort cues.
    pub const fn warning_priority(self) -> u8 {
        match self {
            Self::BellCarrier | Self::Brute | Self::Breaker => 10,
            Self::Runner | Self::Shadow | Self::Clinger => 9,
            _ => 8,
        }
    }
}

// ---------------------------------------------------------------------------
// 109 · Reverb — Room & exterior sends with RT60 target and portal crossfade
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReverbZone {
    pub id: &'static str,
    pub target_rt60_s: f64,
    pub wet_send: f64,
}

pub const REVERB_EXTERIOR: ReverbZone = ReverbZone {
    id: "exterior_valley",
    target_rt60_s: 0.35,
    wet_send: 0.14,
};
pub const REVERB_CLINIC_WARD: ReverbZone = ReverbZone {
    id: "clinic_ward",
    target_rt60_s: 0.95,
    wet_send: 0.38,
};
pub const REVERB_STAIRWELL: ReverbZone = ReverbZone {
    id: "stairwell",
    target_rt60_s: 1.60,
    wet_send: 0.55,
};

/// Smoothly interpolates reverb send across a portal (`blend` in `[0, 1]`).
pub fn blend_reverb(a: ReverbZone, b: ReverbZone, blend: f64) -> ReverbZone {
    let t = blend.clamp(0.0, 1.0);
    ReverbZone {
        id: if t < 0.5 { a.id } else { b.id },
        target_rt60_s: a.target_rt60_s + (b.target_rt60_s - a.target_rt60_s) * t,
        wet_send: a.wet_send + (b.wet_send - a.wet_send) * t,
    }
}

// ---------------------------------------------------------------------------
// 110 · Occlusion — Portal attenuation & low-pass cutoff
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcclusionResult {
    pub attenuation_db: f64,
    pub lowpass_hz: f64,
}

/// Computes attenuation and LPF cutoff for a source separated by `solid_walls` and `closed_doors`.
/// Guarantees a closed door attenuates ≥ 6 dB relative to an open fixture.
pub fn compute_occlusion(solid_walls: u32, closed_doors: u32) -> OcclusionResult {
    let db = -(solid_walls as f64 * 12.0 + closed_doors as f64 * 8.0);
    let cutoff = match (solid_walls, closed_doors) {
        (0, 0) => 20_000.0,
        (0, _) => 1_800.0,
        _ => (1_100.0 / (solid_walls as f64)).max(350.0),
    };
    OcclusionResult {
        attenuation_db: db,
        lowpass_hz: cutoff,
    }
}

// ---------------------------------------------------------------------------
// 111 · Adaptive score — Bar-quantized state transitions
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScoreState {
    Exploration,
    Danger,
    Combat,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AdaptiveScore {
    pub current: ScoreState,
    pub pending: Option<ScoreState>,
    pub bpm: f64,
    pub beats_per_bar: u32,
    pub transition_count: u32,
}

impl AdaptiveScore {
    pub fn new(bpm: f64, beats_per_bar: u32) -> Self {
        Self {
            current: ScoreState::Exploration,
            pending: None,
            bpm: bpm.max(40.0),
            beats_per_bar: beats_per_bar.max(1),
            transition_count: 0,
        }
    }

    pub fn bar_duration_ticks(&self) -> u64 {
        let bar_s = (60.0 / self.bpm) * self.beats_per_bar as f64;
        (bar_s * 60.0).round().max(1.0) as u64
    }

    pub fn request(&mut self, next: ScoreState) {
        if next != self.current {
            self.pending = Some(next);
        }
    }

    /// Commits pending transition strictly on a bar boundary so stems never glitch or gap.
    pub fn step(&mut self, tick: u64) -> bool {
        let Some(next) = self.pending else {
            return false;
        };
        if tick.is_multiple_of(self.bar_duration_ticks()) {
            self.current = next;
            self.pending = None;
            self.transition_count += 1;
            return true;
        }
        false
    }
}

// ---------------------------------------------------------------------------
// 112 · Mixing — 5-bus gain staging, dialogue ducking, limiter, reduced-range
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct MixConfig {
    pub target_lufs: f64,
    pub true_peak_ceiling_dbtp: f64,
    pub speech_gain_db: f64,
    pub action_gain_db: f64,
    pub ambience_gain_db: f64,
    pub score_gain_db: f64,
    pub ui_gain_db: f64,
    pub duck_db: f64,
    pub reduced_dynamic_range: bool,
}

impl Default for MixConfig {
    fn default() -> Self {
        Self {
            target_lufs: -18.0,
            true_peak_ceiling_dbtp: -1.0,
            speech_gain_db: 0.0,
            action_gain_db: -3.0,
            ambience_gain_db: -12.0,
            score_gain_db: -9.0,
            ui_gain_db: -6.0,
            duck_db: -6.5,
            reduced_dynamic_range: false,
        }
    }
}

impl MixConfig {
    /// Returns effective bus gain in dB after dialogue ducking and reduced-range compression.
    pub fn effective_bus_db(&self, bus: AudioBus, speech_active: bool) -> f64 {
        let base = match bus {
            AudioBus::Speech => self.speech_gain_db,
            AudioBus::Action => self.action_gain_db,
            AudioBus::Ambience => self.ambience_gain_db,
            AudioBus::Score => self.score_gain_db,
            AudioBus::Ui => self.ui_gain_db,
        };
        let duck = if speech_active && matches!(bus, AudioBus::Ambience | AudioBus::Score) {
            self.duck_db
        } else {
            0.0
        };
        let raw = base + duck;
        let compressed = if self.reduced_dynamic_range {
            raw * 0.55
        } else {
            raw
        };
        compressed.min(self.true_peak_ceiling_dbtp)
    }
}

// ---------------------------------------------------------------------------
// 113 · Player sounds — Breath, gear, and pain debouncing
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExertionState {
    Rest,
    Brisk,
    Exhausted,
    Injured,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlayerSoundState {
    pub state: ExertionState,
    pub last_transition_tick: Option<u64>,
    pub debounce_ticks: u64,
    pub active_loop: Option<String>,
}

impl Default for PlayerSoundState {
    fn default() -> Self {
        Self {
            state: ExertionState::Rest,
            last_transition_tick: None,
            debounce_ticks: 18,
            active_loop: None,
        }
    }
}

impl PlayerSoundState {
    /// Emits a loop cue name strictly once per debounced state transition and clears on `Rest`.
    pub fn update(&mut self, tick: u64, next: ExertionState) -> Option<&'static str> {
        if next == self.state {
            return None;
        }
        if let Some(last) = self.last_transition_tick
            && tick.saturating_sub(last) < self.debounce_ticks
            && next != ExertionState::Rest
        {
            return None;
        }
        self.state = next;
        self.last_transition_tick = Some(tick);
        let cue = match next {
            ExertionState::Rest => None,
            ExertionState::Brisk => Some("breath_brisk"),
            ExertionState::Exhausted => Some("breath_exhausted"),
            ExertionState::Injured => Some("pain_breath"),
        };
        self.active_loop = cue.map(str::to_string);
        cue
    }
}

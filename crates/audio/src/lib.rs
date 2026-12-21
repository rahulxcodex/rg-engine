//! Real-time audio presentation, spatial DSP, authoritative acoustic propagation,
//! AI hearing, captions, and listener recovery for **RG Engine**.
//!
//! Cleanly split across the authority/presentation boundary:
//! - **Authority-side (headless, zero audio device):** [`occurrence`], [`hearing`].
//! - **Presentation-side (real-time safe callback path):** [`spsc`], [`dsp`],
//!   [`mixer`], [`bank`], [`engine`], [`backend`], [`synth`].

#![deny(unsafe_code)]

pub mod backend;
pub mod bank;
pub mod dsp;
pub mod engine;
pub mod hearing;
pub mod mixer;
pub mod occurrence;
pub mod spsc;
pub mod synth;

pub use backend::{
    AudioOutputBackend, AudioRenderCallback, HeadlessAudioBackend, OfflineRenderBackend,
    RealTimeBridgeHandle, RealTimePullBridge,
};
pub use bank::{
    AudioClip, BankError, BankKey, CosmeticRng, ShuffleBag, SoundBankRegistry,
    StreamingAudioSource, decode_wav, encode_wav_pcm16, resample_sinc,
};
pub use dsp::{
    BinauralPanner, BiquadLowPass, DiffuseReverb, EarlyReflections, EqualPowerPanner,
    OnePoleSmoother, PeakLimiter, ReverbPreset,
};
pub use engine::{
    AudioEngine, AudioEngineConfig, CaptionQueue, SoundPlaySpec, trace_path_occlusion_db,
};
pub use hearing::{
    HearingConfig, HearingStimulus, HearingStimulusClass, PortalGraph, PropagationResult,
    SoundPropagationEngine,
};
pub use mixer::{
    AudioBus, AudioCommand, AudioMixer, AudioMixerConfig, AuthorizedPosition, CueLedger,
    ListenerTransform, SampleClockAnchor, VoiceClass, VoicePlayRequest,
};
pub use occurrence::{
    Foot, Gait, MotionSegment, MotionStepReport, SoundLayerKind, SoundOccurrence,
    SoundOccurrenceKind, Stance, StepAccumulator, StepAccumulatorConfig, WorldSoundEvent,
    motion_step_from_ground_segments,
};
pub use spsc::{
    CommandConsumer, CommandProducer, SampleRingConsumer, SampleRingProducer, command_ring,
    sample_ring,
};

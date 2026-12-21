//! Real-time audio presentation, spatial DSP, authoritative acoustic propagation,
//! AI hearing, captions, and listener recovery for **RG Engine**.
//!
//! Directly implements `docs/systems/03-audio.md` and `docs/logic/03-audio.md`.
//!
//! Cleanly split across the authority/presentation boundary:
//! - **Authority-side (headless, zero audio device):** [`occurrence`], [`hearing`].
//! - **Presentation-side (real-time safe, zero alloc in callback):** [`spsc`], [`dsp`],
//!   [`mixer`], [`bank`], [`engine`], [`backend`], [`synth`].
//!
//! *Authored by Gemini. Zero external dependencies beyond `rg-contracts`.*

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
    AudioOutputBackend, HeadlessAudioBackend, OfflineRenderBackend, RealTimePullBridge,
};
pub use bank::{
    decode_wav, encode_wav_pcm16, resample_sinc, AudioClip, BankError, ShuffleBag,
    SoundBankRegistry, StreamingAudioSource,
};
pub use dsp::{
    BinauralPanner, BiquadLowPass, DiffuseReverb, EarlyReflections, EqualPowerPanner,
    OnePoleSmoother, PeakLimiter, ReverbPreset,
};
pub use engine::{AudioEngine, AudioEngineConfig, CaptionQueue, SoundPlaySpec};
pub use hearing::{
    HearingConfig, HearingStimulus, HearingStimulusClass, PortalGraph, PropagationResult,
    SoundPropagationEngine,
};
pub use mixer::{
    AudioBus, AudioCommand, AudioMixer, AudioMixerConfig, CueLedger, ListenerTransform,
    SampleClockAnchor, VoiceClass, VoicePlayRequest,
};
pub use occurrence::{
    Foot, SoundLayerKind, SoundOccurrence, SoundOccurrenceKind, StepAccumulator,
    StepAccumulatorConfig, WorldSoundEvent,
};
pub use spsc::{CommandConsumer, CommandProducer, SampleRingConsumer, SampleRingProducer};

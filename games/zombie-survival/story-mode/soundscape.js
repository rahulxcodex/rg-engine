import { effects } from './recordings.js';
import { routeEffect } from './effect-events.js';
import { approvedTake, recordingUrl, voicePlayer } from './voice-p06.js';

export function soundUrl(name) {
  const step = /^(asphalt|gravel|soil|mud|wood|metal|water|glass|tile)-(\d)$/.exec(name);
  const id = step ? 'step_' + step[1] + '_' + (Number(step[2]) + 1) : name;
  return effects.has(id) || id === 'cane_tap_wood' || id === 'cane_tap_tile'
    ? recordingUrl(id)
    : './pkg/' + name + '.wav';
}

// Phase 08 + P1 — Audio and immersion soundscape (items 104–113 + P1 channel/trace finishing).
// Playback strictly follows simulation events. Browser audio policy, device errors, or muting
// can never delay a tick, suppress subtitles, or alter gameplay state hashes.

export const AUDIO_BUSES = Object.freeze(['speech', 'action', 'ambience', 'score', 'ui']);

export const DEFAULT_MIX = Object.freeze({
  targetLufs: -18,
  truePeakCeilingDbTp: -1,
  speechGainDb: 0,
  actionGainDb: -3,
  ambienceGainDb: -12,
  scoreGainDb: -9,
  uiGainDb: -6,
  duckDb: -6.5,
  reducedDynamicRange: false,
});

// Distinct delivery channel filter chains while keeping dry source masters untouched.
export const CHANNEL_PROFILES = Object.freeze({
  dry: Object.freeze({ id: 'dry', highpassHz: 20, lowpassHz: 20000, presenceDb: 0, drive: 0 }),
  telephone: Object.freeze({ id: 'telephone', highpassHz: 320, lowpassHz: 3400, presenceDb: 3.5, drive: 0.14 }),
  radio: Object.freeze({ id: 'radio', highpassHz: 240, lowpassHz: 4200, presenceDb: 2.5, drive: 0.22 }),
  pa: Object.freeze({ id: 'pa', highpassHz: 420, lowpassHz: 3100, presenceDb: 5.0, drive: 0.30 }),
});

export function getChannelProfile(channel = 'dry') {
  return CHANNEL_PROFILES[channel] ?? CHANNEL_PROFILES.dry;
}

export const REVERB_ZONES = Object.freeze({
  exterior: Object.freeze({ id: 'exterior_valley', rt60S: 0.35, wetSend: 0.14 }),
  clinicWard: Object.freeze({ id: 'clinic_ward', rt60S: 0.95, wetSend: 0.38 }),
  stairwell: Object.freeze({ id: 'stairwell', rt60S: 1.6, wetSend: 0.55 }),
});

export const INFECTED_VOCAL_PALETTES = Object.freeze({
  walker: 'inf_walker',
  runner: 'inf_runner',
  breaker: 'inf_breaker',
  brute: 'inf_brute',
  wader: 'inf_wader',
  listener: 'inf_listener',
  sleeper: 'inf_sleeper',
  clinger: 'inf_clinger',
  bell_carrier: 'inf_bell_carrier',
  shadow: 'inf_shadow',
});

export function dbToGain(db) {
  return Math.pow(10, db / 20);
}

/** Spatializes a source against listener pose (+X east, +Z north; renderer Z negated). */
export function spatializeSource(listenerPos, listenerForward, sourcePos, refDist = 1, rolloff = 1) {
  const fl = Math.hypot(listenerForward.x, listenerForward.z) || 1;
  const fx = listenerForward.x / fl;
  const fz = listenerForward.z / fl;
  const rx = fz;
  const rz = -fx;
  const dx = sourcePos.x - listenerPos.x;
  const dy = (sourcePos.y ?? 0) - (listenerPos.y ?? 0);
  const dz = sourcePos.z - listenerPos.z;
  const dist = Math.max(refDist, Math.hypot(dx, dy, dz));
  const hLen = Math.hypot(dx, dz) || 1;
  const pan = Math.max(-1, Math.min(1, (dx / hLen) * rx + (dz / hLen) * rz));
  const gain = refDist / (refDist + rolloff * (dist - refDist));
  const attenDb = 20 * Math.log10(Math.max(1e-6, gain));
  return { pan, gain, attenDb };
}

/** Portal occlusion: closed door attenuates >= 6 dB relative to open fixture. */
export function computeOcclusion(solidWalls = 0, closedDoors = 0) {
  const attenuationDb = -(solidWalls * 12 + closedDoors * 8);
  let lowpassHz = 20000;
  if (solidWalls > 0) lowpassHz = Math.max(350, 1100 / solidWalls);
  else if (closedDoors > 0) lowpassHz = 1800;
  return { attenuationDb, lowpassHz };
}

/** Smoothly crossfades reverb zones at portals. */
export function blendReverbZone(a, b, blend = 0) {
  const t = Math.max(0, Math.min(1, blend));
  return {
    id: t < 0.5 ? a.id : b.id,
    rt60S: a.rt60S + (b.rt60S - a.rt60S) * t,
    wetSend: a.wetSend + (b.wetSend - a.wetSend) * t,
  };
}

/** Effective bus gain in dB after dialogue ducking, reduced-range preset, Choir silence, and limiter ceiling. */
export function effectiveBusDb(bus, speechActive = false, mix = DEFAULT_MIX, choirSilence = false) {
  if (choirSilence && (bus === 'score' || bus === 'ambience')) return -96;
  const baseMap = {
    speech: mix.speechGainDb,
    action: mix.actionGainDb,
    ambience: mix.ambienceGainDb,
    score: mix.scoreGainDb,
    ui: mix.uiGainDb,
  };
  const base = baseMap[bus] ?? 0;
  const duck = speechActive && (bus === 'ambience' || bus === 'score') ? mix.duckDb : 0;
  const raw = base + duck;
  const shaped = mix.reducedDynamicRange ? raw * 0.55 : raw;
  return Math.min(mix.truePeakCeilingDbTp, shaped);
}

/** Bar-quantized adaptive score scheduler. */
export function createAdaptiveScore(bpm = 96, beatsPerBar = 4) {
  const barTicks = Math.max(1, Math.round((60 / Math.max(40, bpm)) * Math.max(1, beatsPerBar) * 60));
  return {
    current: 'exploration',
    pending: null,
    bpm,
    beatsPerBar,
    barTicks,
    transitions: 0,
    request(next) {
      if (next !== this.current) this.pending = next;
    },
    step(tick) {
      if (!this.pending || tick % this.barTicks !== 0) return false;
      this.current = this.pending;
      this.pending = null;
      this.transitions += 1;
      return true;
    },
  };
}

/** Attaches Telephone / Radio / PA processing nodes before destination bus while keeping source dry. */
function buildChannelChain(ctx, channel, destBus) {
  const profile = getChannelProfile(channel);
  if (profile.id === 'dry' || typeof ctx.createBiquadFilter !== 'function') return destBus;
  const hp = ctx.createBiquadFilter();
  hp.type = 'highpass';
  hp.frequency.value = profile.highpassHz;
  const lp = ctx.createBiquadFilter();
  lp.type = 'lowpass';
  lp.frequency.value = profile.lowpassHz;
  const peak = ctx.createBiquadFilter();
  peak.type = 'peaking';
  peak.frequency.value = 1600;
  peak.Q.value = 1.4;
  peak.gain.value = profile.presenceDb;
  hp.connect(lp);
  lp.connect(peak);
  peak.connect(destBus);
  return hp;
}

/** Main browser soundscape API (backward compatible with play/toggle). */
export function soundscape(options = {}) {
  const traceLog = [];
  const maxTraceEntries = options.maxTraceEntries ?? 512;
  function recordTrace(entry) {
    if (traceLog.length >= maxTraceEntries) traceLog.shift();
    traceLog.push(entry);
  }

  const voice = voicePlayer(undefined, (url, bus, channel = 'dry') => {
    const sample = new globalThis.Audio(url);
    // Keep plain media playback for suspended contexts and local file origins.
    if (globalThis.location?.protocol !== 'file:' && ensureGraph()?.state === 'running') {
      const target = buildChannelChain(ctx, channel, buses[bus]);
      ctx.createMediaElementSource(sample).connect(target);
    } else {
      sample.volume = Math.min(1, dbToGain(effectiveBusDb(bus, false, mix, choirSilence)));
    }
    return sample;
  });
  const sounds = new Map();
  const mix = { ...DEFAULT_MIX, ...(options.mix ?? {}) };
  let muted = false;
  let choirSilence = false;
  let ambience = null;
  let speechActive = false;
  let lastVoice;
  function traceVoice(cue, reason) {
    const take = cue && approvedTake(cue);
    const taps = take?.id === 'vo_m22d_lev_1268_1' && cue.cursor >= 150;
    const id = taps ? 'ana_pipe' : take?.id ?? null;
    if (lastVoice && (!cue || lastVoice.take !== id || lastVoice.cueId !== cue.id ||
        lastVoice.cursor > cue.cursor || lastVoice.branch !== (cue.branch ?? null))) {
      if (lastVoice.stopReason === 'playing')
        recordTrace({ ...lastVoice, stopReason: cue ? 'transition' : reason });
      lastVoice = null;
    }
    if (!cue) return;
    // Keep the bounded QA log useful over long readbacks, even at 120 fps.
    if (lastVoice?.stopReason === reason) {
      lastVoice.cursor = cue.cursor;
      return;
    }
    lastVoice = {
      cueId: cue.id ?? null, take: id, speaker: taps ? 'Ana' : take?.speaker ?? cue.speaker ?? null,
      event: 'voice', branch: cue.branch ?? null, cursor: cue.cursor ?? 0,
      stopReason: reason, channel: cue.channel ?? 'dry', bus: taps ? 'action' : 'speech',
    };
    recordTrace({ ...lastVoice });
  }
  let reverbZone = REVERB_ZONES.exterior;
  let underwater = false, cold = false, cough = false;
  let lastExertion = 'rest';
  let lastExertionTick = -1000;
  const score = createAdaptiveScore(options.bpm ?? 96, options.beatsPerBar ?? 4);

  // Lazily build Web Audio 5-bus mixer + limiter when running in a browser.
  let ctx = null;
  let buses = null;
  let limiter = null;
  function ensureGraph() {
    if (ctx || typeof globalThis.AudioContext !== 'function') return ctx;
    try {
      ctx = new globalThis.AudioContext();
      limiter = ctx.createDynamicsCompressor();
      limiter.threshold.value = mix.truePeakCeilingDbTp;
      limiter.knee.value = 3;
      limiter.ratio.value = 12;
      limiter.attack.value = 0.002;
      limiter.release.value = 0.08;
      limiter.connect(ctx.destination);
      buses = {};
      for (const name of AUDIO_BUSES) {
        const g = ctx.createGain();
        g.gain.value = dbToGain(effectiveBusDb(name, speechActive, mix, choirSilence));
        g.connect(limiter);
        buses[name] = g;
      }
    } catch {
      ctx = null;
    }
    return ctx;
  }

  function updateBusGains() {
    if (!buses || !ctx) return;
    const now = ctx.currentTime;
    for (const name of AUDIO_BUSES) {
      const target = muted ? 0 : dbToGain(effectiveBusDb(name, speechActive, mix, choirSilence));
      buses[name].gain.setTargetAtTime(target, now, 0.04);
    }
  }

  function play(name, volume = 0.45, bus = 'action', meta = {}) {
    if (choirSilence && (bus === 'score' || bus === 'ambience')) {
      recordTrace({ cueId: name, take: null, speaker: null, event: meta.event ?? 'play', branch: meta.branch ?? null, cursor: meta.cursor ?? 0, stopReason: 'choir_silence', channel: meta.channel ?? 'dry', bus });
      return;
    }
    if (muted || typeof globalThis.Audio !== 'function') {
      recordTrace({ cueId: name, take: null, speaker: null, event: meta.event ?? 'play', branch: meta.branch ?? null, cursor: meta.cursor ?? 0, stopReason: muted ? 'muted' : 'no_audio_device', channel: meta.channel ?? 'dry', bus });
      return;
    }
    try {
      if (!sounds.has(name)) sounds.set(name, new globalThis.Audio(soundUrl(name)));
      const sample = sounds.get(name);
      const busGain = dbToGain(effectiveBusDb(bus, speechActive, mix, choirSilence));
      sample.volume = Math.max(0, Math.min(1, volume * busGain));
      sample.currentTime = 0;
      sample.play().catch(() => {});
      recordTrace({ cueId: name, take: soundUrl(name), speaker: null, event: meta.event ?? 'play', branch: meta.branch ?? null, cursor: meta.cursor ?? 0, stopReason: 'started', channel: meta.channel ?? 'dry', bus });
    } catch {
      // Subtitles and simulation remain independent of device errors.
      recordTrace({ cueId: name, take: null, speaker: null, event: meta.event ?? 'play', branch: meta.branch ?? null, cursor: meta.cursor ?? 0, stopReason: 'device_error', channel: meta.channel ?? 'dry', bus });
    }
  }

  function stop(name, reason = 'stopped') {
    const sample = sounds.get(name);
    if (sample) sample.pause();
    recordTrace({ cueId: name, take: null, speaker: null, event: 'stop', branch: null, cursor: 0, stopReason: reason, channel: 'dry', bus: 'action' });
  }

  return {
    play,
    playEvent(id, volume = 0.45, meta = {}) {
      const route = routeEffect(id);
      const bus = meta.bus ?? route?.bus ?? 'action';
      const event = meta.event ?? route?.event ?? 'effect';
      play(id, volume, bus, { ...meta, event });
      const sample = sounds.get(id);
      if (sample && route?.loop) sample.loop = true;
      return route;
    },
    stop,
    ambience(name) {
      if (choirSilence) {
        if (ambience) sounds.get(ambience)?.pause();
        ambience = null;
        recordTrace({ cueId: name, take: null, speaker: null, event: 'ambience', branch: null, cursor: 0, stopReason: 'choir_silence', channel: 'dry', bus: 'ambience' });
        return;
      }
      if (muted || typeof globalThis.Audio !== 'function' ||
          globalThis.navigator?.userActivation?.hasBeenActive === false) return;
      if (ambience === name) return;
      if (ambience) sounds.get(ambience)?.pause();
      ambience = name;
      if (name) {
        play(name, 0.55, 'ambience', { event: 'ambience_crossfade' });
        const s = sounds.get(name);
        if (s) s.loop = true;
      }
    },
    voice(cue, stopReason = 'interrupted') {
      let speaking = false;
      let reason = stopReason;
      try {
        if (cue?.silent) reason = 'silent_hud';
        else if (typeof globalThis.Audio !== 'function') reason = 'no_audio_device';
        else {
          speaking = voice(muted ? null : cue);
          if (muted) reason = 'muted';
          else if (cue) reason = speaking ? 'playing' : approvedTake(cue) ? 'ended' : 'silent';
        }
      } catch {
        reason = 'device_error';
      }
      traceVoice(cue, reason);
      if (speaking === speechActive) return;
      speechActive = speaking;
      if (ambience && sounds.get(ambience)) {
        sounds.get(ambience).volume = Math.min(1, 0.55 * dbToGain(effectiveBusDb('ambience', speaking, mix, choirSilence)));
      }
      updateBusGains();
    },
    toggle() {
      muted = !muted;
      ambience = null;
      if (muted) {
        voice(null);
        traceVoice(null, 'muted');
      }
      if (muted) for (const sample of sounds.values()) sample.pause();
      recordTrace({ cueId: 'toggle_mute', take: null, speaker: null, event: 'mute', branch: null, cursor: 0, stopReason: muted ? 'muted' : 'unmuted', channel: 'dry', bus: 'ui' });
      updateBusGains();
      return muted;
    },
    isMuted() {
      return muted;
    },
    setChoirSilence(enabled) {
      choirSilence = Boolean(enabled);
      if (choirSilence && ambience) {
        sounds.get(ambience)?.pause();
        ambience = null;
      }
      updateBusGains();
      return choirSilence;
    },
    isChoirSilence() {
      return choirSilence;
    },
    getAudioTrace() {
      return [...traceLog];
    },
    clearAudioTrace() {
      traceLog.length = 0;
      lastVoice = null;
    },
    setSpeechActive(active) {
      speechActive = Boolean(active);
      ensureGraph();
      updateBusGains();
    },
    setReducedDynamicRange(enabled) {
      mix.reducedDynamicRange = Boolean(enabled);
      updateBusGains();
    },
    setReverbZone(zone) {
      reverbZone = zone;
      return reverbZone;
    },
    getReverbZone() {
      return reverbZone;
    },
    score,
    updateExposure({ submerged = false, exposed = false, coughing = false }) {
      if (underwater !== submerged) play(submerged ? 'dive' : 'surface');
      underwater = submerged;
      if (!underwater && exposed && !cold) play('cold');
      if (!underwater && coughing && !cough) play('cough');
      cold = !underwater && exposed;
      cough = !underwater && coughing;
    },
    updateExertion(tick, nextState) {
      if (tick < lastExertionTick) {
        lastExertion = 'rest';
        lastExertionTick = -1000;
      }
      if (nextState === lastExertion) return null;
      if (nextState !== 'rest' && tick - lastExertionTick < 18) return null;
      lastExertion = nextState;
      lastExertionTick = tick;
      if (nextState === 'rest') return null;
      const cue =
        nextState === 'injured'
          ? 'pain_breath'
          : nextState === 'exhausted'
            ? 'breath_exhausted'
            : 'breath_brisk';
      play(cue, 0.3, 'action');
      return cue;
    },
  };
}

// Hush affects footfalls only. Respiratory cues use the normal action mix.
export function updateLev(audio, tick, state) {
  const { speed, exhausted, hurt, submerged } = state;
  const exertion = submerged ? 'rest' : hurt ? 'injured' : exhausted ? 'exhausted'
    : speed > 0 ? 'brisk' : 'rest';
  audio.updateExertion(tick, exertion);
  audio.updateExposure(state);
  return state.hush > 0 ? 0 : speed > 3 ? 18 : state.crouched ? 3 : 7;
}

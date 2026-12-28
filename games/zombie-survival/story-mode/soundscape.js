import { voicePlayer } from './voice-p06.js';
// Playback follows simulation events. Browser audio policy cannot delay a turn.
export function soundscape() {
  const voice = voicePlayer();
  const sounds = new Map();
  let muted = false;
  function play(name, volume = 0.45) {
    if (muted) return;
    if (!sounds.has(name)) sounds.set(name, new Audio('./pkg/' + name + '.wav'));
    const sample = sounds.get(name);
    sample.volume = volume;
    sample.currentTime = 0;
    sample.play().catch(() => {});
  }
  return {
    play,
    voice: cue => voice(muted ? null : cue),
    toggle() {
      muted = !muted;
      if (muted) for (const sample of sounds.values()) sample.pause();
      return muted;
    },
  };
}

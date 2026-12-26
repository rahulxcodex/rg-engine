// Playback follows simulation events. Browser audio policy cannot delay a turn.
export function soundscape() {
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
    toggle() {
      muted = !muted;
      if (muted) for (const sample of sounds.values()) sample.pause();
      return muted;
    },
  };
}

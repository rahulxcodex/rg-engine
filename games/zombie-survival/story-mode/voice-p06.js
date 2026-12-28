// One approved mix per exact subtitle variant. Each speaker has a separate
// mouth track keyed by roster ID. Keep recordings out until cleared for use.
const takes = [];
export function approvedTake(cue, bank = takes) {
  return (
    cue &&
    bank.find(
      (t) =>
        t.id === cue.id &&
        t.text === cue.text &&
        t.approval &&
        Number.isFinite(t.durationMs) &&
        t.durationMs > 0,
    )
  );
}

export function voicePlayer(bank = takes, load = (url) => new Audio(url)) {
  let playing, sample;
  return (cue) => {
    const take = approvedTake(cue, bank);
    if (!take || take !== playing) {
      sample?.pause();
      sample = take ? load(take.url) : undefined;
      playing = take;
    }
    if (!sample) return;
    const seconds = cue.cursor / 60;
    if (seconds >= take.durationMs / 1000) {
      sample.pause();
      return;
    }
    if (Math.abs(sample.currentTime - seconds) > 0.06) sample.currentTime = seconds;
    if (sample.paused && !sample.ended) sample.play().catch(() => {});
  };
}

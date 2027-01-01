import { voices } from './recordings.js';

export const recordingUrl = id => './assets/audio/second-bell/staging/' + id + '.ogg';
const normalize = text => text.trim().replace(/^“|”$/g, '').replace(/[’‘]/g, "'").replace(/\s+/g, ' ');
const index = new Map();
const mouths = { Inez: 'CAST_Inez_Tal', Deni: 'CAST_Deni_Vale', 'Ladder man': 'WITNESS_Ladder' };
for (const [id, speaker, text, end, envelope] of voices) {
  const key = speaker + ' · ' + normalize(text);
  const tracks = {};
  if (envelope) tracks[mouths[speaker]] = [...envelope].flatMap((level, i) =>
    level === '0' ? [] : [{ start: i * 40, end: i * 40 + 40, open: Number(level) / 9 }]);
  if (!index.has(key)) index.set(key, { id, tracks, durationMs: end + 180, url: recordingUrl(id) });
}

// Match the performed words and cast together. Never infer a branch from a beat.
export function spokenLines(text) {
  return text.split(/\n|\s+\/\s+(?=[^/\n]{1,40} · )/).map(line => {
    const [label, words] = line.split(' · ');
    const speaker = label.replace(/^(?:PA|Tape), /, '').split(',')[0].trim();
    const take = words && index.get(speaker + ' · ' + normalize(words));
    return { text: line, take };
  });
}

export function approvedTake(cue, bank) {
  if (!cue) return;
  if (bank) return bank.find(t => t.id === cue.id && t.text === cue.text &&
    t.approval && Number.isFinite(t.durationMs) && t.durationMs > 0);
  if (!cue.text) return;
  const lines = spokenLines(cue.text);
  return lines.length === 1 ? lines[0].take : undefined;
}

export function voicePlayer(bank, load = url => new Audio(url)) {
  let playing, sample, pending = false;
  return cue => {
    const take = approvedTake(cue, bank);
    if (take !== playing) {
      sample?.pause();
      sample = take ? load(take.url) : undefined;
      playing = take;
      pending = false;
    }
    if (!sample) return false;
    const seconds = cue.cursor / 60;
    if (seconds >= take.durationMs / 1000) {
      sample.pause();
      return false;
    }
    if (Math.abs(sample.currentTime - seconds) > 0.18) sample.currentTime = seconds;
    if (sample.paused && !sample.ended && !pending && !sample.error) {
      pending = true;
      const current = sample;
      sample.play().catch(() => {}).finally(() => {
        if (sample === current) pending = false;
      });
    }
    return true;
  };
}

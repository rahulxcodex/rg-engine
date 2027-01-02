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
  const variants = index.get(key) ?? [];
  variants.push({ id, speaker, tracks, durationMs: end + 180, url: recordingUrl(id) });
  index.set(key, variants);
}

// Match the performed words and cast together. Never infer a branch from a beat.
export function spokenLines(text, takeId) {
  return text.split(/\n|\s+\/\s+(?=[^/\n]{1,40} · )/).map(line => {
    const [label, ...parts] = line.split(' · ');
    const words = parts.join(' · ');
    const speaker = label.replace(/^(?:PA|Tape), /, '').split(',')[0].trim();
    const variants = index.get(speaker + ' · ' + normalize(words));
    const take = takeId ? variants?.find(v => v.id === takeId) : variants?.length === 1 ? variants[0] : undefined;
    return { text: line, take };
  });
}

export function approvedTake(cue, bank) {
  if (!cue) return;
  if (bank) return bank.find(t => t.id === cue.id && t.text === cue.text &&
    t.approval && Number.isFinite(t.durationMs) && t.durationMs > 0);
  if (!cue.text) return;
  const lines = spokenLines(cue.text, cue.takeId);
  return lines.length === 1 ? lines[0].take : undefined;
}

// The public line has a four-second caption window. Use its saved cursor
// for Ana's reply so stopping, skipping or loading never leaves a timer behind.
const taps = { url: recordingUrl('ana_pipe'), durationMs: 1450, bus: 'action' };
const tapStart = 150;

export function voicePlayer(bank, load = url => new Audio(url)) {
  let playing, sample, channel, lastCursor, pending = false;
  return cue => {
    let take = approvedTake(cue, bank);
    let offset = 0;
    if (take?.id === 'vo_m22d_lev_1268_1' && cue.cursor >= tapStart) {
      take = taps;
      offset = tapStart;
    }
    const restart = cue && cue.cursor < lastCursor;
    lastCursor = cue?.cursor;
    if (take !== playing || restart || channel !== cue?.channel) {
      channel = cue?.channel;
      sample?.pause();
      playing = undefined;
      sample = undefined;
      sample = take ? load(take.url, take.bus ?? 'speech', channel) : undefined;
      playing = take;
      pending = false;
    }
    if (!sample) return false;
    const seconds = (cue.cursor - offset) / 60;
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

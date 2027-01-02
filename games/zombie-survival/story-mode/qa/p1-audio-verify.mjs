// Strict P1 Pillar 4 audio verifier:
// - 1,461/1,461 take accounting (voices + effects + alt music)
// - 0 dialogue LUFS violations (-18 LUFS +/- 2 LU) and 0 true-peak violations (<= -1.0 dBTP)
// - M22 tape pair exact 6.000 s splice delta
// - Distinct Telephone / Radio / PA channel filter profiles (dry original preserved)
// - Choir final silence guard, mute/stop cleanliness, cue trace log, device-error independence
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  CHANNEL_PROFILES,
  effectiveBusDb,
  getChannelProfile,
  soundscape,
} from '../soundscape.js';

const recon = JSON.parse(readFileSync(new URL('../data/p1_audio_reconciliation.json', import.meta.url), 'utf8'));

// 1. Full 1,461-take accounting.
assert.equal(recon.total_takes, 1461);
assert.equal(recon.accounted_total, 1461);
assert.equal(recon.voice_count, 838);
assert.equal(recon.effect_count, 616);
assert.equal(recon.music_count, 7);

// 2. Zero LUFS and true-peak violations across all 838 voice takes.
assert.equal(recon.manifest_lufs_violations.length, 0, `LUFS violations: ${recon.manifest_lufs_violations.join(', ')}`);
assert.equal(recon.manifest_peak_violations.length, 0, `Peak violations: ${recon.manifest_peak_violations.join(', ')}`);
assert.equal(recon.ffmpeg_samples_lufs_ok, recon.ffmpeg_speaker_samples.length);
assert.equal(recon.ffmpeg_samples_peak_ok, recon.ffmpeg_speaker_samples.length);

// 3. M22 tape pair exact 6.000 s splice delta and target levels.
assert.equal(recon.m22_pair.delta_ok, true, `M22 delta=${recon.m22_pair.delta_s}`);
assert.equal(recon.m22_pair.loudness_ok, true);
assert.equal(recon.m22_pair.peak_ok, true);

// 4. Distinct Telephone / Radio / PA filter chains (dry preserved).
assert.equal(getChannelProfile('dry').highpassHz, 20);
assert.equal(getChannelProfile('dry').lowpassHz, 20000);
assert.ok(CHANNEL_PROFILES.telephone.highpassHz >= 300 && CHANNEL_PROFILES.telephone.lowpassHz <= 3600);
assert.ok(CHANNEL_PROFILES.radio.highpassHz >= 200 && CHANNEL_PROFILES.radio.lowpassHz <= 4500);
assert.ok(CHANNEL_PROFILES.pa.highpassHz >= 380 && CHANNEL_PROFILES.pa.lowpassHz <= 3500);

// 5. Choir final silence suppresses score & ambience bleed cleanly.
assert.equal(effectiveBusDb('score', false, undefined, true), -96);
assert.equal(effectiveBusDb('ambience', false, undefined, true), -96);
assert.ok(effectiveBusDb('speech', false, undefined, true) > -10);

// 6. Cue trace logger, mute behavior, Choir silence, and device-error independence.
const prevAudio = globalThis.Audio;
try {
  globalThis.Audio = function BrokenAudio() {
    throw new Error('simulated audio device failure');
  };
  const audio = soundscape();
  // Must never throw when audio hardware fails!
  audio.play('tap', 0.4, 'action', { event: 'cup_tap', branch: 'THE_LIST' });
  assert.equal(audio.getAudioTrace().at(-1).stopReason, 'device_error');
  audio.setChoirSilence(true);
  assert.equal(audio.isChoirSilence(), true);
  audio.ambience('amb_dam_crest');
  assert.equal(audio.getAudioTrace().at(-1).stopReason, 'choir_silence');
  assert.equal(audio.toggle(), true);
  assert.equal(audio.isMuted(), true);
} finally {
  globalThis.Audio = prevAudio;
}

console.log('P1 AUDIO VERIFY PASS:', JSON.stringify({
  totalTakes: `${recon.accounted_total}/${recon.total_takes}`,
  counts: recon.classification_counts,
  lufsViolations: recon.manifest_lufs_violations.length,
  peakViolations: recon.manifest_peak_violations.length,
  m22DeltaS: recon.m22_pair.delta_s,
  m22Full: `${recon.m22_pair.full_lufs} LUFS / ${recon.m22_pair.full_tp_dbtp} dBTP`,
  m22Cut: `${recon.m22_pair.cut_lufs} LUFS / ${recon.m22_pair.cut_tp_dbtp} dBTP`,
  ffmpegSamples: `${recon.ffmpeg_samples_lufs_ok}/${recon.ffmpeg_speaker_samples.length}`,
  channels: Object.keys(CHANNEL_PROFILES),
  unmatchedLabelsClassified: recon.unmatched_field_labels.length,
}));

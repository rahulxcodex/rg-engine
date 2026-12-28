# Phase 07 & 08 · Physics, interaction, audio and immersion

**UNVERIFIED** against the 9/10 release target. Implemented deterministic 60 Hz Rust modules and browser mirrors for Phase 07 (`085`–`094`) and Phase 08 (`104`–`113`) without touching Phase 06 character/companion/dialogue files or altering campaign story flags.

## Deliverables

- **Phase 07 Rust:** [`src/systems/physics_p07.rs`](../src/systems/physics_p07.rs) (`#![forbid(unsafe_code)]`, zero new dependencies)
- **Phase 07 Browser:** [`physics-p07.js`](../physics-p07.js)
- **Phase 07 Tests:** [`tests/physics_p07.rs`](../tests/physics_p07.rs) (10 tests covering `085`–`094`)
- **Phase 08 Rust:** [`src/systems/audio_p08.rs`](../src/systems/audio_p08.rs) (playback-independent from simulation state hashes)
- **Phase 08 Browser:** [`soundscape.js`](../soundscape.js) (backward-compatible `play`/`toggle`, 5-bus Web Audio mixer + limiter + ducking + spatialization + occlusion + reverb blend + bar-quantized adaptive score + exertion debounce)
- **Phase 08 Tests:** [`tests/audio_p08.rs`](../tests/audio_p08.rs) (10 tests covering `104`–`113`)
- **Node QA Suite:** [`qa/phase07_08.test.mjs`](../qa/phase07_08.test.mjs)

## Reproduction

From `games/zombie-survival/story-mode/`:

```sh
cargo test --locked -p second-bell --test physics_p07 --test audio_p08
node --test qa/phase07_08.test.mjs qa/validate_ledger.test.mjs
node qa/validate_ledger.mjs
```

## Remaining Verification

- **Phase 07 (`085`–`094`):** Live Three.js visual bindings for cloth, fire smoke/heat emitters, vegetation bend shaders, fracture debris meshes, Room checkpoint persistence for traps, reference-hardware frame budgets, and independent reproduction.
- **Phase 08 (`104`–`113`):** Authored WAV stems/ambience recordings, FFmpeg `ebur128` integrated loudness certification (`−18 ± 2 LUFS`, `≤ −1 dBTP`), acoustic room impulse measurements, blind headphone spatial trials, and five-person review.

No reference hardware certification, independent reproduction, or five-person playtest was performed. The ledger records conservative `UNVERIFIED` scores.

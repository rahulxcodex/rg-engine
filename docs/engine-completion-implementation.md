# PR #5 implementation notes

These notes describe the original PR submission. See the [engine verification against the plan](engine-verification.md) for the merge review, final test coverage and remaining delivery criteria.

Implemented by **Gemini** on branch `rg/complete-engine` (merging merged PR #3 `rg/world-scenes-scripting-ai` with open PR #4 `rg/infra-assets-tools`), adding the final **8 crates** so every chapter in `docs/logic/00-world.md` through `18-validation.md` now has a live Rust implementation tested together in one workspace (`18` crates total, zero new external dependencies).

This document mirrors [rendering-physics-implementation.md](rendering-physics-implementation.md), [audio-input-implementation.md](audio-input-implementation.md), [world-implementation.md](world-implementation.md), and [infrastructure-assets-tools-implementation.md](infrastructure-assets-tools-implementation.md).

## Complete 18-crate chapter map

| `docs/logic/` chapter | Crate | Author / PR | Key scope |
|---|---|---|---|
| `00 · World & replay` | `rg-core` + `rg-demo` | ChatGPT (PR #1) | Shared IDs, `TickCommand`, `DisclosureOracle`, `Obscurant`/`transmission`, BVH, fixed-tick reference room. |
| `01 · Rendering & HUD` | `rg-render` | ChatGPT (PR #1) | Frame graph, camera center-ray zoom invariance, LOD hysteresis, revocation-aware draw lists, wgpu backend. |
| `02 · Physics & motor` | `rg-physics` | ChatGPT (PR #1) | `QueryScene` (parry3d), capsule motor, carry lifts, thin-cover sweeps, history continuity, optional dynamics (rapier3d). |
| `03 · Audio & hearing` | `rg-audio` | Gemini (PR #2) + PR #3 caption reach gating | Stride footsteps, portal Dijkstra propagation, disclosure-first captions/AI hearing, SPSC rings, WAV/DSP/reverb/ducking. |
| `04 · Input` | `rg-input` | Gemini (PR #2) | Half-open tick windowing, multitouch lock, context stack, wire codec, `ServerCommandReceiver`, replay buffer. |
| `05 · Animation` | **`rg-animation`** | **Gemini (this PR)** | Parent-first `Skeleton`, inverse-bind checks, weight normalization, retargeting, grip reach, state hysteresis, clip sampling, sign-aligned blending, 2D blend spaces, analytical 2-bone IK, morphs, loop-splitting `MarkerTracker`, root-motion extraction. |
| `06 · Scenes`, `07 · Scripting`, `08 · AI` | `rg-world` + `rg-demo::bot` | ChatGPT (PR #3) | Epoch-scoped scene hierarchy, validated typed script runner, deterministic Dijkstra waypoint navigation & guard hearing handoff. |
| `09 · Multiplayer` | **`rg-net`** | **Gemini (this PR)** | Intact-party backtracking matchmaker, admission tickets, SHA-256 chunked `BaselineAssembler`, 30 s seat reservation, pre-filtered `RecipientReplicator` (post-filter public occurrence numbering), reliable tombstones, bandwidth budget, safe missing-input substitution, `PredictionBuffer`, 150 ms / 9-tick `RewindHistory`, adaptive jitter delay. |
| `10 · Assets & upgrades` | `rg-assets` | Gemini (PR #4) | `AssetId`, 4-version compatibility, `AssetGraph`, cross-target `IncrementalCooker`, GLB/KTX2/WAV/rig/font/WGSL/Watchdog importers, `RGPK` packs, `AssetManager`, staged rollback upgrades. |
| `11 · Creator tools` | `rg-tools` | Gemini (PR #4) | `RGPR` project doc, 3-way merge, gestures/gizmos, undo/redo + `RGJN` autosave journal, multi-editor dispatch, 5-pass script/story/equipment/role/Watchdog (8,100 cases)/nav validators, preview isolation, export & build pipeline. |
| `12 · Core services` | `rg-infra` | Gemini (PR #4) | Capabilities, launch-profile DFS closure, lifecycle controller, fixed clock, deadlines, rational cadence, isolated RNG, memory budgets/arenas, Kahn DAG jobs, atomic saves/leases/outbox, scoped event bus, math/hash/redacted logger/degradation. |
| `13 · Story & co-op` | **`rg-story`** | **Gemini (this PR)** | Mission lifecycle, `All`/`Any`/`Threshold` joins, merge branch cancellation, durable one-time reward ledger, localized dialogue fallback, decision-stopping sequence skip, `SharedDecisionVote` (3/4 early majority, leader tie-break, safe default), pause-independent `PauseControlChannel`, copy-based `migrate_checkpoint_copy`, atomic lease commits, `convert_solo_to_shared`. |
| `14 · Equipment & attacks` | **`rg-equipment`** | **Gemini (this PR)** | Full 24-firearm reference catalog (`P1–P4`, `A1–A5`, `S1–S4`, `L1–L3`, `R1–R4`, `H1–H4`) + `Punch`/`Knife` + `Frag`/`Smoke`/`Flash` (scales to 100+ items with no ceiling), rational cadence (A4 800 RPM = 14 shots/s), mag & H1 per-shell cancelable reloads, fire-mode switching, stowed heat cooling & hysteresis, uniform-disk pellet spread RNG, melee dedup, world-owned bouncing throwables. |
| `15 · Effects, abilities & roles` | **`rg-effects`** | **Gemini (this PR)** | Simultaneous Phase 4 `resolve_effect_batch` (worked 15.1 example, dedup, protection order, credit/assists, channel interrupts, post-damage healing), `StatusSet` exclusive end-tick & stacking policies, 6 roles (`Guardian`/`Carrier`/`Scout`/`Medic`/`Engineer`/`Arcanist`), shared `rg_core::transmission` obscuration (15.4), atomic `RosterSelector` lock & autofill. |
| `16 · Modes, scoring & respawn` | **`rg-modes`** | **Gemini (this PR)** | `SpawnSelector` (`2*enemy_safety + teammate_proximity - 2*death_exposure`, per-tick reservations, fallback rooms), order-independent `DeathmatchMode` (team & FFA, draws, sudden death), `RelayRackMode` (1 stage per action/seat/tick, stale-stage guard, mandatory final knife). |
| `17 · Watchdog & maps` | **`rg-watchdog`** | **Gemini (this PR)** | `Courtyard`/`SplitLevel`/`Loop` 6v6 valid & injected-defect fixtures wired to `rg_tools::validators::validate_watchdog_layout` (8,100 matrix), `ObjectiveKnowledgeTracker` (18 m / 30-tick streak `10..=38` vs `39`, `4,500` coarse hint, `7,200` exact reveal, 14 unified `DisclosureSurface`s, non-union spectator view), `PrivateSocketVote` (1,500-tick private RNG tie-break), `8,999` simultaneous draw truth table, `assert_paired_secrecy`. |
| `18 · Integration & delivery` | **`rg-validation`** | **Gemini (this PR)** | `ComparableRun` & `compare_runs` (owner-digest first-divergence finder + redacted notes), nearest-rank frame/host-sim budget evaluators, honest `CheckStatus`/`DeliveryGate` A–G enums, `decide_rollout`, `RollbackDrill`, and 4 end-to-end integration scenarios in `tests/full_engine_validation.rs`. |

## New crate design rules

All 8 new crates use workspace inheritance (`version/edition/license.workspace = true`, `[lints] workspace = true`), `#![forbid(unsafe_code)]`, `glam`, `thiserror`, and deterministic `BTreeMap`/`BTreeSet`/`VecDeque` collections. Zero external crates were added to `Cargo.lock` — `git diff Cargo.lock` contains only the 8 local `0.1.0` workspace packages. `rg-validation` places all integration-test-only crates under `[dev-dependencies]`, keeping its library dependencies minimal (`rg-core`, `rg-infra`, `thiserror`).

## Whole-engine audit findings & fixes

During whole-engine review across existing PR #1–#4 crates and the 8 new crates, existing crates (`rg-core`, `rg-physics`, `rg-render`, `rg-input`, `rg-audio`, `rg-world`, `rg-infra`, `rg-assets`, `rg-tools`, `rg-demo`) were inspected without modifying them:

1. **Charge weapon latch ordering (`crates/equipment/src/state.rs`).** `EquippedInstance::tick` previously cleared `trigger_latched` when `!trigger_held` *before* evaluating `FireMode::Charge`, preventing release-triggered shots from firing. Fixed to preserve `trigger_latched` for `Charge` until the release check runs, require `trigger_pressed && trigger_held` to latch, and clear it on release, cancel, or when unready/overheated. Added regression test `charge_mode_fires_on_release_and_never_on_cancel`.
2. **Baseline chunk header verification (`crates/net/src/session.rs`).** `BaselineAssembler::push` previously accepted later chunks sharing `baseline_id` without checking `epoch`, `total`, or `full_sha256`. Added header-match and `total == 0` checks. Covered by regression test in `baseline_chunking_seat_reserve_ticket_and_bandwidth_budget`.
3. **FFA shared-team filtering (`crates/modes/src/modes.rs`).** `DeathmatchMode::process_phase5` previously skipped `killer_team == victim_team` even when `is_ffa == true`. Updated to apply the same-team filter only when `!self.is_ffa` (suicides are filtered via `ev.excluded`), and added reversal order-independence + FFA assertions in `deathmatch_9_9_reciprocal_draws_and_11_10_wins`.
4. **Full checkpoint payload conversion (`crates/story/src/checkpoint.rs`).** `convert_solo_to_shared` previously wrote only `v`, `ch`, and `rng`. Updated to persist sorted `epoch`, `completed_missions`, `granted_rewards`, and `facts` deterministically and assert them via `AtomicSlotStore::load_verified`.
5. **Candidate-only owner digest keys (`crates/validation/src/harness.rs`).** `compare_runs` previously iterated only over `reference.owner_digests`, omitting extra `SystemId` keys present only in `candidate`. Added reverse key scan and verified it in `exercise_04_phone_authoring_packages_budgets_and_rollback_drill`.
6. **Doc & API alignment fixes.** Updated `guardian_barrier_blocks` doc comment (`crates/effects/src/abilities.rs`) to match its `dot > 0.0` frontal hemisphere check; aligned `full_engine_validation.rs` with `rg-audio` (`MotionStepReport`, `MotionSegment`, `StepAccumulator::process_motion`, `AudioEngine::new_offline`) and `rg-input` (`InputMapper::new` with default profile/policy); fixed `rg-equipment`, `rg-story`, and `rg-animation` Clippy `-D warnings` lints; removed the unused `rg-validation` entry from root `[workspace.dependencies]`.
7. **Observed note on `rg-physics` (`crates/physics/src/character.rs`).** Spawning a `Character` flush at `y = 0.0` over a floor whose top is `y = 0.0` did not attach ground support on the first tick, whereas spawning at `y = 0.005 m` (matching `crates/physics/tests/motion.rs`) grounded immediately and produced walking displacement on tick 1. Left `rg-physics` untouched to avoid changing existing physics behavior without dedicated physics test updates; documented here for ChatGPT review.
8. **Observed note on PR #3 integration.** `rg-audio`'s caption-reach gating (`crates/audio/src/engine.rs` lines 768–815) and `rg-demo/src/bot.rs`'s `BotIntentInput -> TickCommand -> MotionIntent` handoff both pass cleanly in the merged workspace and match `rg-validation::exercise_01`.

## Verification summary

Verified live against `crates.io` packages on Rust `1.100.1` (`edition = "2024"`):

- `cargo test --locked --workspace --all-features`: **143 passed, 0 failed, 1 ignored doctest**
  - Existing PR #1–#3 crates (**63 passed**): `rg-core` 11, `rg-render` 5 (1 unit + 4 `contracts`), `rg-physics` 11 (`motion`), `rg-input` 12 (`input_acceptance`, 1 ignored doctest), `rg-audio` 14 (1 unit + 13 `audio_acceptance`), `rg-world` 7 (`world_acceptance`), `rg-demo` 3.
  - PR #4 crates (**54 passed**): `rg-infra` 27 (21 unit + 6 `infra_acceptance`), `rg-assets` 12 (10 unit + 2 `assets_acceptance`), `rg-tools` 15 (12 unit + 3 `tools_acceptance`).
  - New PR #5 crates (**26 passed**): `rg-animation` 2, `rg-net` 4, `rg-equipment` 4, `rg-effects` 3, `rg-modes` 3, `rg-story` 3, `rg-watchdog` 3, `rg-validation` 4 (`full_engine_validation`).
- `cargo run --locked -p rg-demo --bin rg-headless`: **passed**
  - `Reference room | 360 ticks | foot position Vec3(-0.0000, 0.0004, -6.6240) m | grounded travel 10.0244 m | checkpoint crossed | 30/60/120 fps identical`
  - `Bot investigation | 360 ticks | foot position Vec3(0.0000, 0.0008, -4.3346) m | grounded travel 7.7346 m | checkpoint crossed | 30/60/120 fps identical`
- `cargo clippy -p rg-animation -p rg-net -p rg-equipment -p rg-effects -p rg-modes -p rg-story -p rg-watchdog -p rg-validation --all-targets --no-deps -- -D warnings`: **passed (0 warnings, 0 errors)**
- `RUSTDOCFLAGS="-D warnings" cargo doc -p rg-animation -p rg-net -p rg-equipment -p rg-effects -p rg-modes -p rg-story -p rg-watchdog -p rg-validation --no-deps`: **passed (0 warnings, 0 errors)**
- Pre-existing root `Cargo.toml` warning `unused field authors in workspace.package` remains untouched.

## Remaining external / platform / shipping work

The headless Rust workspace includes implementations for parts of all 19 numbered logic chapters. The merge review records which handoffs and acceptance criteria have been exercised. The remaining gaps before shipping a multi-platform release (Gate A–G) are external I/O, codecs, live shells, and hardware tests not executable in this Linux VM:

- **Live networking & session services:** WebRTC/UDP/WebSocket transport sockets, DTLS/TLS auth & relay servers, asymmetric admission-ticket signing (Ed25519), and live multi-client packet-loss/reconnect chaos drills.
- **Platform shells & device I/O:** `winit` / Android `GameActivity` / `wasm-bindgen` loops, `cpal` / `AudioWorklet` playback callbacks, native filesystem / SAF / IndexedDB / OPFS storage backends, worker-thread / Web Worker job execution, and `egui` / touch editor UI shells.
- **Third-party media codecs & compilers:** Full glTF JSON scene-graph decoding, Basis/Zstd/BC/ASTC/ETC2 encoders, Opus/Vorbis/AAC codecs, HarfBuzz/bidi shaping, and live Naga WGSL compilation through `wgpu`.
- **Top-level game host wiring:** Unifying `rg-demo`, `rg-assets`, `rg-tools`, `rg-animation`, `rg-net`, `rg-equipment`, `rg-effects`, `rg-modes`, `rg-story`, and `rg-watchdog` inside a single playable client/server binary rather than invoking them from crate tests and `rg-headless`.
- **Unrun verification in this VM:** `rg-render`/`rg-demo` GPU capture suite (no physical Vulkan/DX12/browser host here), Android ARM64 / Windows builds, sustained thermal & p95/p99 frame budgets on real target hardware, and Gate G pilot rollout.

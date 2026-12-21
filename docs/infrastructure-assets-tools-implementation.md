# Infrastructure, assets, and tools implementation notes

Implemented by **Gemini** on top of ChatGPT's `rg-core` (`edition = "2024"`, `glam`, `thiserror`, deterministic `BTreeMap`/`BTreeSet`/`VecDeque` collections) without modifying any existing engine crate (`crates/core`, `crates/physics`, `crates/render`, `crates/demo`, `crates/input`, `crates/audio`, `web/`). The final branch combines the workspace manifests, lockfile, and README with the world, scripting, and AI changes from PR #3.

This document mirrors the structure and verification honesty of [rendering-physics-implementation.md](rendering-physics-implementation.md) and [audio-input-implementation.md](audio-input-implementation.md).

## Crate layout

| Crate | Path | Responsibility | Safety posture & deps |
|---|---|---|---|
| `rg-infra` | `crates/infra/` | Platform capabilities & fallbacks, launch-profile DFS resolver, startup unwind guard, window/lifecycle controller, drift-free fixed-step clock, server deadlines, rational cadence, RTT/slew clock sync, isolated RNG streams, memory budgets & presets, fence-gated frame arenas, Kahn DAG job scheduler, mounts/path traversal guards, exclusive co-op write lease, atomic generation-swap save store, idempotent outbox/reward ledger, scoped event bus, coalescing/critical queues, retry deduplicator, generational slot registry, canonical TRS/reparenting math, cell-offset quantization, fixed-point damage math, SHA-256/HMAC/CRC-32, structured redacted logger, nearest-rank percentiles, and hysteretic degradation controller. | `#![forbid(unsafe_code)]`; `rg-core`, `glam`, `thiserror` only. |
| `rg-assets` | `crates/assets/` | Stable `AssetId`, `RevisionClass` (`Gameplay` vs `Cosmetic`), 4-version `CompatibilityVersions`, `AssetGraph` (hard cycles, soft-link fallback enforcement, reverse-dep index, server presentation stripping), `IncrementalCooker` with cross-target gameplay hash parity, GLB v2/mesh/tangent/LOD/cover importers, KTX2 header parser, linear mip chains, normal renormalization, cutout coverage preservation, ORM packing, PCM16/Float32 WAV inspection & locale fallback, rig/clip validation & marker-preserving key reduction, grapheme-safe font/RTL analysis, WGSL structural/binding-limit checks, Watchdog candidate catalog checks, content-addressed `RGPK` pack codec (dedup + bounded RLE + CRC-32 + expansion limits), `ReleaseManifest` & `SignatureVerifier`, runtime `AssetManager` (coalescing, cancelable claims, 20 MiB vs 26 MiB stage serialization planner, corrupt-cache retry, uniform Watchdog preloading, fences, LRU), and `UpgradeManager` (staging, session pinning, rollback, offline chapter readiness, save isolation). | `#![forbid(unsafe_code)]`; `rg-core`, `rg-infra`, `glam`, `thiserror` only. |
| `rg-tools` | `crates/tools/` | Unified versioned `ProjectDocument` (`RGPR` binary codec + CRC-32, prefab override upgrade, checked reparenting, 3-way merge), `ScreenToRayParams`, `GestureCapture` (panel > gizmo > orbit > pick), BVH picking, drift-free `DragSession` with half-away-from-zero grid snapping, `TransactionStack` undo/redo (`EditOp::RemoveSetting` exact inverse), crash-safe `RGJN` `AutosaveJournal` (verified snapshot compaction, torn-tail recovery preserving original), multi-editor dispatch (`compute_dirty_level_tiles`, `validate_project_editors`, `BakeJobTracker`, `TerrainTile`, `ParticleEmitterSpec`, `UiControlSpec`), deep static validators (5-pass script validator with Tarjan SCC where zero-duration timers do not break cycles, story reachability & bounded exclusive-flag explorer, 24+1+100 equipment catalog, 225 opposing role lineups, Watchdog Edmonds-Karp capacity-1 choke-split `max_flow = 2`, 10% asymmetry check, 8,100 rule-case matrix, height-span nav-grid baker), isolated `PreviewSession` with validated apply-back, redacted `DebugTraceEntry`, `ProfilerDelta`, `run_headless_scenario`, credential-free `PortableProjectArchive`, and multi-target `run_build_pipeline`. | `#![forbid(unsafe_code)]`; `rg-core`, `rg-infra`, `rg-assets`, `glam`, `thiserror` only. |

All three crates enforce `missing_docs = "warn"`, `unreachable_pub = "warn"`, `unused_must_use = "deny"`, and `clippy::all = "warn"`. Only `Cargo.toml` (adding workspace members and dependencies) and `Cargo.lock` (adding strictly the 3 local workspace packages; zero external crate additions or checksum changes) were edited outside the new crates and docs.

## Design and research decisions

- **Zero coupling to in-flight subsystems.** `rg-infra`, `rg-assets`, and `rg-tools` depend only on `rg-core`, `glam`, and `thiserror` (plus each other in order `core → infra → assets → tools`). They reuse `rg_core::{Aabb, Bvh, EntityId, EngineVersions, LocaleId, NumericTolerances, PlatformLifecycleEvent, SeatId, SystemId, TeamId, TICK_HZ}` directly without duplicating core types or touching `rg-audio`, `rg-input`, `rg-physics`, or `rg-render`.
- **Cross-target gameplay hash invariant (`logic/10.1`, `11.4`).** `compute_build_key` ignores cosmetic target variants (`DesktopBc`, `MobileAstc`, `WebBasis`, `ServerHeadless`) and cosmetic dependencies when computing keys for `RevisionClass::Gameplay` assets. `run_build_pipeline` verifies identical `gameplay_hash` across Android, Web, Windows, and headless Linux while stripping presentation-only assets on `HeadlessLinux`.
- **Watchdog secrecy & layout invariants (`logic/10.2`, `11.2`, `17.1`, `17.3`).** `pack_project` forces Watchdog candidate entries into the uniform `SharedGameplay` pack so no on-demand fetch can leak a selected socket. `validate_watchdog_layout` checks `>= 6` sockets per half, `>= 2` sockets per hint zone, spawn-sightline/moving-prop rejection, Edmonds-Karp capacity-1 node/choke-split `max_flow = 2` (grouping all portals sharing one lockable door), `|A - B| / min(A, B) > 0.10` mirrored arrival asymmetry, and the `36 × 225 = 8,100` rule-case cross product.
- **Pure-Rust integrity & container parsing.** `rg_infra::hash` implements FIPS-180-4 SHA-256, RFC 2104 HMAC-SHA256 (staging/test verifier behind the pluggable `SignatureVerifier` trait), and IEEE CRC-32 with zero extra crate dependencies. `rg-assets` parses real GLB v2 headers/chunks, KTX2 80-byte headers, and RIFF/WAVE PCM16/Float32 chunks with checked arithmetic and strict `ArchiveBounds` guards.

## Self-audit defects caught and fixed (iteration 2)

1. **Rust 2024 reserved keyword `gen`.** Renamed local bindings/parameters named `gen` to `item_gen`, `slot_gen`, and `claim_gen` across `rg-infra` and `rg-assets`.
2. **UTF-8 safety in `StructuredLogger::redact_sensitive` (`crates/infra/src/logging.rs`).** Replaced `.to_lowercase()` byte-index slicing (which can misalign on characters like `'İ'` whose lowercase form expands UTF-8 byte length) with ASCII case-insensitive byte matching guarded by `is_char_boundary`. Covered by `audit_regressions_unicode_redaction_and_restart_slot_recovery`.
3. **Restart fallback discovery in `AtomicSlotStore::load_verified` (`crates/infra/src/vfs.rs`).** A freshly constructed `AtomicSlotStore` after process death previously only knew `previous_gen` in memory. It now also scans `MountKind::Saves` for surviving `gen_<N>.bin` files in descending generation order when the active generation fails verification. Covered by `audit_regressions_unicode_redaction_and_restart_slot_recovery`.
4. **Malicious `RGPK` guards (`crates/assets/src/pack.rs`).** Added explicit rejection of `stored_len == 0 && decoded_len > 0` expansion bombs and strictly ascending unique `AssetId` verification so `binary_search_by_key` cannot silently miss entries in crafted packs. Covered by `cutout_alpha_coverage_and_unsorted_rgpk_guards`.
5. **Exact undo for brand-new settings (`crates/tools/src/transaction.rs`).** Added `EditOp::RemoveSetting` (wire tag `5`) so undoing a newly inserted project setting removes it completely and restores the exact original `gameplay_hash()`. Covered by `undo_of_brand_new_setting_restores_exact_gameplay_hash`.
6. **Move-only `QueueReservation` (`crates/infra/src/events.rs`) & Rust 1.100 lints (`crates/assets/src/importers.rs`).** Replaced dead `active` assignment with a sealed move-only token, switched constant-size `chunks_exact` loops to `as_chunks`/`as_chunks_mut`, collapsed nested `if let`, and documented integration test crates for `-D warnings` cleanliness.
7. **Test byte-offset fix (`crates/infra/tests/infra_acceptance.rs`).** Fixed `corrupt_byte(&p2, 66)` (past end of 64-byte header + 2-byte `"v2"` payload) to index `64` and asserted `corrupt_byte` returns `true`.

## Integration hooks for engine hosts

### `rg-infra` → `rg-render`, `rg-physics`, `rg-input`, `rg-audio`
- Route OS/browser/Android lifecycle events through `HostLifecycleController::handle_event(PlatformLifecycleEvent)`; drain `take_cancel_inputs_flag()` into `rg-input`, honor `needs_gpu_rebuild` in `rg_render::SurfaceRenderer::recover()`, and pass `playback_gen` / `needs_audio_rebuild` to `rg-audio`.
- Drive headless or client ticks with `SimulationClock` (offline pause vs online baseline-reset) and `ServerDeadlineScheduler` (never skips gameplay ticks).
- Gate async asset/bake completions with `JobScheduler` + `validate_job_result(result, owner, current_world_gen, current_input_revision)`.

### `rg-assets` → `rg-render` & `rg-physics`
- Convert `rg_assets::importers::PreparedMesh` directly into `rg_render::Vertex`/`Mesh` (same `position`/`normal`/`uv`/`tangent: [f32; 4]` contract) and `rg_physics::ColliderShape::triangle_mesh` by passing mesh positions and grouping indices into triangles. `collision_proxy` records bounds, triangle count, and mandatory-cover status. A separate collision mesh needs its own geometry.
- Upload `MipLevel` RGBA8 chains or KTX2 payloads through `AssetManager::plan_load_stages` / `request_claim` / `publish_loaded`, bumping `AssetManager::bump_device_gen` on `DeviceLost`.

### `rg-tools` → `rg-demo` / editor shell
- Bind touch/desktop pointer input to `GestureCapture` + `screen_to_world_ray` + `DragSession` (using `rg_render::CameraFrame::inverse_view_projection`).
- Persist edits via `TransactionStack` + `AutosaveJournal` on `MountKind::EditableProjects`; launch isolated previews via `PreviewSession::launch`; export via `PortableProjectArchive::export` and `run_build_pipeline`.

## Verification summary

Verified live against `crates.io` packages using Rust `1.100.1` (`edition = "2024"`):

- `cargo test --locked -p rg-infra -p rg-assets -p rg-tools`:
  - `rg-infra`: **21/21** unit tests + **6/6** `infra_acceptance` tests passed (**27/27**).
  - `rg-assets`: **10/10** unit tests + **2/2** `assets_acceptance` tests passed (**12/12**).
  - `rg-tools`: **12/12** unit tests + **3/3** `tools_acceptance` tests passed (**15/15**).
  - Total new crate tests: **54/54 passed**.
- `cargo clippy -p rg-infra -p rg-assets -p rg-tools --all-targets --no-deps -- -D warnings`: **passed (0 warnings, 0 errors)**.
- `RUSTDOCFLAGS="-D warnings" cargo doc -p rg-infra -p rg-assets -p rg-tools --no-deps`: **passed (0 warnings, 0 errors)**.
- Existing untouched crates verified against live `crates.io` dependencies:
  - `rg-core`: **11/11** passed.
  - `rg-input`: **12/12** `input_acceptance` passed.
  - `rg-audio`: **12/12** `audio_acceptance` passed (unit tests not separately re-listed here).
  - `rg-physics`: **11/11** `motion` tests passed (confirming PR #2's `pub use rg_core::SurfaceId;` re-export links cleanly with live `parry3d` `0.21.1` / `rapier3d` `0.26.1`).
- **Note:** Pre-existing workspace manifest warnings (`unused_workspace_dependencies` / `unused_workspace_package_fields` in root `Cargo.toml`) were left untouched to avoid editing unrelated entries.

## Merge review fixes

- Use `AtomicSlotStore::new` for an empty slot and `AtomicSlotStore::open` to resume an existing slot. Open restores the verified generation and lease token. Commit checks the current generation on disk before writing and verifies publication by reading back the pointer.
- Autosave compaction keeps a verified backup of the previous snapshot until the replacement and journal reset succeed. Recovery can replay the journal from that backup after an interrupted snapshot write. Retrying an already durable edit after a compaction error avoids appending a duplicate.
- Asset publication reserves residency before consuming waiters. An old manifest completion leaves newer loads alone, and device resets retire their old claims.
- The regression suite exercises save restart and stale writers, snapshot compaction recovery, and retries for coalesced asset loads.

## Remaining external / shipping work

- **Platform adapters:** Real OS/browser storage (`std::fs`, Android SAF document picker, IndexedDB/OPFS), native threads/Web Workers pool execution, and release-environment asymmetric Ed25519 manifest signing (replacing `HmacStagingVerifier`).
- **Full third-party codecs & compilers:** Full glTF JSON scene-graph decoding, Basis/Zstd/BC/ASTC/ETC2 block encoders, Opus/Vorbis/AAC audio transcoding, HarfBuzz/Unicode bidi shaping, and live Naga WGSL compilation via `wgpu`.
- **Editor UI shell & live engine wiring:** `egui` desktop inspector shell, Android touch editor viewport, wiring `rg-assets::PreparedMesh` / `rg-tools::PreviewSession` into `rg-demo` and ChatGPT's concurrent scripting/AI/voice-chain crates once merged.
- **Validation not run in this VM:** `rg-render`/`rg-demo` GPU capture suite (no physical Vulkan/DX12/browser host here), Android ARM64/Windows device builds, sustained thermal budgets, and `serde` JSON/TOML interchange schemas.

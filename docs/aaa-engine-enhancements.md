# AAA-Class Engine Quality Enhancements

Authored by **Antigravity** on branch `rg/engine-quality-enhancements`.

## Goal & Constraints

This pass elevates `rg-engine` closer to production AAA engine standards (drawing proven designs from **Unreal Engine 5 / Chaos / Iris / GAS**, **Rockstar RAGE**, **Source 2**, **id Tech**, **Frostbite**, **Wwise**, and **GGPO / Valorant / Overwatch** networking) while strictly preserving:

- Every mechanic, invariant, wire format, and acceptance contract in `docs/logic/00-world.md` through `18-validation.md`.
- Zero new external dependencies (`Cargo.toml` and `Cargo.lock` remain untouched; `--locked` builds stay clean).
- Zero `unsafe` code (`#![forbid(unsafe_code)]` safety posture preserved).
- Identical deterministic headless replay outputs for both `Reference room` and `Bot investigation` across 30/60/120 fps.
- All public additions documented (`missing_docs = "warn"` / `RUSTDOCFLAGS="-D warnings"` clean).

---

## Research & Architecture Mapping

| Subsystem | Reference AAA Practices Adopted | Primary Target Crates |
|---|---|---|
| Spatial & Core Math | Flat linear SAH-binned BVH (12 bins, leaf capacity 4, iterative traversal, front-to-back slab raycast, bottom-up refit); `f64` fail-closed obscuration; SplitMix64 chunked digest | `rg-core` |
| Infrastructure | Slicing-by-8 CRC-32; zeroized HMAC key pads; single-pass UTF-8 log redaction; Quickselect percentile stats; O(1) server deadline math; aligned frame arena; transitive DAG cancel + work-stealing `ThreadPoolExecutor` + Chrome Trace profiler; native `FsStorageBackend` (temp + fsync + atomic rename); scoped event drop accounting & queue-bound reservations | `rg-infra` |
| Rendering & Post | Energy-conserving GGX + Karis/Lazarov split-sum env BRDF + Fdez-Agüera multiscattering + procedural hemisphere/sun-lobe IBL; normal-offset cascade shadows + 16-tap Vogel-disk PCF + smooth cascade fade; Stephen Hill fitted ACES; 2-ring soft-threshold tent bloom; Henyey-Greenstein smoke tint; anti-aliased optic bezel; early-Z opaque fragment entry points; transient alias planning; Hi-Z conservative occlusion pyramid | `rg-render` |
| Physics & Cloth | Ramp-assisted steep-wall climb guard (without capping upward jump velocity); XPBD cloth solver with pin masks, inverse mass, compliance, wind, and capsule collision; stationary sensor-pair skip + reverse-cast miss fix; `QueryScene::update_shape` refit + slab-pruned raycasts + binary-search `QueryHistory::at` | `rg-physics`, `rg-demo` |
| Animation & IK | Quintic C² inertialization; Motion Matching feature database; finite-guarded 2-bone IK + FABRIK; foot-lock tracker; critically damped spring dampers; dual-quaternion skinning palette; duplicate-joint weight merge; basis-rotated retargeting; planar root-motion extraction | `rg-animation` |
| Audio & Acoustics | Lookahead peak limiter scanning the entire delay window; smooth `BinauralPanner` ordering; Doppler ratio; bus compressor; 8×8 Householder FDN reverb; energy-domain portal transmission + grazing diffraction; `grant_revision`-scoped reverb contributor flushing; duplicate WAV `fmt `/`data` rejection | `rg-audio` |
| Input & Wire | Log-magnification zoom sensitivity; deadzone/anti-deadzone/S-curve/dual-zone `StickConfig`; One Euro filter; action buffering; lossless delta-compressed `WIRE_VERSION_V2` codec (zigzag LEB128 varints + XOR `held_mask` + CRC-32C trailer); non-replaceable trigger release events; `RollingReplayDigest` hash chain; RFC-1982 half-range ack guard; optional `WebGamepadDiffer` jitter epsilon | `rg-input` |
| World & AI | Script fuel guard; exponential-decay perception memory; NavMesh A* with partial-path fallback + Simple Stupid Funnel; utility scoring with hysteresis; Behavior Tree nodes; ORCA velocity avoidance; dirty-flag `TransformTree` with TRS scale, cofactor normal matrix, and cycle-checked `reparent_keep_world` | `rg-world` |
| Assets & Packaging | `RGPK` aliased-blob security validation + unique-decoded-bytes accounting; pinned-session rollback block; chord-error-bounded `reduce_clip_keys`; `ReleaseManifest::canonical_digest` length prefixes + sorted notices; indexed `BTreeSet` LRU + pending-fence leak fix + canceled-load accounting; glTF 2.0 4-byte chunk alignment, JSON-first, and duplicate-chunk rejection | `rg-assets` |
| Authoring Tools | Full-field 3-way merge with `(None, Some, Some)` conflict detection; sparse Dinic max-flow capped at 2; iterative Tarjan SCC & topological cost pass; clamped-rect `bake_nav_grid` + NaN-safe A* heuristic; genuine `validate_watchdog_layout_leave_one_out`; world-space BVH checkpoint-overlap check; `ray_aabb` NaN guard; secret value-content scanner (`AKIA`, `ghp_`, `-----BEGIN `, `password=`, `bearer `) | `rg-tools` |
| Networking | 64-bit `SequenceAckWindow`; EWMA SRTT / RFC 3550 jitter / Jacobson-Karels RTO; `VisualCorrectionSmoother`; cubic Hermite remote interpolation; `BitWriter`/`BitReader`; smallest-three 32-bit quaternion codec; post-disclosure Iris-style `ReplicationScheduler` (with departed-entity pruning); `LeakyBucketPacer`; matchmaker node cap + wait-age tie-break; constant-time `verify_admission_ticket_hmac`; bounded `BaselineAssembler`; `SeatReservationTable::expire_at` | `rg-net` |
| Equipment, Effects, Modes, Story, Watchdog | `begin_draw` ready-tick preservation & overheat burst reset; `BallisticProfile` / `ActiveProjectile` (drag, gravity, penetration, ricochet) + `predict_trajectory`; oriented `guardian_face_blocks` & NaN-safe `scout_scan_allows`; rolling `AssistTracker`; NaN-safe `StatusSet` + `AttributeAggregator` (`Base -> Add -> Mult -> Override`) + ref-counted `TagSet`; FFA `team_scores` fix + `RespawnQueue` + `ThreatFieldSpawnScorer`; two-phase exclusive-sibling `advance_phase5`; bounded checkpoint `fact_count` decode + co-op leader reassignment & pause recovery; Watchdog `ACTIVE_DURATION_TICKS` boundary fix, conflicting duplicate sight fail-closed guard, `WatchdogDisclosureOracle` implementing `rg_core::DisclosureOracle`, 14-surface consistency helper, and `run_watchdog_matrix_24300` | `rg-equipment`, `rg-effects`, `rg-modes`, `rg-story`, `rg-watchdog` |
| Validation & Gates | `compare_runs_detailed` (metadata/tolerance validation, sorted owner diffs); `NetworkImpairmentProfile` matrix; single-pass nearest-rank percentiles; two-proportion z-test `evaluate_canary_stats`; `GateEvidenceMatrix`; `plan_regional_capacity` | `rg-validation` |

---

## Crate-by-Crate Summary of Changes

### `crates/core`
- Added `Pose::inverse`, `Pose::mul`, and `WorldOrderKey`.
- Added `Aabb::surface_area` and `Aabb::ray_intersect_t` slab test.
- Replaced pointer-chasing `Box<Node<K>>` `Bvh<K>` with flat linear `Vec<BvhNode>` + 12-bin SAH builder (`BVH_LEAF_CAPACITY = 4`), iterative traversal, `len`, `is_empty`, `bounds`, `visit_with_bounds`, `frustum_query`, front-to-back `raycast_nearest`, and bottom-up `refit`.
- Upgraded `Obscurant::optical_depth` to `f64` chord math and fixed fail-open non-finite endpoint behavior (`f32::INFINITY` / `transmission == 0.0`).
- Added `ChunkedDigest64` (preserving existing FNV-1a `StateDigest` exact vectors).

### `crates/infra`
- `src/hash.rs`: Zeroized HMAC `key_block`, `ipad`, `opad` with `fill(0)`; compile-time slicing-by-8 IEEE `Crc32` hasher using `as_chunks::<8>()`.
- `src/logging.rs`: Single-pass UTF-8-safe `redact_sensitive` scanner, bounded rate map (512 keys), Quickselect `nearest_rank_percentile`, and single-pass `nearest_rank_percentiles`.
- `src/time.rs`: Preserved `last_raw_ns` on backward monotonic jump; O(1) `u128` `ServerDeadlineScheduler::poll`.
- `src/memory.rs`: `PoolState.limit_bytes: Option<u64>` (fixing 0-byte pool limits), `clear_pool_limit`, double-charge fix for `CriticalSaveReserve`, and aligned `FrameBumpArena`.
- `src/jobs.rs`: Cycle ID reporting in `validate_dag_kahn`, reduced cloning in `submit_batch`, canceled-dep rejection, guarded `complete()`, transitive `cancel()`, `reap_finished()`, Chrome Trace JSON `TraceProfiler`, and safe `std::thread` work-stealing `ThreadPoolExecutor`.
- `src/platform.rs`: Kept `surface.suspended = true` while `needs_gpu_rebuild`; `DeviceLost` clears pending inputs and bumps `capture_gen`.
- `src/math.rs`: Proper normal matrix `R * diag(1/s)`, relative residual tolerance in `decompose_trs_checked`, and `f64` `distance_sq_within`.
- `src/events.rs`: Added `EventBus::dropped_count`; bound `QueueReservation` to owning `CriticalQueue` via `queue_id` with `#[must_use]`.
- `src/vfs.rs`: Rejected ASCII control chars, trailing dots/spaces, and Windows reserved device names in `MountPath::new`; added default `append`/`sync`/`atomic_rename` to `StorageBackend`; implemented native `FsStorageBackend` (temp + `sync_all` + atomic rename, canonicalized root confinement, quotas) with unit test.

### `crates/render`
- `src/shaders/world.wgsl`: Fixed GGX highlight clamp, guarded tangent math (`material.surface.w > 0.5`), algebraic Schlick Fresnel, Karis/Lazarov `env_brdf_approx`, Fdez-Agüera multiscattering, procedural hemisphere/sun-lobe IBL, normal-offset cascade shadows + UV fallback + smooth fade + 16-tap Vogel-disk PCF, separated glass diffuse/Fresnel alpha, and exported early-Z `shadow_opaque` / `world_opaque` entry points.
- `src/shaders/post.wgsl`: Anti-aliased optic bezel, half-texel-aligned `center`, safe `srgb` and `world.w`/`origin_w`, Stephen Hill fitted ACES (`aces_hill`), 2-ring soft-threshold tent bloom, and Henyey-Greenstein smoke scattering tint (`smoke_count <= 16`).
- `src/lighting.rs`, `src/gpu.rs`: Aligned cluster ranking attenuation with shader falloff, disabled light compute on shadow batches, honored `settings.shadow_cascades`, and fixed non-sRGB HUD premultiplication.
- `src/frame_graph.rs`, `src/scene.rs`: Added `FormatKey` / `plan_transient_aliases` and conservative max-depth `HiZPyramid` (with invalidation hook and occlusion test).

### `crates/physics` & `crates/demo`
- `crates/physics/src/character.rs`: Prevented ramp-assisted upward climb on steep walls by clamping `result.residual.y <= remainder.y.max(0.0)` (preserving legitimate upward jumps).
- `crates/physics/src/cloth.rs`: Upgraded `CosmeticCloth` to XPBD with pin masks, inverse mass, compliance, wind, `ClothCapsule` collision, and single post-iteration world sweep.
- `crates/physics/src/sensors.rs`: Preserved `set_pose` continuous crossings for static colliders while skipping unchanged stationary pairs and fixing reverse-cast miss fallback (`map_or(entry, |rev| (1.0 - rev).max(entry))`).
- `crates/physics/src/query_scene.rs`: Added `update_shape` (refit instead of remove+insert), slab-pruned `raycast`, and binary-search `QueryHistory::at`.
- `crates/demo`: Replaced magic `blocks[14]` with serial `24` lookup; switched crouch/stand resize to `update_shape` + `set_pose`; added 3-attempt `DeviceLost` recovery retry loop in `rg-desktop.rs`.

### `crates/animation`
- `src/pose.rs`: Finite-positive weight filtering in `blend_weighted_poses`, quintic C² `Inertializer`, `MotionFeature`, and `MotionDatabase`.
- `src/ik.rs`: Non-finite `last_bend_normal` guard in 2-bone IK, `solve_fabrik`, `FootLockTracker`, `SpringDamper`, and `SpringDamperVec3`.
- `src/rig.rs`: `DualQuat` + `dual_quat_skin_palette`, duplicate joint merging in `truncate_and_normalize_weights`, and basis-rotated retargeting.
- `src/markers.rs`: `MarkerTracker::finish_action` and planar `extract_root_motion_delta`.

### `crates/audio`
- `src/dsp.rs`: Fixed `BinauralPanner` smoother order, fixed `PeakLimiter` full lookahead window scan, added `AttenuationCurve`, `doppler_ratio`, `BusCompressor`, and 8×8 Householder `FdnReverb`.
- `src/hearing.rs`: Added energy-domain `PortalGeometry` transmission and grazing diffraction (preserving `rg_core::PortalAcousticState::current_loss_db` linear-dB contract).
- `src/mixer.rs`: Scoped `ReverbContributor` flushing by `grant_revision` so revision-scoped revocations do not flush newer same-gen tails.
- `src/bank.rs`: Rejected duplicate `fmt ` and `data` chunks in `decode_wav`.

### `crates/input`
- `src/bindings.rs`: Log-magnification zoom sensitivity, `StickConfig`, `OneEuroFilter`, and `ActionBuffer`.
- `src/wire.rs`: Added lossless delta-compressed `WIRE_VERSION_V2` (`encode_input_bundle_v2` / `decode_input_bundle_v2`) with presence bitmask, zigzag LEB128 varints, XOR `held_mask`, CRC-32C trailer, `WireError::ChecksumMismatch`, overflow-safe varint decoding, and round-trip compression test (leaving `WIRE_VERSION = 1` unchanged).
- `src/device.rs`: Made trigger release values non-replaceable under queue overflow.
- `src/replay.rs`: Added hash-chained `RollingReplayDigest` and guarded `InputBuffer::acknowledge_up_to` against RFC-1982 half-range ambiguity (`0x8000_0000`).
- `src/adapter.rs`: Added optional `WebGamepadDiffer::with_axis_epsilon` jitter suppression (default exact `0.0` preserved).

### `crates/world`
- `src/script.rs`: Added `MAX_NODES_PER_ACTIVATION` fuel guard in `ScriptRunner::advance`.
- `src/ai.rs`: Fixed `Navigation::route` saturating add and `Guard::goal` backward-tick branch; added `PerceptionMemory`, `NavMesh` A* with partial-path fallback, `funnel_pull`, `UtilityScorer` (`UtilityGoalCandidate`, preserving `main`'s `UtilityCandidate`), `BtNode`, and `solve_orca_velocity`.
- `src/scene.rs`: Added dirty-flag `TransformTree` (`LocalTrs` with scale, `Mat4` + cofactor normal matrix caching, cycle-checked `reparent_keep_world`) with unit test.

### `crates/assets`
- `src/pack.rs`: Validated aliased `blob_offset` metadata and exact unique decoded bytes in `ContentPack::decode`; added `asset_ids` length prefix and sorted length-prefixed `notices` in `ReleaseManifest::canonical_digest`.
- `src/upgrade.rs`: Blocked rollback while `pinned_sessions` is non-empty.
- `src/importers.rs`: Fixed `reduce_clip_keys` chord error accumulation and non-finite/zero-length rotation rejection; enforced glTF 2.0 4-byte chunk alignment, JSON-first ordering, and duplicate-chunk rejection in `parse_glb` (and aligned `minimal_glb()` in `tests/assets_acceptance.rs`).
- `src/loader.rs`: Added `BTreeSet` indexed LRU ordering, fixed `pending_fence` retention for already-completed fences, and accounted for canceled in-flight loads on manifest switch and device loss.

### `crates/tools`
- `src/project.rs`: Expanded `merge_three_way` across object metadata/prefab fields and flagged conflicting `(None, Some, Some)` additions.
- `src/validators.rs`: Replaced dense matrix Edmonds-Karp with sparse Dinic capped at 2; rewrote `tarjan_scc` and `longest_cost` iteratively (verified with a 1,200-node chain); optimized `bake_nav_grid` with clamped obstacle spans; guarded NaN `max_link_speed_mps`; added `validate_watchdog_layout_leave_one_out`.
- `src/editors.rs`: Upgraded `validate_project_editors` to world-space AABBs via `world_matrix` and `rg_core::Bvh` broadphase.
- `src/gesture.rs`: Guarded `ray_aabb` against non-finite origin/direction.
- `src/export.rs`: Added value-content secret signature scanning (`AKIA`, `ghp_`, `-----BEGIN `, `password=`, `bearer `).

### `crates/net`, `crates/equipment`, `crates/effects`, `crates/modes`, `crates/story`, `crates/watchdog`, `crates/validation`
- `rg-net`: `SequenceAckWindow`, `NetTimingEstimator`, `VisualCorrectionSmoother`, cubic Hermite `interpolate_remote`, `BitWriter`/`BitReader`, smallest-three 32-bit quaternion pack/unpack, post-disclosure `ReplicationScheduler` (pruning departed entities & guarding NaN), `LeakyBucketPacer`, bounded matchmaker with wait-age tie-break, `verify_admission_ticket_hmac`, bounded `BaselineAssembler`, and `SeatReservationTable::expire_at`.
- `rg-equipment`: Preserved longer `Cycling` `ready_at_tick` in `begin_draw`, cleared `burst_remaining` on overheat, added `BallisticProfile`, `ActiveProjectile` (drag, gravity, penetration, ricochet), and `predict_trajectory`.
- `rg-effects`: Oriented `guardian_face_blocks`, NaN-safe `scout_scan_allows`, `AssistTracker`, NaN-safe `StatusSet`, `AttributeAggregator` (`Base -> Add -> Mult -> Override`), and ref-counted `TagSet`.
- `rg-modes`: NaN-safe `SpawnSelector::select`, `RespawnQueue`, `ThreatFieldSpawnScorer`, and FFA `team_scores` skip in `DeathmatchMode`.
- `rg-story`: Two-phase exclusive-sibling `advance_phase5` preventing double-completion/double-reward, bounded `fact_count` decode check, `SharedDecisionVote::set_leader`, and `PauseControlChannel::{recompute_resume, invalidate_and_reopen}`.
- `rg-watchdog`: Fixed `ACTIVE_DURATION_TICKS` boundary in `evaluate_round_outcome`, fail-closed conflicting duplicate sight sample guard, `verify_all_14_surfaces_consistent`, `WatchdogDisclosureOracle` implementing `rg_core::DisclosureOracle`, and `run_watchdog_matrix_24300` (3 × 36 × 225 = 24,300 cases).
- `rg-validation`: `compare_runs_detailed`, `NetworkImpairmentProfile` matrix, single-pass percentile budget evaluation, two-proportion z-test `evaluate_canary_stats`, `GateEvidenceMatrix`, and `plan_regional_capacity`.

---

## Verification

| Check | Result |
|---|---|
| `cargo test --locked --workspace --all-features` | Passed (`165` passed, `0` failed, `1` ignored doctest in `crates/input/src/lib.rs`) |
| `cargo run --locked -p rg-demo --bin rg-headless` | Identical to baseline: `Reference room` `Vec3(0.0000, 0.0014, -6.6239) m` / `10.0242 m`; `Bot investigation` `Vec3(0.0000, 0.0010, -4.3346) m` / `7.7346 m`; `30/60/120 fps identical` |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps` | Passed with zero warnings across all 18 crates |
| `cargo clippy --locked --workspace --all-targets` | Zero errors; cleaned all introduced clippy warnings (only pre-existing `Cargo.toml` unused `authors` manifest warning remains) |

*(Exact final run counts verified before PR creation; see PR description for final command outputs.)*

---

## Remaining Work (Outside This Dependency-Free Scope)

To preserve `--locked` builds without adding external crates or platform SDKs, the following remain future integration milestones:

1. **GPU Shader Pipeline Wiring & Runtime Validation**: `world.wgsl` and `post.wgsl` export early-Z `shadow_opaque` / `world_opaque` entry points, while `gpu.rs` still binds `shadow_fragment` / `world_fragment`. Headless GPU/Naga runtime validation against Vulkan/Metal/DX12/WebGPU drivers was not executed in this CPU-only VM.
2. **Compressed Media Codecs & Hardware Backends**: Opus/Vorbis/ASTC/BasisU encoding, `cpal`/`AudioWorklet`/`GameActivity`/`wasm-bindgen` audio/input/window host wiring, and real UDP/QUIC/WebRTC transports.
3. **Asymmetric Release Signing**: Production builds should swap `HmacStagingVerifier` for external HSM/Ed25519 signing.
4. **Further Optimizations**: Pure-Rust LZ4 compression for `RGPK`, QEM edge-collapse LOD generation, and full `RGJN` delta op compaction can be layered cleanly on top of the hardened formats introduced here.

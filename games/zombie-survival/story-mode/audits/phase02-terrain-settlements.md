# Phase 02 — Terrain and Settlements Audit & Delivery Report

- **Plan:** `Second-Bell-AAA-9-Quality-Plan.md` · Phase 02 (`016`–`030`)
- **Branch:** `feat/phase02-terrain-settlements` (branched from `main` at `39e8b6d`)
- **Scope:** Terrain, ground blends, grass, trees, forests, roads, exteriors, interiors, environmental storytelling, object density, destruction art, interactive environment, distant scenery, unified streaming, world persistence, QA collision overlay, and automated verification harness.
- **Parallel safety:** Kept Phase 01 lighting/post-processing/sky/fog untouched; isolated Phase 02 presentation code in `world-p02.js` and Phase 02 Rust state in `src/systems/world_p02.rs`.

---

## 1. Repository & Tooling Baseline

- Checked all markdown documentation across `games/zombie-survival/story-mode/`, `plan/`, `audits/`, `games/zombie-survival/docs/`, `blender/docs/`, and root/engine READMEs before editing.
- Installed missing tools in the VM: `git-lfs 3.4.1`, `wasm32-unknown-unknown` target, `wasm-bindgen 0.2.130`, `blender 4.0.2`, `python3-numpy`, and story-mode `npm ci` (`three 0.180.0`, `esbuild 0.25.12`).
- Pulled and header-verified (`glTF` magic) the 5 required LFS GLBs (`p5_inf01_walker.glb`, `art02_ar30_rigged.glb`, `p6_art10_west_road_hatchback.glb`, `p6_art20_utility_van.glb`, `p6_art20_service_pickup.glb`).
- Full `sh games/zombie-survival/story-mode/build.sh` succeeded: WASM compiled + bound, `pkg/valley-render.js` bundled (`625.9 kb`), Blender 4.0.2 exported 66-building `catalog.glb` + `inez.glb` / `deni.glb` / `worker.glb`, and `prepare_valley.py` staged all 15 web GLBs.

---

## 2. Files Added / Changed

### Rust (`second-bell`)
- **Added** [`src/systems/world_p02.rs`](../src/systems/world_p02.rs) — `BreakableMaterial`, `DestructionState`, `InteractableTag`, `WorldDelta`, `WorldDeltaLog` (backward-compatible persistent store with mm/mrad quantized deterministic FNV-1a `state_hash()`), `CellManifestEntry`, `build_cell_manifest()` (768 sectors at 250 m), and `max_cell_border_height_error_m()`.
- **Updated** [`src/systems/mod.rs`](../src/systems/mod.rs) — exported `world_p02`, added `#[serde(default)] pub world_deltas` to `ValleyWorldState`, and validated it on load.
- **Updated** [`src/systems/terrain.rs`](../src/systems/terrain.rs) — sculpted macro stepped spillway channel (`D3/H4 → L4`) and `E4` sump shaft cut into `elevation_at()` while preserving exact anchor datums (fine 5 m West Road dip remains single-owned in `valley.js`).
- **Updated** [`src/browser.rs`](../src/browser.rs) — included `world_deltas` in `travel_state()` and exposed `world_delta_apply`, `world_delta_use_once`, `world_delta_damage_surface`, `world_delta_hash`, and `world_cell_manifest`.
- **Added** [`tests/world_p02.rs`](../tests/world_p02.rs) — tests terrain stitching/drainage/anchor datums, 60 breakable transitions, one-shot/toggle interactables, invalid input rejection, streaming pin guards + 2-cell preload, 100-edit persistence round trip, and legacy save compatibility.

### Browser / Three.js
- **Added** [`world-p02.js`](../world-p02.js) — pure data builder `buildWorldP02Data()` + `attachWorldP02()` scene layer: 1,140 seeded instanced grass clumps with building/road exclusion, wind sway & 1.5 m player foot-contact bend; 253 grounded litter stones/leaves; 162 biome understory shrubs & 36 fallen timber logs; 25 storytelling & 50 m route-sector dressing props; 10 functional interior props in `I1`/`I01`; 6 destructible surface swap rigs (`glass`, `fence`, `furniture`); 360° dual karst horizon ridges (`340 m` / `415 m`) + 14 settlement proxy silhouettes inside `480 m` far plane; lazily built `?collision` QA wireframe overlay; shared material caching.
- **Updated** [`valley.js`](../valley.js) — smooth C1 cubic smoothstep for West Road dip and pad skirts; smooth IDW multi-pad blending (eliminates the 32 cm Voronoi cliff between `I1` and `I2`); 64 m spatial `siteBuckets` for fast `ground()`; shared crowned `roadHeight()` (6 m asphalt + 1 m shoulders); parameterized `onRoad(x, z, halfWidth)`; biome-clustered canopy groves (`mixed_I`, `pine_B`, `karst_E`); exposed `walls`, `elevation`, `roadHeight`, `roadDist`, `width`, `depth`; grounded driving camera on `roadHeight()`.
- **Updated** [`staging.js`](../staging.js) — excluded road lanes, shoulders, and `I2` pad from procedural West Road staging pine placement.
- **Updated** [`valley-render.js`](../valley-render.js) — explicit quad diagonal indices matching `valley.js` (`SW, SE, NW / NE, NW, SE`), slope/moisture/shoulder vertex color blending, 5-vertex crowned road cross-sections with shoulder tinting, `Map`-based `[i, j]` streaming keys (fixes negative index decode bug near map edges), 2-cell forward travel-direction preload, vehicle grounding on `roadHeight()`, and `attachWorldP02` integration.

### QA Harness & Evidence (`qa/`)
- `qa/fixtures.json` — versioned fixtures (`R1`–`R4`, `HORIZON`, `TRANSECTS`, routine seeds `11, 29, 47`, held-out seeds `9011, 9029, 9047`).
- `qa/validate_ledger.mjs` + `qa/validate_ledger.test.mjs` — schema/commit/evidence/threshold/blocker/score validator and unit tests (4/4 pass).
- `qa/validate_glbs.py` — GLB header/chunk/bufferView/material/scale/triangle validator (26/26 pass, 0 negative scales).
- `qa/phase02_verify.mjs` — automated verifier against live WASM host + `valley.js` + `world-p02.js` across all 6 seeds.
- `qa/phase02_replay.py` + `qa/phase02_replay.cjs` — Playwright Chromium camera replay + collision overlay + horizon sweeps + 3 round-trip streaming checks.
- `qa/ledger.json` — honest ledger for items `016`–`030` (validated by `validate_ledger.mjs`).
- `.gitignore` — added `/qa/results/` so raw screenshots stay outside git.

---

## 3. Real Bugs Caught & Fixed During Verification

1. **32 cm Voronoi pad discontinuity on West Road bypass (`(979.27, 979.27)` → `(979.68, 980.18)`):** Single-winner `bestR` pad leveling jumped from `I1.y` to `I2.y` across the bisector. Fixed with smooth IDW multi-pad blending; max unexplained road step dropped to **`0.00271 m`** (2.71 mm).
2. **1-ULP JSON round-trip hash drift in `WorldDeltaLog::state_hash()`:** Hashing raw `serde_json` bytes shifted on deserialize. Fixed by canonicalizing floats to integer millimetres/milliradians before FNV-1a hashing.
3. **Missing canopy layer on `t_mixed_I` forest transect (`canopy: 0`):** Added biome-clustered groves (`mixed_I`, `pine_B`, `karst_E`) with aligned trunk colliders; all **18/18** transects now pass across 6 seeds.
4. **Staging pines overlapping West Road asphalt/shoulders:** Excluded road lanes (`4.6 m`) and `I2` pad (`12 m`) in `staging.js`.
5. **`wr_stretcher_1` overlapping clinic road spur (`roadDist = 1.5 m`):** Moved to clinic south forecourt (`z = 951.8`, `roadDist = 3.8 m`), visually confirmed in `site_I1.png`.
6. **Negative tile-key modulo bug in `valley-render.js`:** Replaced integer modulo decoding with a `Map` storing `[i, j]` coordinates directly.
7. **Cold-start slowdown (`10,972 ms` > `valley.cjs` 10 s timeout):** Lazy-built QA collision overlay geometry only when `?collision` is enabled, cached prop materials, and added 64 m spatial `siteBuckets` to `ground()`. Cold load of **114.4 MB across 15 GLBs** dropped to **`8,447 ms`** on SwiftShader.

---

## 4. Verification Results

| Suite | Result | Key Metrics |
|---|---|---|
| `cargo fmt --all -- --check` | PASS | Clean |
| `cargo clippy --locked -p second-bell --all-targets -- -D warnings` | PASS | 0 code warnings (3 pre-existing Cargo manifest lint warnings) |
| `cargo test --locked -p second-bell --no-fail-fast` | PASS | **73 passed, 0 failed, 0 ignored** (incl. 3 new `world_p02` tests) |
| `node --test qa/validate_ledger.test.mjs` | PASS | 4 / 4 |
| `node --test encounter.test.mjs` | PASS | 4 / 4 |
| `sh build.sh` | PASS | WASM + `valley-render.js` (625.9 kb) + 66-building `catalog.glb` + 3 cast GLBs + 15 staged GLBs |
| `python3 qa/validate_glbs.py` | PASS | **26 / 26** valid GLBs, 0 negative scales |
| `node qa/phase02_verify.mjs` | PASS | All 6 seeds (`11,29,47,9011,9029,9047`): border `3.17e-7 m`, landmark `0 m`, litter `0 m`, grass `0 m` (`600` samples, `0` clinic floor), trunks `0 m`, transects `18/18`, road step `0.00271 m` (`73,362` samples), exteriors/interiors `85/85`, dressed sectors `19` (`0` blockers), breakables `0 m` opening err, interactables `0` dupes, persistence hash exact (`18ca027535685e50`) |
| `python3 qa/phase02_replay.py` | PASS | Live Chromium WebGL2, 0 page errors, `?collision` overlay active, 5 horizon points rendered, 3 round trips (`132` sites, `0` dupes, `0` missing floors) |
| `node clinic.cjs` | PASS | `Clinic checks passed` |
| `node valley.cjs` | PASS | `Valley walk passed` (within unmodified 10 s timeout) |
| `node opening.cjs` | PASS | Both normal & recovery routes (`20` stops, single `R01`, `hp: 100`, `mission: 3`, 0 errors) |
| `node qa/validate_ledger.mjs qa/ledger.json` | PASS | All 15 items (`016`–`030`) validated honestly |

---

## 5. Honest Remaining Requirements for Full 9.0/10 Release Certification

All automated geometry, simulation, rendering-integration, streaming, persistence, GLB-structure, and regression checks pass on this VM. Consistent with `Second-Bell-AAA-9-Quality-Plan.md`, items remain marked `UNVERIFIED` in `qa/ledger.json` rather than claiming unsupported 9/10 passes because the following cannot be produced by an automated agent on this Linux SwiftShader VM:

1. **Human blind review (Check 8 / Item `024`):** Five independent human reviewers must score environmental storytelling without dialogue, 20 m entrance readability, and visual/lighting views.
2. **Reference hardware benchmarks (Check 7):** Windows 11 RTX 3060 12 GB (High 1080p) and GTX 1660 Super 6 GB (Low 1080p) frame-time / 1% low / 2-hour soak measurements (SwiftShader software WebGL2 is excluded from performance certification).
3. **Second hardware family & native host (Check 10):** Repeat checks on a second GPU family and a native desktop game host.
4. **Art / Content follow-up:** Export bespoke authored interiors for the remaining 70 catalog homes (currently archetype-adapted), author final fractured destruction meshes replacing box stubs, run official Khronos `gltf-validator` CLI alongside `validate_glbs.py`, and confirm Blender 4.3.2 vs VM Blender 4.0.2 export parity.

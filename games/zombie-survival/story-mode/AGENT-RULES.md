# Second Bell — Agent Rules & Shared Interface Contract

This document governs all campaign phase agents (`phase1`, `phase2`, `phase3`, and later phases) and atlas owners (`A1`, `A2`, `A3`) working in `games/zombie-survival/story-mode/`.

> **Execution priority:** See [`BACKLOG-SEPARATION.md`](BACKLOG-SEPARATION.md) — implement every remaining software-solvable task before producing another audit report. Hardware certification and genuinely unavailable artistic/human resources are tracked separately and must not halt unrelated development.

---

## 1. Non-Negotiable Rules

1. **Source of truth:** `Second-Bell-Campaign.md` is the source of truth for story, missions, beats, objectives, choices, cast, enemies, bosses, and exact spoken dialogue. **Never invent or rewrite story or dialogue.** If anything is ambiguous or conflicts with code or CSVs (`Critical-path.csv`, `Side-stories.csv`), record it in [`QUESTIONS.md`](QUESTIONS.md) and pick the smallest reversible option.
2. **Strict ownership & isolation:**
   - Each campaign phase agent edits **only its own module, data directory, and test file**.
   - If a phase agent needs a change to any shared foundation file (`lib.rs`, `registry.rs`, `mission.rs`, `dialogue.rs`, `save.rs`, `contracts.rs`, `fixtures.rs`, `runner.rs`, `browser.rs`, `Cargo.toml`) or any atlas module (`A1`, `A2`, `A3`), **write it as a request in the pull request description — do not edit it directly.**
3. **60 Hz determinism:** Simulation is strictly deterministic at 60 Hz. Frame rate, rendering cadence, and audio playback/muting never decide gameplay outcomes.
4. **Code safety & quality:**
   - `#![forbid(unsafe_code)]` — no `unsafe` code anywhere.
   - No `unwrap()`, `expect()`, or `panic!()` on save data or content/JSON data.
   - No `#[allow(clippy::...)]` attributes to silence warnings.
   - No new Cargo dependencies without explicit justification in the PR.
5. **Testing integrity:** Never delete, skip (`#[ignore]`), or weaken an existing test to get green.
6. **Assets & LFS:** Never commit large binaries outside Git LFS. Do not overwrite existing art. Progress files in `blender/docs` and `games/zombie-survival/blender/manifests` are claims until verified directly against files/tests.
7. **Honest reporting:** Report only what was actually run in the current session. Label every deliverable explicitly as **`DONE`**, **`PLACEHOLDER`**, or **`NOT DONE`**.

---

## 2. Module & Test Ownership Matrix

### Campaign Phase Agents

| Owner | Module (edit only) | Data folder | Test file | Scope |
|---|---|---|---|---|
| Phase 1 | `src/phase1/` | `data/phase1/` | `tests/phase1_campaign.rs` | `M01`–`M04`, `S01`–`S04`, `R01` |
| Phase 2 | `src/phase2/` | `data/phase2/` | `tests/phase2_campaign.rs` | `M05`–`M08`, `S05`–`S06`, `R02`, `B01` |
| Phase 3 | `src/phase3/` | `data/phase3/` | `tests/phase3_campaign.rs` | `M09`–`M12`, `S07`–`S08`, `R03`, `B02`, `B10` |

Each phase module is registered **once** in `src/lib.rs` and exposes `pub fn missions() -> Vec<MissionDef>`.

### Atlas Ownership (Existing Code — Reuse & Audit, Do Not Rewrite)

Campaign agents consume atlas data **only through interfaces** (`contracts::AtlasA1View`, `contracts::AtlasA2View`, `contracts::AtlasA3View` or read-only lookups) and **never edit atlas files**.

| Owner | Owned source modules | Dedicated test file(s) | Scope |
|---|---|---|---|
| **A1** | `src/weapons.rs`, `src/gear.rs`, `src/atlas.rs`, `src/engine_bridge.rs` | `tests/phase1_atlas.rs` (and `tests/engine_integration.rs`) | Weapons (`G02` + `IC61`–`IC65`), Resonance Reader, melee/fittings/wearables, 65-subject register, inventory, crafting, trading |
| **A2** | `src/valley/` (`mod.rs`, `atlas.rs`, `cottage.rs`, `homes.rs`, `routes.rs`, `streaming.rs`), `src/valley_bridge.rs` | `tests/valley_integration.rs` (plus `p2_*` tests in `tests/phase2_phase3.rs`) | Karst Valley 8 × 6 km coordinates, 12 districts, 48 landmarks, 12 outposts, 72 homes, cross-district routes, streaming |
| **A3** | `src/systems/` (`mod.rs`, `fleet.rs`, `fragments.rs`, `minigames.rs`, `secrets.rs`, `terrain.rs`, `water_weather.rs`, `wildlife.rs`) | `tests/phase2_phase3.rs` (`p3_*` tests) | Terrain elevation, water/weather, wildlife, fleet dispatch, fragments `R01`–`R09`, PA/secrets, easter eggs, minigames |

> Note: Existing `tests/phase2_phase3.rs` contains both `p2_*` (A2) and `p3_*` (A3) exit tests from the prior merge. Do not delete or weaken those tests.

---

## 3. Shared Foundation Interfaces (`second_bell::*`)

### `registry` — Stable IDs & Campaign Flags
- `MissionId` (`M01`–`M40`), `SideStoryId` (`S01`–`S24`), `FragmentId` (`R01`–`R09`), `BossId` (`B01`–`B10`).
- `DecisionFlag`: `Power` (M04), `Names` (M16), `Voice` (M22), `Crew` (M27), `Tag` (M29), `Chair` (M30), `Steward` (M34), `Scout` (M36), each mapped to `DecisionBranch::{A, B}`.
- `Certificate`: `Line` (`S09`|`S19`), `Brake` (`S05`|`S16`), `Witness` (`S08`|`S14`). Duplicate Choice A awards `10` trade tickets (`DUPLICATE_CERT_TICKETS`) and never doubles capacity.
- `SideOutcome`: `Unstarted`, `Deferred`, `ChoiceA`, `ChoiceB`, `Skipped`, `LateTurnIn(DecisionBranch)`.
- `CampaignFlags`: tracks decisions, side outcomes, certificates, `cable_departure_unlocked()`, `missing_certificates()`, `FavorLedger` (`Clinic`, `Rail`, `Ridge`, `Dock`), `private_item_holds`, `StormStage`, and `departure_committed`.

### `mission` — Data-Driven Mission Format
- Reuses `rg_story::campaign::{MissionRecord, MissionState, ObjectiveJoin, ObjectiveProgress}`.
- `MissionDef::from_json(json)` parses and validates without panics: unique non-empty beat/objective/checkpoint/choice IDs, positive objective thresholds, valid `JoinPolicy::Threshold`, valid beat references, and ≥ 2 options per choice.
- `MissionDef::to_rg_story_record(state)` converts to `rg_story::campaign::MissionRecord`.
- `ActiveMissionState` holds serializable beat index, completed beats, objective counts, explicit choices made (no timed defaults), last checkpoint, and recovery count.

### `dialogue` — Dialogue & Subtitle Contract
- `DialogueLine`: `id`, `speaker`, `text` (exact line), optional `subtitle`, `trigger` (`DialogueTrigger`), `once_only`, `channel` (`DeliveryChannel`), optional `location`, optional `acting_note`.
- `parse_speaker_label(raw)` extracts `(clean_speaker, channel, acting_note)`.
- `strip_stage_notes(text)` strips `[...]` and `(...)` directions so **acting notes never appear in `SubtitleCue`**.
- `DialogueState`: enforces `once_only` via `spoken_once`, pauses active line via `interrupt_for_danger()`, and resumes at the next safe beat via `resume_if_safe(in_danger)`.

### `save` — Versioned Save Schema (`v1` & `v2`)
- `SAVE_SCHEMA_V1 = 1` (`SnapshotV1`): legacy layout preserved verbatim.
- `SAVE_SCHEMA_V2 = 2` (`SnapshotV2`): adds `CampaignSaveData` (`flags`, `active_mission`, `dialogue`, `npcs`, `companion`, `active_boss`, `valley_schema`) and optional `ValleyWorldState`.
- `migrate_v1_to_v2(&SnapshotV1)` and `decode_and_migrate(&[u8])`: strictly copy-based migration; never mutates input bytes.
- `Room::restore(slot, bytes)` seamlessly accepts both v1 and v2 saves. `Room::restore_v2` also returns `(CampaignSaveData, Option<ValleyWorldState>, original_schema)`.

### `contracts` — NPCs, Companions, Interaction, Enemies, Bosses, Atlas Views
- **NPCs:** `NpcState`, `NpcAvailability`, `TalkOption::{Ask, Help, Trade, Leave}`, `NpcHost`.
- **Companions:** Single active follower, `CompanionCommand::{Wait, Come, CoverDoor, Return}` with canonical Lev/reply lines and `CompanionState`.
- **Interaction:** `Interactable`, `InteractionKind::{Talk, Inspect, Operate, Hold, Tap}`, `InteractionResult`.
- **Enemies:** All 10 archetypes in `EnemyKind` with exact `Second-Bell-Campaign.md` base stats (`hp`, `speed_mps`, `damage`, `telegraph_ticks`).
- **Common Boss Contract:** `BossContractState` + `BossPhaseCheckpoint` + `BossResolution::{Defeated, Evaded, Contained}`.
  - `show_tell_diagram()` becomes `true` on attempt ≥ 2.
  - `offer_slower_telegraphs()` becomes `true` on attempt ≥ 3.
  - `resolve(how)` returns `false` when `is_practice == true` (practice copies never award campaign supplies).
- **Atlas read-only views:** `AtlasA1View`, `AtlasA2View`, `AtlasA3View`.

### `fixtures` — Prior-Phase Test Fixtures (`0..=9`)
- `fixture_after_phase(slot, after_phase, FixtureOptions)` builds deterministic state after **any prior campaign phase `0..=9`** (with optional side stories, fragments, and default decision branch).
- `CampaignFixture::to_save_v2_bytes()` produces valid schema-2 checkpoint bytes.

### `runner` & Browser Host
- `MissionRunner`: headless 60 Hz deterministic runner consuming `RunnerInput` and emitting `RunnerEvent`. No renderer or audio dependency.
- `browser::MissionHost`: `wasm-bindgen` wrapper exposing `load(mission_json, script_json)`, `load_registered(code)`, `step(input_json)`, and `view()`.

---

## 4. Verification Commands

Run from repository root:
```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
```

For WASM build (from `games/zombie-survival/story-mode/`):
```sh
sh build.sh
```

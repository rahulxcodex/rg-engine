# Atlas Phase 3 Audit — Group 3: Speakers, Secrets & Audience Minigames (Round 1)

- **Branch:** `atlas3/systems`
- **Auditor:** Independent fresh-context auditor (read-only on source/tests/config)
- **Spec:** `Second-Bell-Equipment-Atlas.md` lines 717–747 ("Speakers, secrets and return visits", "Small games with an audience")
- **Verdict:** **FAIL** (zero hard fails; every item ≥ 8, but average **8.63 / 10.0** < required **9.0**)

---

## Summary Table

| # | Item | Score | Key Evidence |
|---|------|-------|--------------|
| 1 | PA speaker network (48 nodes, cooling, crowd dest, bell guard) | **8/10** | `src/systems/secrets.rs:244-438`, `src/systems/mod.rs:51`, `src/lib.rs:182` |
| 2 | 12 district secrets & 15 × 10 cm reward cards | **9/10** | `src/systems/secrets.rs:40-150`, `441-459` |
| 3 | 12 district easter eggs & return visits | **8/10** | `src/systems/secrets.rs:153-240`, `462-495` |
| 4 | Two taps · I1 (Inez) | **9/10** | `src/systems/minigames.rs:6-91` |
| 5 | Short line · K4 (Bo) | **9/10** | `src/systems/minigames.rs:93-301` |
| 6 | Float test · L2 (Ota) | **9/10** | `src/systems/minigames.rs:303-373` |
| 7 | Browser reachability (`browser.rs`, `index.html`, `room.js`) | **8/10** | `src/browser.rs:324-426`, `505-529`, `index.html:60-69`, `room.js:99-135` |
| 8 | Tests (`tests/atlas_systems.rs`) | **9/10** | `tests/atlas_systems.rs:297-396` |

- **Average Score:** `69 / 8 = 8.625` (**8.63 / 10**)
- **Minimum Item Score:** `8 / 10` (PASS threshold: ≥ 8)
- **Hard Fails:** **0** (all checks below pass)

---

## Hard-Fail Checklist

| Check | Status | Evidence |
|-------|--------|----------|
| CI / required tests failing | PASS | `cargo test --locked -p second-bell --test atlas_systems -- pa_all_districts three_audience_minigames` exited 0 (`2 passed; 0 failed`); full `cargo test --locked -p second-bell` exited 0 (`0 failed; 0 ignored`); `cargo check --locked -p second-bell --target wasm32-unknown-unknown` exited 0. |
| Missing spec item | PASS | All 48 PA nodes, 12 secrets, 12 easter eggs, 15 × 10 cm reward cards, and 3 minigames are implemented. |
| Skipped / weakened test | PASS | `0 ignored` across all test binaries in `second-bell`. |
| Crash or soft lock | PASS | Bounds checks (`row >= 3 || col >= 3`, `gate >= 2`), `saturating_add`/`saturating_sub`, invalid inputs fail closed. |
| Player power routable to story bell | PASS | `SecretsState::route_power_to_story_bell` returns `false` unconditionally (`src/systems/secrets.rs:436-438`), asserted in `tests/atlas_systems.rs:320-323` and `tests/phase2_phase3.rs:589-592`, and surfaced via `pa_bell_reject` in `src/browser.rs:336-342`. |

---

## Verification Command Output

```text
$ cargo test --locked -p second-bell --test atlas_systems -- pa_all_districts three_audience_minigames
running 2 tests
test three_audience_minigames_play_and_replay ... ok
test pa_all_districts_reward_cards_secrets_and_egg_steps ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 6 filtered out; finished in 0.00s
```

```text
$ cargo test --locked -p second-bell
tests/atlas_systems.rs: 8 passed; 0 failed; 0 ignored
tests/engine_integration.rs: 6 passed; 0 failed; 0 ignored
tests/phase1_atlas.rs: 7 passed; 0 failed; 0 ignored
tests/phase2_phase3.rs: 14 passed; 0 failed; 0 ignored
tests/room.rs: 13 passed; 0 failed; 0 ignored
tests/valley_integration.rs: 3 passed; 0 failed; 0 ignored
```

```text
$ cargo check --locked -p second-bell --target wasm32-unknown-unknown
Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.07s
```

---

## Detailed Item Scores & Findings

### 1. PA Speaker Network — **8/10**
- **What passes:**
  - `init_all_district_pa()` (`src/systems/secrets.rs:361-390`) populates all 48 anchors from `valley::atlas::DISTRICTS`. For every district, the refuge anchor gets `is_refuge_threshold_box = true`, `(ref_idx + 1) % 4` along `walking_loop` gets `facing_away_clockwise = true`, and the other two anchors get `is_isolated_horn = true`.
  - `I1 ↔ I4` is wired bidirectionally via `wire_pa_pair` (`secrets.rs:389`).
  - `ValleyWorldState::new()` calls `s.secrets.init_all_district_pa()` (`src/systems/mod.rs:51`).
  - `PaSpeakerNode::trigger` (`secrets.rs:261-269`) sets `needle_warm = true`, sets `cooling_ticks`, preserves `last_crowd_destination`, and rejects re-triggering while warm.
  - `Room::tick` calls `self.valley.secrets.cool_all_pa(1)` (`src/lib.rs:182`), cooling needles without clearing `last_crowd_destination`.
  - `route_power_to_story_bell` (`secrets.rs:436-438`) unconditionally returns `false`.
- **Gaps (−2):**
  - `browser.rs` `systems_view()` (`src/browser.rs:505-510`) only reports `pa_nodes` count and `i1_warm`; it does not expose `cooling_ticks` (falling needle progress) or `last_crowd_destination`.
  - Conduit/overhead routing metadata and the asset check notes (`art14_pa_system.glb` split parts, `P10_PA_System` 128 non-manifold cabinet edges) are not represented structurally.

### 2. All 12 District Secrets & 15 × 10 cm Reward Cards — **9/10**
- **What passes:**
  - `SECRETS` (`src/systems/secrets.rs:65-150`) defines all 12 secrets (A2, B3, C2, D3, E2, F4, G2, H2, I3, J1, K3, L4) matching the Atlas table verbatim.
  - `ClueState` supports `Untouched → Solved → Collected` via `solve_secret` and `collect_secret` (`secrets.rs:441-459`).
  - `REWARD_CARD_SIZE_CM = (15, 10)` (`secrets.rs:40`) and `reward_card_for(district)` (`secrets.rs:53-62`) return `RewardCardSpec` with `front_title` and `inspect_back_note`.
- **Gaps (−1):**
  - `reward_card_for()` is never called in `src/browser.rs` or rendered in `room.js`; players cannot inspect the front/back of reward cards in the browser view.
  - `systems_view()` reports `"secrets_solved": v.secrets.secret_states.len()` (`src/browser.rs:508`), which conflates `Solved` and `Collected` instead of reporting separate counts or per-district states.
  - The 8 district-specific prop interactions listed on Atlas line 723 are only captured in text descriptions.

### 3. All 12 District Easter Eggs & Return Visits — **8/10**
- **What passes:**
  - `EASTER_EGGS` (`src/systems/secrets.rs:153-226`) defines all 12 eggs (A3, B2, C3, D1, E4, F3, G3, H1, I2, J2, K4, L1) matching the Atlas table verbatim.
  - `egg_required_steps(d)` (`secrets.rs:229-240`) encodes multi-step counts: A=3, B=3, D=2, E=2, G=2, I=5, K=5, others=1.
  - `advance_egg_step(d)` (`secrets.rs:462-476`) tracks progress and transitions to `ClueState::Solved` when reaching the required step count.
  - `on_next_visit()` (`secrets.rs:491-495`) sets `tavi_turned_boot_backward = true` when A3 is solved.
- **Gaps (−2):**
  - `on_next_visit()` is never invoked from `src/lib.rs`, `src/browser.rs`, or `room.js` (only in `tests/atlas_systems.rs:330`), so Tavi's return-visit payoff is unreachable in the browser UI.
  - `room.js:101-102` only exposes buttons for districts `K` and `A`.

### 4. Two taps · I1 (Inez) — **9/10**
- **What passes:**
  - `TWO_TAPS_ROUNDS` (`src/systems/minigames.rs:13-22`) provides 3 deterministic sequences of length 2, 3, and 4 (all valid in `2..=5`).
  - `submit_round` validates sequence length, tracks `wins` (3 to win) and `misses` (2 to lose), sets `cup_decorated = true`, and increments `total_match_wins`.
  - `replay()` resets `wins`/`misses` while preserving `cup_decorated` and `total_match_wins`.
  - `onlooker_reaction()` (`minigames.rs:83-90`) returns distinct strings for 0, 1, 2, and 3+ wins.
- **Gaps (−1):**
  - `symbol_mode` field (`minigames.rs:32`) is never used, and the browser UI (`room.js:105-107`) only offers `Match round` / `Miss round` buttons rather than letting the player input Short/Long taps or symbols.

### 5. Short line · K4 (Bo) — **9/10**
- **What passes:**
  - 3 × 3 `ElbowRot` board with 90° clockwise rotation and accurate opposite-side DFS connectivity checks (`has_west_east_path`, `has_north_south_path`).
  - `MAX_MOVES = 12` draw rule; `player_goes_first` set to `true` on draw replay.
  - Deterministic `bo_move()` AI turn (`minigames.rs:182-203`) prioritizes immediate N–S win and avoids handing player an immediate W–E win.
  - `practice_card_stamped` preserved across `replay()`.
  - Interactive 3 × 3 button grid rendered in `room.js:125-134`.
- **Gaps (−1):**
  - `room.js:124` does not render `stamped` or `player_goes_first` in `#sys-games`, and `systems_view()` omits `player_goes_first`.

### 6. Float test · L2 (Ota) — **9/10**
- **What passes:**
  - `FLOAT_SLIP_LABELS = ["Slip 1 · Ochre", "Slip 2 · Blue"]` (`minigames.rs:304`).
  - Genuine XOR gate puzzle: `slips = [g0, g0 ^ g1, g1]` vs `TARGET_SLIPS = [true, false, true]`; only `(true, true)` achieves ≥ 2 matches (3/3), while all other combinations match 1/3.
  - `untimed_mode` advances `step` per cycle; `skiff_name()` returns `Some("LOW BELL")` and persists across `replay()`.
- **Gaps (−1):**
  - `systems_view()` (`src/browser.rs:524-528`) and `room.js:124` omit current gate states, `float_slip_label`, and `step` count until the player clicks a toggle button.

### 7. Browser Reachability (`browser.rs`, `index.html`, `room.js`) — **8/10**
- **What passes:**
  - Compiles cleanly to `wasm32-unknown-unknown`.
  - `#p3-secrets` and `#p3-games` sections exist in `index.html:60-69`.
  - All 3 minigames are playable via `systems_action` (`tt_*`, `sl_*`, `ft_*`).
  - PA triggering, story bell rejection, secret solve/collect, and egg stepping are all wired through `systems_action`.
- **Gaps (−2):**
  - Only district `I` has a PA/secret button and only `A`/`K` have egg buttons in `room.js:99-103` (no district selector for A–L).
  - `on_next_visit()` and `reward_card_for()` are not reachable from `browser.rs` / `room.js`.
  - Several state fields noted above (`cooling_ticks`, `last_crowd_destination`, `tavi_turned_boot_backward`, `player_goes_first`, current gate states, slip labels, separate `solved`/`collected` counts) are omitted from the snapshot/UI.

### 8. Tests (`tests/atlas_systems.rs`) — **9/10**
- **What passes:**
  - `pa_all_districts_reward_cards_secrets_and_egg_steps` (`atlas_systems.rs:297-342`) verifies 12 secrets, 12 eggs, 15 × 10 cm reward cards, all 48 PA nodes, I1 ↔ I4 wiring, refuge threshold boxes, story bell rejection, multi-step eggs (A=3 + `on_next_visit()`, K=5).
  - `three_audience_minigames_play_and_replay` (`atlas_systems.rs:345-396`) verifies Two taps win/replay/reaction change/invalid length, Short line turn/replay/draw, and Float test untimed win/replay/skiff name.
- **Gaps (−1):**
  - `atlas_systems.rs` does not assert PA needle cooling / crowd destination preservation (covered in `tests/phase2_phase3.rs:580-587`), nor a full Short line W–E victory path setting `practice_card_stamped`.

---

## Exact Fixes Needed to Pass (≥ 9.0 average, every item ≥ 8)

1. **`src/browser.rs` & `room.js` (raises items 1, 2, 3, 7):**
   - Add a district selector (`A`–`L`) in `#secrets-controls` so PA trigger, secret solve/collect, and egg step can be exercised for every district in the browser.
   - Add a `secret_card` / `reward_card_for` action (or include card front/back in `systems_view`) so 15 × 10 cm reward cards are inspectable in the browser.
   - Add a `next_visit` action calling `v.secrets.on_next_visit()` and expose `tavi_turned_boot_backward` in `systems_view()`.
   - In `systems_view()`, expose `i1_cooling_ticks`, `i1_last_crowd_dest`, separate `secrets_solved` vs `secrets_collected` counts, `short_line.player_goes_first`, and `float_test.step` + `float_test.slip_labels`.
2. **`room.js` (raises items 5, 6):**
   - Display `short_line.stamped`, `short_line.player_goes_first`, and `float_test.gates` + `step` in `#sys-games`.
3. **`src/systems/minigames.rs` / `room.js` (optional polish for item 4):**
   - Either wire `TwoTapsGame.symbol_mode` to a Short/Long tap submission action in `browser.rs` or document why only round-level match/miss is exposed.
4. **`tests/atlas_systems.rs` (optional polish for item 8):**
   - Add a test asserting PA needle cooling via `Room::tick` preserves `last_crowd_destination`, and a test for a Short line W–E win setting `practice_card_stamped`.

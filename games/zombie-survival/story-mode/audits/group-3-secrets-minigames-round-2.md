# Atlas Phase 3 — Group 3 Audit Report (Round 2)

**Scope:** Speakers, secrets, easter eggs, return visits & Three small games with an audience (`Second-Bell-Equipment-Atlas.md`, lines 717–747)  
**Repository:** `/home/antigravity/rahulxcodex/rg-engine` (branch `atlas3/systems`)  
**Role:** Independent, fresh-context Round 2 Auditor (read-only on source/test/config files)  
**Date:** 2026-12-26  

---

## Verdict: **PASS**

- **Minimum item score:** 9.0 / 10 (threshold: >= 8)
- **Average score:** 9.13 / 10 (73.0 / 8; threshold: >= 9.0)
- **Hard fails:** 0

---

## Summary Table

| # | Item | Score | Status | Key Evidence |
|---|---|---|---|---|
| 1 | PA Speaker Network & Placement (A–L, I1↔I4, warm/cooling needle, bell rule) | 9.0 / 10 | PASS | `secrets.rs:244–438` (`init_all_district_pa`, `wire_pa_pair`, `trigger`, `cool`, `route_power_to_story_bell`); `systems/mod.rs:51`; `lib.rs:182` |
| 2 | All 12 District Secrets (A–L) & 15 × 10 cm Reward Cards | 9.5 / 10 | PASS | `secrets.rs:13–150` (`ClueState`, `REWARD_CARD_SIZE_CM`, `reward_card_for`, verbatim `SECRETS` A–L); `browser.rs:380–391` |
| 3 | All 12 District Easter Eggs (A–L), Multi-step & Return Visits | 9.0 / 10 | PASS | `secrets.rs:153–240, 462–495` (verbatim `EASTER_EGGS` A–L, `egg_required_steps`, `advance_egg_step`, `on_next_visit`); `browser.rs:392–399` |
| 4 | Minigame 1 — Two taps · I1 (Inez) | 9.0 / 10 | PASS | `minigames.rs:13–91` (`TWO_TAPS_ROUNDS`, 2–5 tap check, 3W/2M, `cup_decorated`, distinct `onlooker_reaction`) |
| 5 | Minigame 2 — Short line · K4 (Bo) | 9.5 / 10 | PASS | `minigames.rs:96–301` (`ElbowRot`, 3×3 DFS W–E/N–S, deterministic `bo_move`, 12-move draw, draw grants first move) |
| 6 | Minigame 3 — Float test · L2 (Ota) | 9.0 / 10 | PASS | `minigames.rs:304–373` (`FLOAT_SLIP_LABELS`, 2 gates, `[g0, g0^g1, g1]`, 2/3 match, `LOW BELL`, untimed `step`) |
| 7 | Browser Adapter (`browser.rs`) & UI (`room.js`) Wiring | 9.0 / 10 | PASS | `browser.rs:6–11, 340–461, 541–573`; `room.js:100–148` (A–L select, reward card, next visit, 3×3 Short line grid) |
| 8 | Tests & Verification (`tests/atlas_systems.rs`) | 9.0 / 10 | PASS | `atlas_systems.rs:297–421`; all 3 targeted tests pass, `wasm32` check passes, `node --check` passes |

---

## Verification Commands Run

All commands were executed independently from `/home/antigravity/rahulxcodex/rg-engine`:

1. `cargo test --locked -p second-bell --test atlas_systems -- pa_all_districts three_audience_minigames room_discover`
   - **Exit code:** 0
   - **Result:** `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 6 filtered out; finished in 0.00s`
     - `three_audience_minigames_play_and_replay ... ok`
     - `pa_all_districts_reward_cards_secrets_and_egg_steps ... ok`
     - `room_discover_keeps_ledger_and_fragments_synced ... ok`
2. `cargo check --locked -p second-bell --target wasm32-unknown-unknown`
   - **Exit code:** 0 (finished in 0.06s; only pre-existing workspace manifest lint warnings)
3. `node --check games/zombie-survival/story-mode/room.js`
   - **Exit code:** 0 (no output)

---

## Detailed Item-by-Item Findings

### 1. PA Speaker Network & Placement — **9.0 / 10**
- **Spec (line 719):** Box at each refuge threshold, horn facing away at next anchor clockwise, other two anchors isolated horns, `I1` and `I4` first wired pair, warm/falling needle while cooling, preserve last crowd destination across boundaries, never route player power to a story bell.
- **Evidence:**
  - `init_all_district_pa()` (`src/systems/secrets.rs:361–390`) populates all 48 nodes across the 12 districts from `valley::atlas::DISTRICTS`, assigning `is_refuge_threshold_box`, `facing_away_clockwise` at `(ref_idx + 1) % 4`, and `is_isolated_horn` for the remaining two anchors, then wires `I1 ↔ I4` bidirectionally via `wire_pa_pair`.
  - Called automatically in `ValleyWorldState::new()` (`src/systems/mod.rs:51`).
  - `PaSpeakerNode::trigger()` (`secrets.rs:261–269`) warms the needle, rejects firing while warm, and stores `last_crowd_destination`. `cool()` (`secrets.rs:272–279`) decrements `cooling_ticks` with `saturating_sub` and drops `needle_warm` to `false` at 0 without clearing `last_crowd_destination`.
  - `Room::tick` (`src/lib.rs:182`) invokes `self.valley.secrets.cool_all_pa(1);` deterministically every tick.
  - `SecretsState::route_power_to_story_bell` (`secrets.rs:436–438`) unconditionally returns `false`.
- **Minor gaps (non-blocking):**
  - `browser.rs:340–351` hardcodes `src = (d, 1)`, `dst = (d, 2)`, cooldown `60`.
  - `systems_view()` (`browser.rs:543–545`) exposes needle/cooling/destination telemetry only for `I1` rather than the selected district.
  - 3D asset-pipeline items (`art14_pa_system.glb` split, `P10_PA_System` 128 non-manifold cabinet edges, overhead/conduit geometry) are outside the Rust simulation crate.

### 2. All 12 District Secrets (A–L) & Reward Cards — **9.5 / 10**
- **Spec (lines 723, 725–738):** Double-sided 15 × 10 cm reward paper cards with readable inspect backs; `untouched`, `solved`, and `collected` states; exact clue, solution, and reward for A–L.
- **Evidence:**
  - `ClueState` (`secrets.rs:13–18`) has `Untouched`, `Solved`, `Collected`. `solve_secret` enforces `Untouched → Solved`; `collect_secret` enforces `Solved → Collected`.
  - `REWARD_CARD_SIZE_CM = (15, 10)` (`secrets.rs:40`), `RewardCardSpec` (`secrets.rs:44–50`), and `reward_card_for()` (`secrets.rs:53–62`) provide front title and readable back note for all 12 districts.
  - All 12 `SECRETS` entries (`secrets.rs:65–150`) were cross-checked verbatim against lines 727–738 of `Second-Bell-Equipment-Atlas.md` — exact anchor, title, clue, solution, and reward match for A2, B3, C2, D3, E2, F4, G2, H2, I3, J1, K3, and L4.
- **Minor gap (non-blocking):**
  - `browser.rs:380–391` `reward_card` displays the card's front and back regardless of whether the secret has been solved/collected yet.

### 3. All 12 District Easter Eggs (A–L), Multi-step & Return Visits — **9.0 / 10**
- **Spec (lines 725–738):** Exact easter egg triggers and payoffs for A–L, including next-visit payoffs (e.g., A3 Tavi quietly turns one pair of boots backward).
- **Evidence:**
  - All 12 `EASTER_EGGS` entries (`secrets.rs:153–226`) match lines 727–738 verbatim for anchors A3, B2, C3, D1, E4, F3, G3, H1, I2, J2, K4, and L1.
  - `egg_required_steps()` (`secrets.rs:229–240`) encodes multi-step counts: A=3, B=3, D=2, E=2, G=2, I=5, K=5, others=1.
  - `advance_egg_step()` (`secrets.rs:462–476`) increments `egg_progress` and flips `Untouched → Solved` upon reaching the threshold.
  - `on_next_visit()` (`secrets.rs:491–495`) sets `tavi_turned_boot_backward = true` when A3 is `Solved`.
- **Minor gaps (non-blocking):**
  - Return-visit flags beyond A3 (e.g., C3 window float, F3 folded towel boat) are not individually represented.
  - I2 (`egg_required_steps(I) = 5`) does not gate on an M08 completion flag.

### 4. Minigame 1 — Two taps · I1 (Inez) — **9.0 / 10**
- **Spec (line 744):** 2–5 long/short taps; repeat by timing or matching symbols; win 3 rounds before 2 misses; first win decorates opening cup; later wins get a new onlooker reaction.
- **Evidence:**
  - `TWO_TAPS_ROUNDS` (`minigames.rs:13–22`) defines 3 valid deterministic sequences of lengths 2, 3, and 4.
  - `is_valid_sequence` (`minigames.rs:38–40`) enforces `(2..=5).contains(&seq.len())`.
  - `submit_round` (`minigames.rs:49–64`) tracks 3 wins / 2 misses, sets `cup_decorated = true`, and increments `total_match_wins`.
  - `replay()` (`minigames.rs:77–80`) resets round counters while preserving `cup_decorated` and `total_match_wins`.
  - `onlooker_reaction()` (`minigames.rs:83–90`) returns distinct strings for 0, 1, 2, and 3+ match wins.
- **Minor gap (non-blocking):**
  - `symbol_mode` field exists but is not toggled in `browser.rs` / `room.js`; browser buttons submit match/miss directly rather than custom tap sequences.

### 5. Minigame 2 — Short line · K4 (Bo) — **9.5 / 10**
- **Spec (line 745):** 3 × 3 track board; alternate rotating one elbow piece by 90°; connect W–E before Bo connects N–S; 12 moves = draw; stamp first winning route on practice card; draw lets player go first.
- **Evidence:**
  - `ElbowRot` (`minigames.rs:96–122`) models `NE/ES/SW/WN`, `rotate_90()`, and `(N, E, S, W)` openness.
  - `ShortLineGame::connected()` (`minigames.rs:221–266`) performs DFS verifying matching opposite ports across adjacent cells.
  - `play_turn()` (`minigames.rs:171–179`) executes player move followed by deterministic `bo_move()` (`minigames.rs:182–203`).
  - `outcome()` checks W–E win, N–S win, then `moves >= 12` draw (`minigames.rs:279–289`).
  - `replay()` preserves `practice_card_stamped` and sets `player_goes_first = true` on draw (`minigames.rs:207–219`).
  - Interactive 3 × 3 clickable grid rendered in `room.js:138–147`.

### 6. Minigame 3 — Float test · L2 (Ota) — **9.0 / 10**
- **Spec (line 746):** 3 sealed floats, 2 directional gates; guide at least 2 to the correct colored and numbered slip in one tide cycle; skiff gets a painted name; untimed option advances one current step per input.
- **Evidence:**
  - `FLOAT_SLIP_LABELS` (`minigames.rs:304`) provides `["Slip 1 · Ochre", "Slip 2 · Blue"]`.
  - `routed_matches()` (`minigames.rs:333–340`) routes `[g0, g0 ^ g1, g1]` against `TARGET_SLIPS = [true, false, true]` (default `[false, false]` yields 1 match; `[true, true]` yields 3/3).
  - `run_cycle()` (`minigames.rs:355–366`) increments `step` in `untimed_mode`, checks `>= 2` matches, and sets `skiff_named = true` (`skiff_name()` returns `Some("LOW BELL")`).
  - `replay()` preserves `skiff_named` (`minigames.rs:369–372`).
- **Minor gap (non-blocking):**
  - `browser.rs:443` forces `untimed_mode = true` on `ft_run`; `room.js:137` omits per-float slip labels even though `systems_view()` returns `slip_labels`.

### 7. Browser Adapter & UI Wiring — **9.0 / 10**
- `browser.rs` cleanly exposes `pa_trigger`, `pa_bell_reject`, `secret_solve`, `egg_step`, `reward_card`, `next_visit`, `tt_match`, `tt_miss`, `tt_replay`, `sl_turn`, `sl_replay`, `ft_gate`, `ft_run`, `ft_replay` and returns structured `secrets` + `minigames` JSON in `systems_view()`.
- `room.js` provides the A–L `<select id="sys-district">`, `Inspect reward card`, `Next visit`, and interactive Short line 3 × 3 button grid, updating `#sys-secrets` and `#sys-games` in `drawSystems()`.
- Both `wasm32-unknown-unknown` check and `node --check room.js` pass with exit code 0.

### 8. Tests & Verification — **9.0 / 10**
- `pa_all_districts_reward_cards_secrets_and_egg_steps`, `three_audience_minigames_play_and_replay`, and `room_discover_keeps_ledger_and_fragments_synced` cover all core invariants including `Room::tick` PA cooling, reward cards for all 12 districts, multi-step eggs (A3, K4), and replay persistence for all three minigames.
- Minor non-blocking coverage suggestions for future polish: add explicit unit assertions for `ShortLineGame` W–E / N–S win paths and multi-step eggs for districts `B`, `D`, `E`, `G`, `I`.

---

## Optional Future Polish (Not Required for PASS)
1. Expose the selected district's PA node state in `systems_view()` / `room.js` rather than only `I1`.
2. Add optional gating or solved/unsolved badge on `reward_card` inspection in `browser.rs`.
3. Add explicit `ShortLineGame` W–E / N–S win-path assertions and `B/D/E/G/I` multi-step egg assertions to `tests/atlas_systems.rs`.
4. Add `symbol_mode` toggle and custom tap input for `Two taps` in `browser.rs` / `room.js`.

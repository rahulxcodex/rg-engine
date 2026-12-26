# Atlas Phase 1 Independent Audit Report — Round 1

- **Repository / Branch:** `rahulxcodex/rg-engine` @ `atlas1/inventory` (base `5a25213`, with 7 unstaged modified files)
- **Spec:** `games/zombie-survival/story-mode/plan/Second-Bell-Equipment-Atlas.md` (Phase 1 — Build the playable inventory around Lev’s hands)
- **Mode:** Read-only inspection + automated verification (no files edited)

## Verification Commands

| Command | Exit | Result |
|---|---:|---|
| `cargo fmt --all -- --check` | 0 | Clean (no diff) |
| `cargo clippy --locked -p second-bell --all-targets -- -D warnings` | 0 | Pass (3 pre-existing Cargo manifest warnings only; 0 clippy errors/warnings) |
| `cargo test --locked -p second-bell --no-fail-fast` | 0 | **44 passed, 0 failed, 0 ignored** (`engine_integration`: 6, `phase1_atlas`: 8, `phase2_phase3`: 14, `room`: 13, `valley_integration`: 3) |
| `cargo check --locked -p second-bell --target wasm32-unknown-unknown` | 0 | Pass (compiles cleanly for `wasm32-unknown-unknown`) |

Environment tool check: `git-lfs` installed (`/usr/bin/git-lfs`); `wasm-bindgen` CLI and `blender` are **not** installed.

## Graded Code / Logic Audit Table

| # | Phase 1 Audit Item | Score | Exact File / Line / Test Evidence & Notes |
|---:|---|---:|---|
| 1 | **12 ranged weapons (7 G02 + 5 IC61–IC65) exact stats & behaviors** | **9 / 10** | `src/weapons.rs:131-452` defines all 7 G02 (`ar30`, `s8_breacher`, `p15`, `service_rifle`, `coil_carbine`, `rescue_bow`, `flare_pistol`) and 5 new fictional guns (`tram_clerk_t6`/`IC61`, `rainline_r18`/`IC62`, `kiln_bell_k4`/`IC63`, `snowglass_s3`/`IC64`, `ferryman_f2`/`IC65`) with exact damage, pellets, mag, cycle, reload, seat, range, noise, mass, dims, sockets, and unlock locations. `AR-30` climb `weapons.rs:687-698` (×0.75 with `IC42`). `S8` pushback `weapons.rs:701-703` (`<= 6.0 m`, `!target_armored`). Bow let-down/bolt recovery `weapons.rs:706-718`, partial draw range `weapons.rs:670-673`. Flare durations 15 s (900 ticks) / 9 s (540 ticks) & newest-diverts `weapons.rs:723-766`. Tests: `twelve_ranged_weapons_and_exact_stats` (`tests/phase1_atlas.rs:6-221`), `phase1_exit_test_all_combat_modifiers_and_register_snapshot` (`tests/phase1_atlas.rs:600-630`). *Minor notes:* `PairedBurst` fires both rounds atomically (`weapons.rs:636-655`) instead of scheduling shot 2 at +7 ticks; `ar30` climb triggers at `consecutive_shots >= 3` (inclusive). |
| 2 | **Reload seat-commit & interrupt rules** | **10 / 10** | `ReloadState::InProgress` tracks `start_tick`, `seat_tick`, `end_tick`, `previous_mag`, `committed` (`weapons.rs:461-477`). `tick_reload` transfers from reserve only once at `now >= seat_tick` (`weapons.rs:562-604`). `cancel_reload` restores `previous_mag` before seat and preserves committed count after seat (`weapons.rs:608-622`). Ferryman F2 partial reload uses `mag_capacity - self.mag` so occupied chamber is preserved (`weapons.rs:577-586`). Test: `reload_cancel_before_and_after_seat_and_ferryman_partial` (`tests/phase1_atlas.rs:224-254`). |
| 3 | **Resonance ceramic reader fittings** | **9 / 10** | `READER_DIMS_MM = [55.0, 32.0, 8.0]`, `READER_WINDOW_TICKS = 180`, `WORKSHOP_CAMP_FIT_RANK = 3` (`src/gear.rs:7-11`). `can_fit_resonance_reader` & `fit_resonance_reader` (`gear.rs:37-66`) gate camp fitting on Workshop rank 3, displace/return existing handling part, and `fit_weapon_part` (`gear.rs:516-521`) blocks stacking a handling part while reader is fitted. `RainlineKnock` 3 s mark lost through door/unseen (`gear.rs:86-116`). `SnowglassHush` halves walking aim bob during Hush; shot/sprint/damaged unfolds leaf (`gear.rs:120-133`). `KilnBellRecoil` ignores bosses, 3 s notch, spent on shot, cleared on swap (`on_swap`, `gear.rs:156-158`), returns `0.8` without multiplying with padded stock (`gear.rs:136-153`). Test: `resonance_reader_rules_and_no_stack_with_padded_stock` (`tests/phase1_atlas.rs:257-307`). *Minor note:* `on_swap()` is not directly asserted in a unit test. |
| 4 | **Contact tools (`PryBar`, `WoodsHatchet`, `DockHook`, `EmptyHands`)** | **10 / 10** | Exact stats in `TOOLS` (`src/gear.rs:196-237`), all `staggers_boss: false`. 0.5 s charge (`hold_ticks >= 30`) deals 1.5× damage for 1.5× stamina (`gear.rs:278-290`). Friendly block returns 0 damage & `blocked_by_friendly: true` (`gear.rs:279-305`). Zero condition adds +25% recovery without breaking (`gear.rs:291-298`). Timed shove `<= 12` ticks (0.2 s), never boss (`gear.rs:324-326`). `DockHook` miss penalty `* 5 / 4` (`gear.rs:309-321`). Brace blocks ordinary lunge only (`gear.rs:329-331`). `FootworkBraceState` 1200-tick (20 s) cooldown (`gear.rs:341-370`). Tests: `tests/phase1_atlas.rs:310-332, 632-647`. |
| 5 | **Fittings (`IC40`–`IC45`) & Wearables (`IC46`–`IC51`)** | **10 / 10** | All 6 fittings (`LowOptic`, `Reflector`, `MuzzleBrake`, `Sling`, `RubberGrip`, `PaddedStock`) with exact modifiers & masses (`src/gear.rs:383-501`), no double handling (`gear.rs:516-521`), and live helpers (`ads_raise_ticks_for`, `ads_zoom_for`, `swap_ticks_for`, `wet_sway_for`, `recovery_delay_for`, `gear.rs:704-752`). All 6 wearables (`RainShell`, `QuiltedJacket`, `QuietSoles`, `WadingBoots`, `MechanicGloves`, `ClimberGloves`) max 1 per slot with downsides including `QuietSoles` deep mud `0.75`, `RainShell` `+2 m` sprint rustle, `MechanicGloves` `+3` ticks search (`gear.rs:541-701`). Tests: `tests/phase1_atlas.rs:333-366, 648-667`. |
| 6 | **65-subject pickup register (`IC01`–`IC65`), M01 start, pack doubling, chest, P15 fallback** | **10 / 10** | `PICKUP_REGISTER` (`src/atlas.rs:40-626`) has 65 subjects (`IC01`–`IC65`), cross-checked field-by-field against `blender/manifests/second_bell_phase1_atlas.json` (`tests/phase1_atlas.rs:546-569`). `standard_m01_start()` (`atlas.rs:714-736`): AR-30 (30), P15 (15), `PryBar`, 90 ammo, 2 kits, 1 plate, 1 boost, 2 frags, 1 smoke, 1 stun, `olive_pack: false`. Pack doubles `IC01`–`IC07` only (`atlas.rs:743-751`), adds 0.6 kg (`atlas.rs:911-913`), refuses chest storage while over base cap (`PackRequired`, `atlas.rs:796-803`). Non-duplicating chest transfers (`atlas.rs:787-826`). `total_mass_kg()` includes fitted attachments (`atlas.rs:891-924`). `can_fallback_at_empty_reserve()` (`atlas.rs:927-931`). Tests: `tests/phase1_atlas.rs:369-430, 573-596, 682-686`. |
| 7 | **Consumables, throwables, container loot (6 families), crafting (8 recipes), trading, filter durability** | **10 / 10** | `use_consumable` hurt-interrupt returns `InterruptedNoSpend` (`atlas.rs:841-855`); `throw_item` cancel/wall-block never spends (`atlas.rs:858-875`); constants 78-tick fuse, 8 m blast/stun, 510-tick smoke, 38 m decoy, 22 m bottle (`atlas.rs:663-668`); utility wheel loan/restore (`atlas.rs:878-888`). All 6 container families match exact d100 brackets (`atlas.rs:1096-1201`), ~20% infected drop (`atlas.rs:1222-1224`), `ContainerState` never rerolls, homes never refill, depot resupplies once (`atlas.rs:1241-1270`). All 8 crafting recipes (`atlas.rs:1304-1347`) incl. `MechanicGloves` min-1 scrap discount (`atlas.rs:941-947`). Trading prices exact (`atlas.rs:1350-1399`), sell = half rounded down, buyback = full (`atlas.rs:980-1013`). Filter 3-use durability (`atlas.rs:1017-1028`). Tests: `tests/phase1_atlas.rs:433-544, 668-680`. |
| 8 | **Browser host Phase 1 integration (`browser.rs`, `room.js`, `index.html`)** | **8 / 10** | `src/browser.rs:156-343` exposes `inv_action` & `inv_view` on `Clinic`; `room.js` wires 22 buttons and renders summary + 65-subject register into `#inventory-panel` (`index.html`). Clean `wasm32-unknown-unknown` check. **Honest limitations:** `wasm-bindgen` CLI is not installed in this VM so live browser click-through was **not** executed; UI buttons cover a subset of `inv_action` and `browser.rs` does not yet expose Resonance reader fit/remove or `clean_flask_fill`. |

- **Code / Logic Average (Items 1–8):** `(9 + 10 + 9 + 10 + 10 + 10 + 10 + 8) / 8` = **9.50 / 10**
- **Minimum Item Score:** **8 / 10**
- **Hard Fails:** None

## Item 9 — Art Status (Separate: Placeholder / Blocked — Blender Unavailable)

Not graded as finished; listed honestly from disk inspection against the Phase 1 Blender brief (18–32k FP triangles, 13 clips):

**LFS pointers (not checked out locally):**
- `games/zombie-survival/blender/exports/art02_ar30_rigged.glb` (132 B)
- `games/zombie-survival/blender/exports/art03_s8_breacher_rigged.glb` (132 B)
- `games/zombie-survival/blender/exports/art04_p15_sidearm_rigged.glb` (133 B)
- `games/zombie-survival/blender/exports/art12_materials_pairs.glb` (133 B)
- `games/zombie-survival/blender/masters/phase01_materials_studio.blend` (133 B)
- `games/zombie-survival/blender/masters/phase02_weapons_and_rigs.blend` (133 B)

**`second_bell_phase1/` GLB exports:**
- `ic62_rainline_r18.glb`: **21,196 tris**, 15 nodes, **13 anims** (753,612 B) — meets FP triangle & clip budget
- `ic61_tram_clerk_t6.glb`: **3,436 tris**, 11 nodes, **1 anim** (116,284 B) — **below budget** (placeholder/blockout)
- `ic63_kiln_bell_k4.glb`: **4,264 tris**, 11 nodes, **1 anim** (141,232 B) — **below budget** (placeholder/blockout)
- `ic64_snowglass_s3.glb`: **3,648 tris**, 11 nodes, **1 anim** (122,324 B) — **below budget** (placeholder/blockout)
- `ic65_ferryman_f2.glb`: **2,328 tris**, 11 nodes, **1 anim** (77,000 B) — **below budget** (placeholder/blockout)
- `resonance_ceramic_reader.glb`: **1,188 tris**, 5 nodes, **1 anim** (45,028 B) — accessory prop (1 anim)

## Verdict

**PASS** (code/logic gate: every graded item ≥ 8, average **9.50 / 10**, zero hard fails, all 4 verification commands exit 0).
- **Art:** separately tracked as **PLACEHOLDER / BLOCKED** (Blender unavailable in VM; 6 LFS pointers; 4 of 5 new weapon GLBs below the 18k FP triangle & 13-clip brief).
- **Live browser click-through:** not run because `wasm-bindgen` CLI is not installed.

# Second Bell equipment and atlas verification

Base revision `f897e6b` on main. The supplied [Equipment Atlas](../plan/Second-Bell-Equipment-Atlas.md) matched the repository file byte for byte. Campaign production and unfinished Blender gun renders were excluded. This is a prototype review. **The production release walk remains open.**

## What runs

| Area | Status | Evidence and limits |
|---|---|---|
| Deadzone survival | DONE for smoke test | Chromium loaded the portable build over HTTP, deployed into wave one, moved and fired. Ammo fell from 30 to 13 and the infected count fell from six to five. No five-wave playthrough or mobile device certification. |
| Clinic defense | DONE for 2D practice | Sight-line hits, door cover, bites, loss, restart, victory and mid-encounter save/restore. Uses one fixed player position. Paired shots and pellets resolve as aggregate damage. The reference scene remains static until defense starts. |
| Powers | DONE for room | R01 grants Knock. Two and four unique finds unlock Hush and Recoil. Tests cover wind-up, cancellation, costs, recharge, cover, resistance, hand locks, cooldowns and refits. Browser controls include the three optional readers. |
| Skills | DONE for rules and practice | The bench separates 12 marks from eight facets and previews spending. Rank effects run through room hooks and drills. A practice fixture simulates completed missions. Live ally, climbing and vehicle interactions still need production integration. |
| Inventory | PLACEHOLDER | The register, weapon and fitting rules, chest, recipes and trade operations exist. All 11 long weapons and P15 fired in rain in tests. Plates, medkits and wraps have interrupted and timed use. Full survival meters, throw physics, bow draw, projectile spread, first-person handling and the complete inventory interface remain open. |
| Valley | PLACEHOLDER | Walked the 48-anchor graph in Wasm. Native tests checked return paths and all 72 household kitchens twice across saves. The UI exposes house evidence, interactions as text, five cottage decisions, persistent loot and daylight. These addresses lack physical rooms and collision. The map advances by discrete links. |
| Water, wildlife and fleet | PLACEHOLDER | State and browser checks cover weather, pump and spill changes, animal reactions, hatchback interactions and recovery rules. Staged controls stand in for a continuous environment, physical driving and rescue. |
| Shards, PA, secrets and games | PLACEHOLDER | Visited all nine recesses and confirmed eight facets after duplicate attempts and restore. Two Taps accepts symbol input, Short Line rotates tiles and Float Test advances one float at a time. Physical clue searches, distance-based presentation, secret puzzles and spectator staging remain open. |
| Release walk 1 | NOT DONE in 3D | Rain, weapons, readers, battery and checkpoint rules have automated coverage. The full I1–I4 encounter with both feeds, crowd movement over a streaming boundary and live gear still needs integration. |
| Release walk 2 | NOT DONE in 3D | Tested graph traversal, vehicle recovery and water invariants. Physical return routes, dry saves at wet sites and submerged spawn checks remain open. |
| Release walk 3 | NOT DONE in 3D | Address and shard persistence tested. Visual parity at high and low detail, sight lines, recess access and detours through changed geometry remain open. |
| Release walk 4 | NOT DONE | Departure archives lack a live comparison with the passenger manifest, water and power. There are no representative complete scenes for the crowded yard, wet hotel or misty crest. The 42 km² figure remains a target. No frame-time, memory, rights, lighting, collision or caption sign-off. |

## Reproduction

Run at the repository root with Rust 1.100.1 and a software Vulkan adapter for the image tests.

```sh
cargo test --locked --workspace --all-features --no-fail-fast
cargo clippy --locked -p second-bell --all-targets -- -D warnings
cargo clippy --locked -p second-bell --target wasm32-unknown-unknown --lib -- -D warnings
```

The workspace passed 306 tests with zero failures. The existing input crate documentation example was ignored. Both targeted Clippy invocations passed with Cargo manifest warnings. The survival browser suite passed 18 tests. See the [room instructions](../README.md) for both Playwright scripts. Both passed on the packaged room in Chromium. Browser tests used loopback HTTP. No native Windows, Android or iOS builds were exercised.

## Export verification

Checked all 101 tracked GLBs including 58 Git LFS objects with gltf-validator. See [per-file findings](atlas-glb.csv). Six phase 7 and 8 assets contained 39 out-of-range roughness factors. The export helper now clamps those values in newly exported files. Generate corrected copies of the existing files with `python blender/pipeline/glb_materials.py` from the root and use the matching files under `target/atlas/`. Source GLBs and Blender masters remain unchanged. The six corrected copies had zero validator errors. Warnings remain on 78 assets. This checks file structure only. No Blender rerender was performed.

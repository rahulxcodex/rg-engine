# Phase 05 · Infected intelligence

**UNVERIFIED** against the 9/10 release target. Baseline 1f531b1 had ten fixed opening walkers, a 9 m omnidirectional sensor, unattenuated noise and a single death animation. The opening retains walkers only. Later archetypes run in the isolated arena. No story flags or dialogue change.

The campaign and contracts agree on HP, speed, damage, debut and telegraph for all ten types. Clinger uses 72 ticks, with the requested 42-tick shadow at the end. Recovery defaults to the original 36 ticks because EnemySpec has no recovery field. The browser arena only uses local practice state.

## Reproduction

From games/zombie-survival/story-mode run npm ci, then the commands below. Fetch blender/exports/p5_inf*.glb through Git LFS first for the art checks. Serve this directory locally and visit qa/arena_p05.html after staging. Select one type or Mixed. Gold lines show last perceived positions. C changes cover. The controls are shown in the arena.

```sh
npm test
cargo test --locked -p second-bell
node qa/trace_p05.mjs > /tmp/infected.jsonl
node qa/crowd_p05.mjs
node qa/stride_p05.mjs
blender -b --factory-startup --python-exit-code 1 -P qa/rigs_p05.py
python3 prepare_valley.py --infected-arena
```

| Items | Local evidence | Remaining verification |
|---|---|---|
| 058–060 | Ten 53-bone rigs imported separately, 30 Workbench renders in /tmp. Three.js evaluated 40 alternating steps per rig with planted ankle displacement below 5 cm. | Review garment masks, limb stretching and transitions on target GPUs. Workbench checks source art, not web shaders. |
| 061–064 | Contact, dodge, stun, closed cover, canonical stats, wall loss, 100 sight labels and 100 grid routes. | Grid lengths do not establish travel times on valley terrain. Live cover is a 2D collision query. Full room material and lighting integration remain open. |
| 065–067 | 50 actors, 36,000 ticks, single-file gate, all cleared. Local CPU p99 about 0.20 ms without rendering. 30 barrier and link trials, last-point expiration after 720 ticks. | Check multi-directional jams and rendered frame time. Capability links are fixture-level. Campaign traversal still relies on the valley collision map. |
| 068–071 | 50 constrained falls, 100 hit directions, serialized limb flags, 100 migration attempts with visibility controls. | The fall solver tracks a torso chain, not every limb. Sector migration is isolated from the fixed opening roster. Verify scene unload and reload on device. |
| 072 | Rust practice checkpoints for all ten registered bosses, retries, assistance, save round trips and three resolution modes without payout. | Contract tests do not exercise each authored combat arena end to end. |

No reference hardware certification, independent reproduction or five-person playtest was performed. The ledger records conservative provisional scores.

# Games built with RG Engine

| Project | Playable today | Planned |
|---|---|---|
| [Zombie Survival / Deadzone](zombie-survival/) | Solo WebGL 2 survival, five waves and an endless option | [Second Bell](zombie-survival/story-mode/plan/master/), a solo story in the same setting |

A game selects engine capabilities and supplies its own rules, player characters, progression, world, presentation and production files. Each future game gets a sibling directory. A clean engine build must be possible without loading any game's art, story or tuning. Start a second game with an empty ability catalog and no campaign save dependency.

## Asset ownership

This move keeps existing catalogs and working sets intact. **No assets have been individually classified.** During art production, keep using the existing Blender, art and runtime folders. Do not duplicate exports into a new tree.

| Future scope | Proposed location | Admission rule |
|---|---|---|
| Global | `engine/assets/global/` | Reusable without a game dependency. Requires redistribution rights, neutral naming and scale, portable materials or rigs, a named maintainer and a second use case. |
| Game only | `games/<game>/assets/` | Owned by one game. Includes character identity, signature effects, place names, narrative clues and content with restricted reuse. This is the default for uncertain items. |

Game packages may reference global IDs and their own IDs. Global packages cannot refer to games. Block cross-game references and unresolved dependencies during export. A common rig might qualify for sharing after review. A cuff with Lev's badge and the sound of Ana's reply belong to the story. A kit mixing both stays together until its dependencies can be separated safely.

Once generation is complete, inventory masters, exports, runtime consumers, credits and licenses together. Record logical ID, present path, digest, dependencies, owner, scope recommendation, source, license evidence, review status, format and target budgets. Compare duplicate files and different uses of one mesh. Get an explicit art review before promotion. Preserve IDs and a reversible path map. Test a clean game package without other games, a clean engine demo without game packs, missing optional cosmetics, save restoration and rollback before removing old paths. No automatic promotion by filename or file extension.

## Path map

| Before the split | Now |
|---|---|
| `crates/`, engine `docs/`, `scripts/browser_smoke.py`, reference `web/` | Same paths under `engine/` |
| `web/outbreak/`, `scripts/outbreak/`, `art/`, `blender/` | Same paths under `games/zombie-survival/` |
| `docs/second-bell/` | [Master campaign](zombie-survival/story-mode/plan/master/) and [production plans](zombie-survival/story-mode/plan/) |
| Deadzone realism, reviews and evidence | Under `games/zombie-survival/docs/` |
| Root Cargo metadata and CI | Still at the top level. Crate paths begin with `engine/crates/`. |

For art branches based on the old tree, apply this map to **new** files too. Check for a second top-level Blender directory after merging. Keep each master, manifest and export together. Compare conflicting binaries with their artist before choosing a version. The Blender scripts resolve the game directory as their local root, with the same relative paths to the planning CSV files.

The browser game imports the resolution helper from its parent directory. To keep source files unchanged on Windows and Unix, the game ships a byte-for-byte copy of the engine's `web/resolution.mjs` and its test. Compare both files when updating them. In the next implementation pass expose a single shared package and remove the copies once both entry points use it.

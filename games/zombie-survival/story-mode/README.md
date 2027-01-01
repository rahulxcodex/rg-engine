# Second Bell · West Road

Install **Second-Bell-Setup.exe** on Windows x64. Launch **Second Bell** from the Start menu and select **Start Game** or **Restore journey**. The game opens fullscreen. Use **P** or **Esc** for the pause menu, saves, skill bench, controls, Survival and Quit. High uses shadows and detailed terrain on hardware GPUs. Select Performance at the title for a lighter preset.

Shots can startle or kill deer near landmarks. Fallen deer stay down across checkpoints. Trunks and timber shed splinters, while solid wall hits throw chips. These effects do not change the structure or collision of a building. Workshop rank one shows nearby vehicle fuel and damage. Footwork reduces stair sprint drain at rank one and softens dry landings at rank two.

For development, launch KarstValley.exe or open the local server at `/` to start the campaign. The developer-only `/?practice` route isolates clinic tests. Follow the gold marker from West Road through the clinic to the helipad, then follow Deni’s line to the cottages. After isolating the local loop, follow the marker to the J1 trolley. Push it east, follow the ration ledger to J3 and lead both residents past the J4 breaker. Choose clinic lights or market refrigeration, collect the key at the powered site and unlock Blue laundry at I3.

Press **L** to cycle between available side stories and the main route. Each job opens after its matching mission. Walk to its first marker to accept with **E** or defer with **Q**. Switching routes preserves progress. See the [Phase 1 field review](audits/campaign-phase1.md) for both routes and verification limits. See the [opening quality checklist](audits/opening.md) for tested paths and remaining production work.

Press **N** with the game view focused to switch between the local map and all twelve districts of Karst Valley. North is up. The turquoise arrow shows your heading and the gold ring marks your objective. The overview stays live while you move. Opening it does not pause combat or unlock story objectives.

Walk with WASD, click the game to capture the mouse, move to look, and press Esc to release it. You can also turn with the arrow keys or drag if capture is unavailable, and hold Shift to run. E uses the primary interaction and Q uses the alternate. Click in the field or press F to fire. R reloads, Y cycles equipped weapons and Space shoves. X selects a carried throwable and Z throws it. See the [interaction audit](audits/field-interactions.md) for controls and limitations. Once discovered, V activates Knock, H activates Hush and B activates Recoil. T toggles a nearby door or yard gate and G takes a key or starts a supported vehicle. Press it once for the key and again to start. E also works when no mission action takes priority. Stop and press E or G to exit. P pauses and M mutes the opening. Select **Restore journey** to resume an existing story slot. Beat transitions save automatically. The clinic practice slot remains separate.

Press **J** to jump. Walk up the cottage stairs to climb. Press **U** to use a medkit (+40 HP), **I** to fit a plate (25 armor) or **O** to drink a boost (full stamina). Each action takes about one second. Incoming hits interrupt use before inventory is spent.

Collisions at 85% of top speed or higher can throw you clear if there is a safe place to land. The first collision that brings chassis damage to 100% triggers a blast and smoke. The blast is visual and leaves the campaign vehicle available. Use `?nobob` to suppress camera motion during impacts and traversal.

Choose **West Road · Survival** to pause the campaign and play Deadzone’s five waves on its original clinic and helipad map. Press Escape to release the mouse. **Return to Second Bell** ends that run and resumes the same campaign. Survival loadouts, pickups, scores and wave progression stay separate from the story save. The game loads the survival bundle only when you open it.

The campaign uses Deadzone’s pack and medical case for the existing opening objectives, plus its surface footsteps, room tone, wind and smoke hiss. Both graphics presets automatically lower render resolution under sustained load and recover toward their original size when performance improves. The HUD and 60 Hz simulation stay independent of that change.

Low graphics are the browser default. Request higher detail with `/?high` on supported hardware. The 2 GB VRAM target awaits hardware validation. See the [graphics and integration plan](GEMINI_GRAPHICS_PLAN.md).

## Build and verification

After the browser build, run `node qa/story-map-audit.mjs` to check site coordinates, routes and terrain seams. Run `node qa/walk-valley.mjs` to walk from West Road to within 18 m of every landmark, outpost and home and visit all 768 streaming sectors in one continuous trip. This checks on-foot movement with the campaign geometry, neighborhood collisions and WebAssembly travel limits. It does not simulate fights, check interiors or prove every road is drivable.

Run `node qa/field-wasm.mjs` for campaign inventory and entrance checks. Run `node qa/phase1-field.mjs` for M01–M04, both power choices and all four side stories. From this directory, `bash ../free-roam/package-win.sh` rebuilds and packages the campaign for Windows x64. It replaces the previous KarstValley output and ZIP in free-roam.

Run `cargo test --locked -p rg-abilities -p second-bell` at the workspace root. The room tests use the same 60 Hz host as the browser. Each call to `tick` consumes one post-motion input and publishes committed events. Frame rate and audio output have no simulation authority.

For a browser build, install the wasm32-unknown-unknown Rust target, wasm-bindgen-cli 0.2.130, Node with npm, Python 3 with Pillow, Blender (tested on 4.3.2) and Git LFS. Use a checkout with the engine, game, and Blender source and asset folders, including `web/outbreak` and `web/resolution.mjs`. Fetch the campaign models from the repository root with `git lfs pull -I 'blender/exports/**/*.glb,games/zombie-survival/blender/exports/**/*.glb'`. The build also compiles the survival WebAssembly example and embeds the portable game with its credits in `pkg/Deadzone.html`.

Run `sh build.sh` here and serve this directory on a local HTTP server. The generated pkg directory stays local. With Playwright installed and Chromium available, serve on port 3100 and run `node qa/story-input.cjs`, `node qa/survival.cjs`, `node opening.cjs`, `node clinic.cjs` and `node valley.cjs`. Run `node --test encounter.test.mjs` for the isolated combat checks. Set CHROMIUM to override the executable path.

The clinic practice room starts after intake and M02. Try Activate, then compare the horn. The closed door hides the street and blocks a pending strike. Inspect the gutter for R02, cycle to Hush and compare a rank at the bench. The browser persists one Story slot in IndexedDB. Restore before overwriting an existing slot. The native adapter accepts an engine slot store and write lease.

## Host contract

The Rust catalog owns tuning. Rank keys are track × 10 + rank. Use the seven levels in Knock, Hush, Recoil, Dispatch, Field care, Workshop and Footwork order. Mission completion, discovery, rescue, dismantle and brace hooks accept confirmed facts from the owning gameplay system. The host supplies accessible props, live handles including generation, permitted observations, control tags and legal gear durations. Use a separate room for every slot. Archive the returned pre-departure bytes separately before persisting the locked branch.

The room uses fixed two-dimensional proxies, a binary shutter, an aim direction and a single marked car contact. Hearing memory records a goal, with sight and contact taking priority. Its street encounter runs separately from the 3D valley. Both share inventory, progress and the West Road hatchback. The dry landing factor of 0.75 is provisional. The clinic controls work without WebGL.

## Equipment and valley integration

The room opens with AR-30 30/90, the P15 and the standard M01 supplies. Fire (F) makes a sound at the player, Reload (R) transfers rounds at the seat marker, and Swap weapon (Q) cycles occupied long slots and the permanent P15. These controls exercise ammunition, hearing and hand timing in the reference room. The room has no projectile damage.

### Karst Valley

Choose **Enter valley** for a read-only survey starting at I01. Use WASD or arrows, drag to look and hold Shift to run. The selector visits 72 homes, 48 landmarks and 12 outposts. **Resume campaign** switches to the saved player. The default West Road checkpoint starts after M02, a short walk southeast of the hatchback. The map shows nearby roads, sites and vehicles. The arrow in the journal points toward the next objective relative to your heading.

- Approach a parked vehicle within 3.5 m. Use E or the displayed buttons to collect the key and start. W and S accelerate and reverse. A and D steer. Brake with Space and use E at rest to exit. Three vehicles share the fleet rules for fuel, keys, ignition, heat, odometer and impacts. An occupied vehicle pins its sector. **Save journey** and **Restore journey** use the same checkpoint as the clinic. Restores begin at rest.
- Enter homes through the front or rear door. Inspect the evidence near the centre. At I01 the porch, kitchen, sitting room, stairs and upstairs meter have persistent decisions. Fragment markers sit 12 m south of their anchor centres. Enter the 1.8 m inspection radius and use the interaction to collect through the shared discovery ledger.
- The field journal reads the four beats of each mission from `plan/master/Critical-path.csv`. Each beat maps to the nearest stop in route order by proportional index. Approach within 26 m on foot to confirm an objective. Eight decisions require explicit choices. Journal confirmation represents the authored action. Dedicated combat, dialogue, puzzle and finale sequences remain separate work. Roads are illustrative connections, with upcoming mission links dimmed on the map. Driving across open ground is unrestricted.

The build exports a playable version of the P7 catalog into the ignored pkg directory, bundles Three.js and stages the repository GLBs with reduced texture resolution. The first export takes several minutes. Rebuild the catalog after palette or pipeline changes by touching `export_valley.py`. The clinic and I01 use furnished hero interiors. Other homes adapt the six catalog archetypes in three conditions, with a furnished ground floor and two exits. Outposts reuse adapted cabins. Other landmarks use exterior geometry and approximate footprints. The 50 m elevation grid, roads, trees and rocks are assembled at runtime. Rendering requires WebGL 2 and the initial load transfers substantial model data.

Run `node valley.cjs` against the same server as `clinic.cjs`. It checks the doors and side walls, walks into I01, starts and drives the hatchback, and restores an occupied vehicle. A separate checkpoint fixture visits each journal stop, tests the cottage latch and collects the fragments.

Use `Room::update_loadout` for inventory changes. It supplies the current Field Care bonus and commits the bench counters with the inventory. Send site discoveries through `Room::discover` so the progression ledger and empty recesses agree. Call `progress().valley_navigation()` after loading or completing a mission to rebuild the 48-anchor graph in Sector 07 coordinates. District shortcuts still require the host to apply local unlocks.

Checkpoint schema 2 stores the loadout, selected slot and valley state. Schema 1 imports retain their recorded kits, chest, pack, abilities and mission progress. Missing equipment starts at M01 stock. Mission and site facts reconstruct water milestones and fragment rewards. Older clients cannot read schema 2.

## Asset audit

The five weapon GLBs now attach the body to the animated root and expose all six weapon sockets. The integration test parses the actual exports, checks the hierarchy and verifies that the fire animation targets the root. The standalone ceramic reader is a separate accessory. The updated scripts and GLBs supersede the historical export sizes in the Blender batch reports. The original Blender masters and rendered previews remain unchanged.

| Export | Triangles | Clips |
| --- | ---: | ---: |
| Tram Clerk | 18,724 | 13 |
| Rainline | 21,196 | 13 |
| Kiln Bell | 18,760 | 13 |
| Snowglass | 18,344 | 13 |
| Ferryman | 21,260 | 13 |

All five Phase 1 weapons (IC61–IC65) now meet the 18k+ first-person triangle range and full 13-clip set (`draw`, `idle`, `aim_in`, `aim_out`, `fire`, `last_round`, `empty_press`, `reload_partial`, `reload_empty`, `interrupt`, `sprint`, `lower`, `inspect`), with `readyForSwap: true` in `weapon-profiles.js`. Among the legacy exports, `AR30` (IC10), `S8` (IC11), `CoilCarbine` (IC14), `RescueBow` (IC15), and `FlarePistol` (IC16) carry full `Fire`/`Reload_Empty`/`Reload_Tactical` clips and are swap-ready; `P15` (IC12, missing `Reload_Empty`) and `ServiceRifle` (IC13, missing both reload clips) stay gated honestly until their clips are authored. Physical GPU lighting, collision, LOD transitions, and human blind review remain tracked separately from software implementation.

### Story map build and checks

The campaign build now runs `prepare_campaign.py` after `prepare_valley.py`. Include the GLBs referenced by the anchors, homes, extra structures and vehicles in `data/karst_valley_layout.json`, plus `blender/exports/p5_inf*.glb`. Fetch their Git LFS contents before building. The district and infected models are prepared under `pkg/districts`. Keep that folder and `pkg/campaign.json` with the executable.

Run `node qa/story-map-audit.mjs`, `node qa/field-wasm.mjs`, `node qa/campaign-integration.mjs` and `python3 qa/validate_glbs.py` after building. With the server on port 3100, `node qa/district-browser.cjs` places a test checkpoint at J3 and checks for the cold store and Runner. This fixture does not use the player's save slot.

The opening uses its scripted encounters. Starting with M03, an eligible site can activate a nearby encounter. Cleared waves persist in the journey. Retreating beyond 125 m releases an unfinished wave and allows it to respawn. Building interiors continue to use the existing enterable shells near doors. The streamed exterior models use the same footprints.

## West Road release

Use the [campaign benchmark](Benchmark-Campaign.md) for the authored route, recovery checks and release criteria. On the desktop title screen, Begin journey starts dispatch and Restore journey loads the story slot. A regroup before handing over the case returns it to the intake desk. Resolve record 09 at intake or use the pharmacy copy. Listen to both returns with E and Q before using E to compare the badge.

For a single Windows x64 setup executable, run `bash installer.sh` here after a successful `sh build.sh` and `npm test`. This uses NSIS 3, curl, unzip and Python 3. Supply an optional destination as the first argument. The default is `../target/Second-Bell-Setup.exe`. The installer bundles the Electron runtime, works offline, installs for the current user, adds a Start menu shortcut and leaves saved games in the user's app data on uninstall. The build is unsigned.

# West Road reference host

Run `cargo test --locked -p rg-abilities -p second-bell` at the workspace root. The room tests use the same 60 Hz host as the browser. Each call to `tick` consumes one post-motion input and publishes committed events. Frame rate and audio output have no simulation authority.

For a browser build, install the wasm32-unknown-unknown Rust target and wasm-bindgen-cli 0.2.130. Run `sh build.sh` here and serve this directory on a local HTTP server. The generated pkg directory stays local. With Playwright installed and Chromium available, serve on port 3100 and run `node clinic.cjs`. Set CHROMIUM to override the executable path.

The clinic starts after intake and M02. Try Activate, then compare the horn. The closed door hides the street and blocks a pending strike. Inspect the gutter for R02, cycle to Hush and compare a rank at the bench. The browser persists one Story slot in IndexedDB. Restore before overwriting an existing slot. The native adapter accepts an engine slot store and write lease.

## Host contract

The Rust catalog owns tuning. Rank keys are track × 10 + rank. Use the seven levels in Knock, Hush, Recoil, Dispatch, Field care, Workshop and Footwork order. Mission completion, discovery, rescue, dismantle and brace hooks accept confirmed facts from the owning gameplay system. The host supplies accessible props, live handles including generation, permitted observations, control tags and legal gear durations. Use a separate room for every slot. Archive the returned pre-departure bytes separately before persisting the locked branch.

The room uses fixed two-dimensional proxies, a binary shutter, an aim direction and a single marked car contact. Hearing memory records a goal, with sight and contact taking priority. It does not simulate the full campaign, vehicles, physical walker movement or the final missions. Only R01 and R02 have browser interactions. Other site combinations and all ranks are exercised through Rust. The dry landing factor of 0.75 is provisional. No browser audio or generated assets are required.

## Equipment and valley integration

The room opens with AR-30 30/90, the P15 and the standard M01 supplies. Fire (F) makes a sound at the player, Reload (R) transfers rounds at the seat marker, and Swap weapon (Q) cycles occupied long slots and the permanent P15. These controls exercise ammunition, hearing and hand timing in the reference room. The room has no projectile damage or drivable valley.

### Karst Valley 3D survey

Choose **Enter valley** in the story room. The WebGL 2 view starts south of I01. Walk with WASD, turn with the arrow keys, drag to look and hold Shift to run. Select a site to jump to its approach. Enter a cottage through the south door to read its household evidence. The sector controls still work without WebGL.

The survey samples the Rust elevation field every 50 m across 8 × 6 km. All 72 homes use a provisional single-room shell with wall collision. Amber markers represent 48 landmarks and teal markers represent 12 outposts. Trees, furnishings and markers are decorative. The survey camera is independent of campaign movement, unlocks and saves.

After building Wasm, serve this directory on localhost port 3100 and run `node valley.cjs` with Playwright and Chromium installed. The test checks all cottage entrances and side walls, then walks into I01 and changes districts in Chromium.

Use `Room::update_loadout` for inventory changes. It supplies the current Field Care bonus and commits the bench counters with the inventory. Send site discoveries through `Room::discover` so the progression ledger and empty recesses agree. Call `progress().valley_navigation()` after loading or completing a mission to rebuild the 48-anchor graph in Sector 07 coordinates. District shortcuts still require the host to apply local unlocks.

Checkpoint schema 2 stores the loadout, selected slot and valley state. Schema 1 imports retain their recorded kits, chest, pack, abilities and mission progress. Missing equipment starts at M01 stock. Mission and site facts reconstruct water milestones and fragment rewards. Older clients cannot read schema 2.

## Asset audit

The five weapon GLBs now attach the body to the animated root and expose all six weapon sockets. The integration test parses the actual exports, checks the hierarchy and verifies that the fire animation targets the root. The standalone ceramic reader is a separate accessory. The updated scripts and GLBs supersede the historical export sizes in the Blender batch reports. The original Blender masters and rendered previews remain unchanged.

| Export | Triangles | Clips |
| --- | ---: | ---: |
| Tram Clerk | 3,436 | 1 |
| Rainline | 21,196 | 13 |
| Kiln Bell | 4,264 | 1 |
| Snowglass | 3,648 | 1 |
| Ferryman | 2,328 | 1 |

Only Rainline reaches the proposed first-person triangle range and clip count. The other four have a fire clip only. Retargeting, grip alignment in first person, wet lighting, collision, LOD transitions and the full valley release walk still require production review.

# West Road reference host

Run `cargo test --locked -p rg-abilities -p second-bell` at the workspace root. The room tests use the same 60 Hz host as the browser. Each call to `tick` consumes one post-motion input and publishes committed events. Frame rate and audio output have no simulation authority.

For a browser build, install the wasm32-unknown-unknown Rust target and wasm-bindgen-cli 0.2.130. Run `sh build.sh` here and serve this directory on a local HTTP server. The generated pkg directory stays local. With Playwright installed and Chromium available, serve on port 3100 and run `node clinic.cjs` and `node atlas.cjs`. Set CHROMIUM to override the executable path.

Run `node portable.mjs` after the Wasm build to generate `../target/Second-Bell.html`. The single file embeds the bindings, room and Wasm module. Serve over HTTP for reliable IndexedDB access. Set `CLINIC_URL` to test a served copy.

## Play West Road

- Choose **Start defense**. Tap the road to aim or cycle visible targets. Fire with F, reload with R and swap with Q. The car is a metal target. Use the shutter for cover. Press P for a plate, M for a medkit or B for a wrap. Damage interrupts treatment.
- Press 1, 2 or 3 to select Knock, Hush or Recoil. V casts, W takes a step and S sprints. At the bench equip a second long gun, close the bench and swap to it before fitting a reader. Aim at the car and press I to inspect metal with Rainline.
- Select **Try all ranks** at the rested bench to open a separate practice room with 12 training marks, eight facets and routes through M37. Select the hunt checkbox first to find the eight optional fragments on foot instead. Saves are disabled during practice. Return through the bench to resume the original room.
- Walk from I1 to I4 to visit Deni's cottage. Addresses use the house register. Panning the sector preview leaves your location unchanged. The system panels also expose test controls that can award supplies or fragments, so this prototype is unsuitable for production progression.

The clinic starts after intake and M02. Try Activate, then compare the horn. The closed door hides the far street and blocks a pending strike. Inspect the gutter for R02, cycle to Hush and compare a rank at the bench. The browser persists one Story slot in IndexedDB. Restore before overwriting an existing slot. The native adapter accepts an engine slot store and write lease.

## Host contract

The Rust catalog owns tuning. Rank keys are track × 10 + rank. Use the seven levels in Knock, Hush, Recoil, Dispatch, Field care, Workshop and Footwork order. Mission completion, discovery, rescue, dismantle and brace hooks accept confirmed facts from the owning gameplay system. The host supplies accessible props, live handles including generation, permitted observations, control tags and legal gear durations. Use a separate room for every slot. Archive the returned pre-departure bytes separately before persisting the locked branch.

The room uses a two-dimensional encounter, a binary shutter and one marked car contact. Sight and contact take priority over hearing memory. Defense uses three walkers with 100 health each, 1.4 m/s pursuit, a 20-point bite once per second and a base sight recovery of 15 ticks. These values are provisional. The dry landing factor of 0.75 is provisional. No browser audio or generated assets are required.

## Equipment and valley integration

The room opens with AR-30 30/90, the P15 and the standard M01 supplies. Fire (F) makes a sound at the player, Reload (R) transfers rounds at the seat marker, and Swap weapon (Q) cycles occupied long slots and the permanent P15. These controls exercise ammunition, hearing and hand timing in the reference room. The optional defense encounter resolves damage along the sight line. See the [Atlas audit](audits/atlas-playability.md) for coverage and production gaps.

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

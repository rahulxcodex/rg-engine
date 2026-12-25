# Deadzone production review

**Decision — keep the West Road encounter in review.** The original plan requires an accepted route before expanding to the rest of Karst Valley. This branch includes a playable candidate. Performance on the target devices, art direction and listening tests still need sign-off.

## Five stages

| Stage | What changed | Evidence and limits |
| --- | --- | --- |
| 1 · Baseline | Restored the recorded browser and Rust code and Blender generators on main at f8abb93. Re-exported the assets, retrieved the original four Sound masters and restored the named Poly Haven materials. | Commit c7f5d98 is the comparison baseline. The original acd09b3 checkout and source archive were unavailable. Source-writing records from the original session supplied the files. The new menu art and refreshed dependency lock prevent a byte-for-byte comparison. |
| 2 · Art test | Fixed building footprints, exported enamel jambs with rails and hinges, a sealed medical case and a wet patch. | The north and south doorways pass a 0.43 m radius. Views use the 1.62 m eye height. Art approval under neutral, daytime and dusk lighting remains open. |
| 3 · Foreground | Weighted glove and walker skeletons, a moving magazine, bolt and trigger, head tracking, distance-based footsteps, a short fall and keyed reload cues. | Blender exports include the skeletons. Motion curves are evaluated in the client. The walker still uses separate meshes. The grip, feet, attack, and blending need a human slow-motion review. |
| 4 · One block | Cleared foliage blocking the entrance. Added a triage aisle with two exits, desk, chairs, screen, paper trail and lamp. Opened the car windows, added seats, fitted door panels and integrated collision, decals, bounces, smoke and positional sound. | The recorded route is a scripted visual check. It isolates one walker and delays pursuit to second 15. Normal gameplay uses the original survival clock and wave rules. |
| 5 · Validation | Added Khronos asset checks, shared packaging inventory, browser tests, four camera views, deterministic capture and a wave-five stress fixture. Consolidated static material batches and released cloned skeletons on removal. | The automated checks cover logic, packaging and controls. Human and physical-device checks remain open. |

The game keeps Three.js and WebGL 2 in the browser. Rust owns reload completion, inventory, wave and evacuation timing. No native reference-room integration is needed.

## Reproduce the checks

Run commands from `games/zombie-survival/`. Follow the [installation and verification steps](deadzone.md) first. Use Blender 4.3.2 for exports, Chromium and Python Playwright for browser tests, and FFmpeg for video. Run the following from the repository root on Linux.

```sh
REVIEW=1 npm run portable --prefix web/outbreak
python3 scripts/outbreak/review.py west-road --stress
python3 scripts/outbreak/capture.py
npm run portable --prefix web/outbreak
```

The final command removes the test-only browser handle. The review script accepts an optional standalone review HTML path after the output directory name. The original camera coordinates are in `scripts/outbreak/review.py`. The test freezes the render loop and moves the camera to four fixed poses. The initial baseline pictures may retain the start pickup prompt during these camera moves. Use the scripted route for movement and pickup evidence. The offline check fulfills only the HTML document in an offline Chromium context. Direct navigation to file URLs was blocked by this machine's browser policy.

The scripted review uses 5,400 simulation ticks and captures every sixth tick at 10 fps. It records the game canvas without the DOM HUD. A stereo offline mix schedules the same samples against simulation time using distance, panning and room fades. Actual Web Audio playback, occlusion, limiter and headphone spatialization must be judged in the playable build. The clip cannot establish real-time rendering speed or listening accuracy.

### Open acceptance work

| Owner role | Check before accepting | Dependency |
| --- | --- | --- |
| Art | Compare licensed reference photos and neutral previews. Review grip and foot contact at 0.25× and 1×, including interrupted reloads and strikes. Finish continuous character geometry, authored clips, wear maps, seam occlusion and indirect bakes. | Art director and reference set |
| Audio | Review take boundaries, attack priority, loop joins and ringing. Complete distinct enemy, weapon and utility cues. Score at least 8 of 10 directional approaches and 8 of 10 room identifications, then repeat with gunfire. | Headphones and phone speakers |
| QA | Ask three unfamiliar players to find the clinic, kit and both exits without the HUD. Record missed cues. Play five waves, evacuation and endless survival on keyboard and physical touch. | Independent players |
| Rendering | Profile 18 infected, rapid fire, drops and smoke for three warm runs per preset. Record cold startup, GPU memory, p95 frame time, draw calls and phone thermals. Compare LOD, KTX2 and mesh compression before enabling them. | Proposed targets are an RTX 3060 desktop and Pixel 7. Neither device was available here. |
| Release | Verify direct offline opening in desktop Chrome and confirm redistribution rights. Estimate the remaining work from accepted assets and measured device results. | All preceding reviews |

The provisional limits remain 16.7 ms at desktop 1080p High and 33.3 ms at Android 720p Low with a 15-minute sustained phone run. The full roster, district and night rollout remains gated by the route decision.

## Test record

The hosted Low build passed the keyboard and mouse run and landscape touch emulation, including saved settings, collecting the pack, changing weapons, pause, resume and restart. All eight Rust tests and 18 JavaScript tests passed. The JavaScript count includes validation of eleven runtime GLBs. The release packaging check compares all 39 runtime assets with the standalone data URLs and the hosted files.

The [route log](deadzone-evidence/route.json) uses rows of simulation tick, X, Z, health, kills, loaded rounds, packs, medkits and active sprite count. The video was captured at the block stage before the final prop, contact-shadow and lighting refinements. The paired stills show the later candidate. The original standalone build and gameplay recording from the previous session could not be recovered.

| View | Restored baseline | Revised candidate |
| --- | --- | --- |
| A · West Road | ![Starting view](deadzone-evidence/baseline/0.jpg) | ![Revised West Road](deadzone-evidence/west-road/0.jpg) |
| B · Parked car | ![Original car](deadzone-evidence/baseline/1.jpg) | ![Revised car](deadzone-evidence/west-road/1.jpg) |
| C · Clinic approach | ![Original entrance](deadzone-evidence/baseline/2.jpg) | ![Revised entrance](deadzone-evidence/west-road/2.jpg) |
| D · Triage aisle | ![Original room](deadzone-evidence/baseline/3.jpg) | ![Revised room](deadzone-evidence/west-road/3.jpg) |

Run `python3 scripts/outbreak/compare.py baseline west-road` to compare the two runs stored in the corresponding target directories. Use `python3 scripts/outbreak/package.py` after a normal portable build to verify and zip the hosted version. Regenerate the [catalog](../art/deadzone/inventory.json) with `node catalog.mjs` in web/outbreak after changing production exports.

### Isolated stress results

Chromium 156.0.8078.79 used software WebGL 2 through SwiftShader at 550 × 309 internal pixels with Low graphics. First playable time was 30.72 seconds in the standalone review harness. The browser had no other capture running during the three passes. Use `python3 scripts/outbreak/review.py west-road --stress --repeat` after the review build to repeat the fixture. See [raw measurements](deadzone-evidence/west-road/metrics.json).

| Run | Infected at start and end | p95 of 30 frame intervals | Final draw calls | Final triangles |
| --- | --- | --- | --- | --- |
| 1 | 18 | 435.4 ms | 133 | 67,130 |
| 2 | 18 | 400.6 ms | 133 | 67,130 |
| 3 | 18 | 432.9 ms | 133 | 67,130 |

The software renderer missed the frame budget. These results do not predict performance on a desktop GPU or phone. Reload cancellation and smoke reacquisition passed in every run. Each sequence of three restarts returned to 129 dynamic children, 46 textures and three voices. Geometry counts were stable within each sequence. They rose from 196 to 216 after the first crowd run and stayed at 216 for the next two sequences.

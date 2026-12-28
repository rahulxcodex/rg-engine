# Second Bell phases 1–4 integration audit

Reviewed main at 66f0f36 against the checked-in rendering fixtures, phase 2–4 reports, ledger and live game code. The external quality plan was unavailable for direct comparison. This review covers runtime integration and automated checks. It does not certify release quality.

| Phase | Finding and change | Remaining evidence or work |
| --- | --- | --- |
| 1 | The impact ray skipped material arrays. It now checks the struck face and refreshes the camera even outside the lighting loop. | Full campaign visual review and reference captures. Phase 1 has standalone tests and no entries in the shared ledger. |
| 2 | A missing world delta log left broken surfaces in the renderer after changing saves. Reset these to intact. | The prior report lists 70 adapted interiors and placeholder destruction meshes. The save test covers state changes, not physical openings. |
| 3 | Crawl forced a 0.78 m camera above the 0.65 m capsule. Use the interpolated posture eye height. Advance camera motion during travel outside encounters. | Live rig and animation integration remains incomplete for items 033, 034, 037, 038, 040 and 041. |
| 4 | Shots used a fixed 1.6 m eye position even in a jump. Use current posture and jump displacement. Clear aim on capture loss and button release. Base zoom and recoil recovery on elapsed simulation ticks. | Verify weapon sockets on the rigged binary and exercise input and timing in a full browser replay. Shot heights are relative to a shared ground plane. |

## Reproduction

From the story-mode directory run `npm ci` and `npm test` for the Node tests, movement and combat checks and ledger validation. Run `node qa/phase02_verify.mjs` after staging the web bindings for the locked second-bell WASM build. The six-seed run passed and the saved world delta hash survived reload.

Run `node qa/validate_ledger.mjs --strict` to require verified evidence. The previous CLI treated this flag as a filename. Default coverage now requires all 42 items from 016 through 057 and validates their phase assignments. At review time all 42 remain unverified. Reference GPU benchmarks, independent human review and cross-hardware checks remain outstanding. Existing historical scores were preserved.

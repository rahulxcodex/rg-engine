# A voice outside the clinic

The Phase 1 field route uses the existing 60 Hz West Road simulation. The opening index, inventory, choices, side task indices and encounter snapshot live under travel.opening. Use L to cycle outstanding jobs and the main route. E takes the first action and Q takes the alternative. Leaving a job preserves the unfinished step.

| Mission | Entry and landmarks | Commit and recovery |
| --- | --- | --- |
| M01 | Clean slot, dispatch, I1 shutter, hatch, intake, parking horn and I2 pad | Recover lost case at intake. Use the pharmacy if blocked. Call Inez to the gap. R01 grants Knock. Compare both returns before taking the receiver and cot. |
| M02 | I2 board, three cable windows, I4 speakers | Divert the crowd or release Deni through the attic. Isolate the loop for the patch lead. |
| M03 | J1 trolley and book, J3 freezer and ledger | Push east, sort stamps or haggle. Sound the freezer or break the glass and retrieve the ledger through the cool room. The meal records pantry and cooking access. |
| M04 | J3 kettle, J4 transformer, boards, fuse and residents | The lower laundry bypasses the roof. Lead both residents past the breaker. POWER commits at the paddles. Visit the chosen contact for the key and unlock I3 to enter M05. |

A regroup retains completed actions. Resuming a save restores the stored simulation and dialogue positions. S01–S04 open in order after each mission. The saved outcome tracks timely A/B or late turn-in. Each pays one Favor once. The clinic and rail factions cover the I and J jobs respectively. Further chapter scenes consuming the outcomes are outside this slice.

## Candidate review

Linux cloud, scripted fixtures, base a666db6. Debug WebAssembly SHA-256 acf9b334e9f0aa75156f17a82f6932e4c7b737e29237f1a0f1c9f668d82cb08e.

| Check | Result | Evidence |
| --- | --- | --- |
| Definitions, persisted steps, alternatives, defer, late and replay | PASS | cargo test --locked -p rg-abilities -p second-bell |
| Phone returns, companion commands, regroup, dispatch and combat unit tests | PASS | npm test |
| Main and alternate routes, I3 reload into M05, all eight job outcomes | PASS | node qa/phase1-field.mjs after building the WebAssembly package. Uses checkpoint placement, checks collision and sight at each approach and simulates escort and cart movement separately. |
| District waves, map and inventory | PASS | node qa/campaign-integration.mjs, node qa/story-map-audit.mjs, node qa/field-wasm.mjs |
| Chromium input smoke test | PASS | Local Playwright harness with drawing disabled and audio unavailable. Dispatch skip, pack, save and reload, both scripted opening routes to M03, switching to S01, accepting and resuming M03. |
| Shipping renderer, final cast rigs, audio approvals, subtitle sizing, human timings, performance, offline Windows installation | UNTESTED | Requires production review. New fixtures are procedural staging. The new exchanges are captioned. No new voice recordings or final Blender performances are included. |

This review covers progression. It does not certify a release build or the authored playtime targets.

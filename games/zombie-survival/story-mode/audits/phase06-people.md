# Phase 06 · West Road people and companions

Baseline 94c61e9 had fixed facing, a root-mounted case, a single expiring caption and direct waypoint steering. The 9/10 release gate remains open for all twelve items.

## DONE · Browser implementation and fixture checks

During the escort after the hatch and before the pad, use 1 Wait, 2 Come, 3 Cover door or 4 Return. Return uses the clinic hatch as a provisional refuge. The encounter stores one position and rally point for Inez. The opening still owns story progression and inventory. The local map marks stationary orders.

Run npm ci and npm test in story-mode. The P06 suite checks 30 clinic runs with a temporary barrier on flat terrain, bounded displacement, a round trip, order reloads, 20 interruptions, witnessed fear and relief, three schedule days, 30 firing lanes and synthetic voice timing. The route fixture disables walkers. The interruption fixture tests the cue queue only.

Run mkdir -p pkg, then blender -b --factory-startup --python-exit-code 1 -P export_cast.py and node qa/cast_p06.mjs. All three generated rigs passed 30 hand-local attachment transforms each. This does not measure hand contact or clipping. The browser adds socket-mounted props, sleeve clip, copper cap stitching, helmet, eye controls, gestures and an injury wrap.

## PLACEHOLDER · Integration limits

- 075–076 have no authorised takes. The voice bank is empty. Each cleared entry needs the stop id, exact subtitle text, approval reference, local url, durationMs and tracks keyed by roster ID with start/end milliseconds and open weights. Silent cues use the simulation cursor.
- 079 and 080 use provisional schedules and isolated tactical decisions. Live contacts remain at mission stations. No armed civilian or new combat reward is introduced.
- 083 uses browser encounter persistence. The shared Rust companion remains at its original Come default. The shared owner needs to expose CompanionState::issue and injury/recovery snapshots to the browser and provide an authored refuge anchor. Injury and recovery flags currently require fixtures.

## NOT DONE · Acceptance

Full WASM traversal, mixed combat and permanent route obstruction trials, multi-sector persistence, authorised voice coverage, phoneme alignment, human recognition panels, near/far inspection, day/night review and the full garment fit matrix remain unverified. No release scores claimed.

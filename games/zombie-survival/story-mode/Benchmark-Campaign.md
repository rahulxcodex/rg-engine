# Second Bell | Campaign benchmark

Use this contract for M02–M40 and for side stories. M01, **Take a number**, is the worked example. Its 45 minutes are a pacing target. An unchecked item is an acceptance test to run on the candidate build. Never inherit a pass from an earlier mission.

## Before implementing a mission

1. Read its campaign scene, the matching row of `plan/master/Critical-path.csv`, the map and encounter specifications, and the previous handoff. Record contradictions in `QUESTIONS.md`. Preserve speaker, wording, story order, unlock conditions and branch IDs.
2. Write the entry state and exit delta. Include location, time, flood stage, equipment, charge, people, previous decisions, optional offers, doors, vehicles and outstanding clues. Mark which facts survive death and which reset.
3. For every beat specify a landmark, a verb, an observable result, an alternate approach where authored, a failure, recovery, and a single commit point. Name each interaction and its save key. Sketch the walkable route before placing art.
4. Build in the actual campaign. Keep progression in the Rust host, distance and line-of-sight checks in field interactions, and presentation in the scene. Run simulation at 60 Hz. Loading, rendering and sound must never advance story state.
5. Bind the real assets, collisions, animations, captions and effects. Record export paths, source licences and any pending approvals. Verify from the shipping entry point with a clean slot.

## Worked route | M01, I1 to I2

| Budget | Player route and required response | Failure and acceptance probe |
|---|---|---|
| A · 10 min | Begin at day-zero dispatch. At 0, 12, 24, 38 and 53 seconds stage the count, quarry light, impact, repeated reach and calls. Cut to day six by 68 seconds. Take pack and badge, hear Lev's PA, use car horn or fire and pass, take the case, meet Inez, tap twice or call. Use smoke or draw the group north and slide the case. | Skip and watch must yield the same spawn. Reject a premature bypass. Taps yield a chalk map. Calling yields the linen clue. Regroup while carrying the case, recover it under intake and resume the same shutter choice. Save after the slide. |
| B · 10 min | Read the cancellation slip. Free Inez at the hatch or pharmacy release. Compare 08 and 09. Lift 09 or check its pharmacy copy. The chip rises, the distant tray bends, R01 unlocks Knock with 100 charge. | Reject 08, remote use, replay and duplicate rewards. Verify Inez joins, the transferred case stays transferred, and V works after restoring. |
| C · 15 min | Lead Inez through parked cars or the drainage dip. Test Wait, Come, Cover door and Return. Sound the second horn to draw walkers and meet at the helipad gap. | Check sight overrides hearing, avoid a teleported crowd after reload, test a blocked doorway and regroup. Record whether Inez actually arrives with her case. |
| D · 10 min | Wind the phone. Hear line one, then use E and Q for two distinct returns. Compare the badge. Read the completion and verify receiver, dry cot, Inez at I2 and M02 at Deni's board. | Repeat one line and attempt early confirmation. Save after one return. Restore and finish in reverse order. Verify one reward each and no automatic M02 completion. Check S01 availability separately. |

The timing targets include exploration and learning. Record three fresh human runs per route, including time per beat, deaths and time lost looking for prompts. Investigate median times outside 80–120% of the target. Add meaningful play where a beat is thin. Never stretch it with forced waits.

## Acceptance checklist for each mission

Copy this section into the mission's review. Each checked row requires a build ID and reproducible evidence.

### Story and navigation

- [ ] A clean start or prior mission save enters the right location with the right people. Watch and skip every skippable scene.
- [ ] A first-time player can identify the next action from the environment and journal. Local map, objective marker, distance, direction and interaction agree on both routes.
- [ ] Perform every beat in order. Attempt future, duplicate, out-of-range and through-wall actions. No journal button, practice route, map or vehicle bypasses the quest.
- [ ] Match exact dialogue to its subject and branch. A danger interruption resumes without missing or repeating lines. Mute and pause preserve progress. Test subtitles at 1280×720 and 1920×1080.
- [ ] Confirm every clue is learned before use. Preserve later reveals, including the inaudible edit until M22. Advance flood only on story commitments.

### Encounters and recovery

- [ ] Exercise every authored combat, diversion, stealth and alternate access route. Record ammunition, charge and enemy state before and after. Test low supplies and zero charge.
- [ ] Telegraph each attack visually and audibly. Verify interruption, cover, dodge, damage, death and retry. No permanent lockout after a missed throw, dropped item or blocked companion.
- [ ] Verify companion orders, doors, narrow passages, occlusion, return and destination. An absent companion cannot silently satisfy a required escort.
- [ ] Save before and after each commit, during an encounter and midway through a multi-part interaction. Quit completely and restore. Compare inventory counts, enemy goals, people, decisions, clues and mission ID. Test older slots and damaged-slot fallback.
- [ ] Test all mutually exclusive outcomes from separate saves. Verify the next mission reacts to each, optional content remains reachable when intended and completed rewards never duplicate.

### Assets, performance and shipping

- [ ] Inspect approach, close view and return trip in daylight and low light. No missing textures, floating props, obvious clipping, invisible blockers, unlabelled placeholders or unloaded critical models.
- [ ] Verify audio rights and listen to each take in context. Check speaker attribution, action audibility, mute, subtitle timing and no overlap with menus. Keep unapproved takes out of release packages.
- [ ] Profile a cold start, busiest fight and district transition on documented target hardware. Record resolution, preset, GPU, VRAM, peak RAM, median and 95th-percentile frame time. Proposed low preset gate is 30 fps at 720p with p95 ≤ 33.3 ms on the project's 2 GB VRAM target. Record actual measurements.
- [ ] Run automated checks below, then complete the route manually without developer controls. Capture entry, one alternate, one recovery, completion and restored handoff. Report test scope accurately.
- [ ] Install the exact Windows x64 artifact offline as a standard user. Launch from Start, play, save, exit, relaunch, restore and uninstall. Verify no development server dependency, no missing licences, no deletion of saves or unrelated files. Record hash, signature status and release location.

## Reproducible checks

From repository root with the pinned toolchain and LFS assets available, follow the story-mode README for prerequisites.

```sh
cargo test --locked -p rg-abilities -p second-bell
cd games/zombie-survival/story-mode
sh build.sh
npm test
python3 -m http.server 3100 --bind 127.0.0.1
```

From a second shell in story-mode with Playwright and Chromium installed, run the following.

```sh
node opening.cjs
node qa/field-wasm.mjs
node qa/story-map-audit.mjs
bash installer.sh
```

The opening traversal combines UI startup and restore with scripted world movement and host interactions. It cannot certify timing, acting, live input through every fight or Windows compatibility. For later missions add an equivalent traversal with the actual preceding save, replay both outcomes and keep the M01 regression.

## Decision record

Record mission, revision, build hash, tester, hardware, entry save, route, expected outcome, observed outcome, evidence path and defect owner. Use PASS, FAIL or UNTESTED for each row. Mark genuinely inapplicable checks with a reason. Any progression bypass, lost save, missing required asset, crash or unresolved rights issue blocks release. A successful export alone never closes a review.

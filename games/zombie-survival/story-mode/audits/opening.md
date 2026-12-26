# Opening quality review

The comparison starts at `05f7ef3` and covers the two main quests in the browser valley. Scores are engineering judgments. Zero indicates missing gameplay, five a playable first pass, eight polished and tested content, and ten production acceptance on target hardware. The duration targets are design goals.

| Check | Before | Now | Evidence and remaining work |
|---|---:|---:|---|
| Fresh start and mission order | 0 | 8 | Separate story entry and slot. Eight beat transitions require ordered, nearby actions. Generic journal confirmation cannot skip them. |
| Map and navigation | 4 | 6 | Added the approach road, signs, parking spur, drainage dip, service annex, grounded line and three garden stops. The long run still needs more authored scenery. |
| Dispatch and storytelling | 1 | 5 | Skippable 68-second booth sequence, captioned calls and on-screen dialogue. The cuff, impact and dispatcher performance still need cinematic work. |
| Inez, Deni and ladder worker | 0 | 5 | G06 bodies, joint motion, Inez escort with case and Deni roof recovery. No facial performance, full routines or bespoke motion capture. |
| Threats and player response | 1 | 6 | Ten P5 walkers across three encounter areas. Sight, sound, attack windup, damage, rifle, reload, shove, smoke and Knock. Pathfinding around complex obstacles remains basic. |
| Decisions and recovery | 1 | 6 | Taps or call, smoke or bay, pharmacy or hatch, wrong-band rejection, raise or crawl, diversion or attic. The case stays in quest inventory until passed. There is no separate lost-case search. |
| Persistence | 3 | 7 | Inventory, NPC records, combat state and choices saved with travel. Save restoration exercised after each interaction. Reloading during dispatch restarts the scene. |
| Visual and sound feedback | 2 | 5 | Rigged models, weapon recoil, pulse markers, danger warning, captions and local effects. Some fixtures use simple meshes. Speech is text only. |
| Pacing | 0 | 3 | Separate phone returns and speaker test and salvage steps add investigation between encounters. The reference targets of 45 and 55 minutes need much more encounter and investigation content. |
| Performance | 4 | 4 | Batched roadside geometry, tile-based road streaming, a 3 × 3 terrain window on software WebGL and fewer repeated state reads. Software WebGL is slow. Cold load, frame budgets and GPU memory still need profiling on target devices. |
| Independent regression coverage | 1 | 7 | New Rust progression tests, combat tick tests and Chromium traversal checks. Controller, touch and extended human playtesting remain open. |

## How to verify

1. Follow the build instructions in the [story README](../README.md). The browser checks use a fresh Chromium context on port 3100.
2. Run `cargo test --locked -p second-bell` and `node --test encounter.test.mjs`. The new checks include wrong-order and remote actions, duplicate rewards, dodge timing, active reach interruption, cover, finite hearing, reload, charge, distinct phone returns, speaker state and deterministic replay.
3. Run `node opening.cjs`. The first part drives keyboard movement, interaction, save and page reload in the actual WebGL host. The remaining checks walk two paths using the WebAssembly host and collision model, with a separate route search and no checkpoint position edits. They verify the normal route and the recovery route, including the pharmacy, both plate grants and a single R01. This does not exercise every interaction through a rendered keyboard session.
4. Run `node clinic.cjs` and `node valley.cjs` to verify the practice room, survey, vehicles and later journal.

## Production follow-up

- Rehearse the full route with new players. Record time spent navigating, solving and fighting before expanding the short beats.
- Replace remaining proxy props and the simple booth arm. Author voice performances, facial animation, case handoff and roof rescue.
- Profile cold start and sustained combat on a representative GPU. Check frame time, texture memory, clipping and adaptive detail at both clinic entrances and I4.

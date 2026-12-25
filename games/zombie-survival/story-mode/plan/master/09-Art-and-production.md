# What the repository contains

> Static audit   /   rahulxcodex/rg-engine   ·   main f8abb93   ·   codex/deadzone-production b564959

The main snapshot has 232 tracked paths, engine libraries, a reference room and a Deadzone realism proposal. The separate production snapshot has 333 tracked paths, including the restored game, generators, review captures, asset catalog and Windows packaging target. Use the production snapshot as the game baseline. The recovery warning in the older planning document predates this branch.

## Current production handoff

The following audit is historical. The current game folder also contains [Blender masters](../../../blender/masters/). Check those and work in progress before commissioning replacements. See [Resonance production requests](10-Resonance.md#what-to-prove-at-the-clinic) for the proposed chip, cuff, audio cues and interface work. They are separate from the original 60 inventory icons. Defer global and game-only classification until the [asset review](../../../../README.md#asset-ownership).

## Results from the production tree

| Checked | Finding | Decision |
|---|---|---|
| art/deadzone/inventory.json | All 39 entries exist with matching byte counts. All marked candidate, all reviewers unassigned. Fourteen corresponding WAV masters are present. | No missing listed export found by path or size. Assign a reviewer and confirm commercial rights per record. Matching sizes alone cannot prove identical content. |
| web/outbreak/assets | 40 files. 12 GLBs, 12 JPEGs, 14 Ogg files, one HDR and one PNG. The extra file is carbine.glb. | inventory.mjs lists ar30-v1 as the equipped rifle. Keep the legacy carbine separate and verify intent before retiring it. |
| GLB structure | Checked binary headers and JSON arrays. Blender exporter metadata on all twelve. Only ar30-v1 and walker-v1 declare skins, one 12-joint skin each. No embedded animations, images or texture objects in any GLB. | The client supplies procedural motion and external environment maps. Budget authored clips and object-specific textures. Check them in motion before approval. |
| Authoring sources | models.py, rigs.py and clinic.py are tracked under scripts/outbreak. No tracked .blend scene in either inspected tree. | Preserve generators as baselines. Establish editable masters and a shared render studio. A private art library outside these snapshots was not assessed. |
| Gameplay geometry | world.js builds houses and cars procedurally. game.js 212–265 uses four pickup GLBs and creates proxy shapes for other supplies. | Replace selected foreground geometry in stages. Use proxies for blockout and distance. Supply five remaining core pickups and the rendered HUD set. |

## Limits

Asset-audit.csv records every file, bytes, source and model structure. Counts use unique mesh definitions, so a mirrored limb drawn twice affects runtime cost differently. No build, gameplay session, listening test, high-end render or hardware benchmark was performed for this audit. Reviewed the existing evidence image, source and catalog. The separate Chromium event check tested mouse behavior only.

# Triage every Blender export

All counts are triangles across unique mesh definitions. All eleven listed GLBs have a single catalog LOD. Materials use numeric factors inside the files. The plan below assigns each candidate a use and a visual acceptance check.

| Existing asset | Proposed Blender job | Review at gameplay distance |
|---|---|---|
| ar30-v1 · 12,160 | Retain sockets. Rebuild glove topology, articulate all digits, add a second magazine, worn metal and woven strap. | Match grip, 87-tick action and ADS center in a narrow doorway. |
| breacher · 13,836 | Rig support hand, slide, detachable box, fore-end, port and sight. | Pump clears the palm. Reload reads differently from AR. |
| sidearm · 10,348 | Separate slide, lock, magazine, trigger and thumb action. Use the common glove master. | Empty versus partial state reads at 65 ticks. |
| carbine · 11,976 | Outside live catalog. Retain for reference only pending owner decision. | No duplicate loadout or duplicate packaging. |
| walker-v1 · 8,872 | Retopologize continuous body, add finger, face and foot controls. Author additive directional impacts. | Foot drift under 3 cm in the planted portion. Head hit volume follows the pose. |
| infected · 8,128 | Retain legacy test. Sculpt a narrow runner and a broad armored brute with separate movement sets. | Identify each by outline at 30 m without coat color. |
| door-v1 · 4,136 | Keep enamel frame. Add leaf, latch, worn plate, moving hinges, damaged variant and simplified collision. | Both clinic exits pass from both directions while a walker pursues. |
| medkit-v1 · 2,256 | Bake molded seams, clasp, seal and sterilization sticker. | Closed and spent versions differ at 3 m and in the belt. |
| pack-v1 · 4,304 | Add stitched canvas, compressed folds, straps, buckle rig and open state. | Contact on slope. No floating straps or clipping on pickup. |
| ammo-v1 · 1,012 | Fold real carton edges. Add open flap, label and empty insert. | Readable fill state and no shimmer through mips. |
| smoke-v1 · 1,076 | Preserve size. Add pull ring, seam, label and separate lever. | Recognizable beside frag and stun without color. |
| rain-v1 · 448 | Keep footprint. Bake feather mask, wet roughness transition and a subtle splash ring. | No visible oval edge or wet patch underneath cover. |

# A high-end Blender pipeline

## From editable source to the screen

1 · Assign a stable ID, artist, reviewer, scale, license record and target platform. Keep a versioned Blender master, shared rig and texture sources apart from generated files. Suggested paths are art/deadzone/source, art/deadzone/previews and the existing web/outbreak/assets export area. Pin the production review’s Blender 4.3.2 baseline for comparisons. Do not let a prototype generator overwrite a signed-off export.

2 · Block out at 1 unit per meter, camera height 1.62 m. Set pivots at real hinges, steering stems, floor contacts and grip points. Approve silhouettes, swing clearance and collision before sculpting. Model a high-resolution reference, retopologize, unwrap, bake normals and ambient occlusion, then paint wear from use. Keep direct light out of base color. A handle wears at the thumb, a roof below the downpipe.

3 · Export glTF 2.0 binary with meter scale, axes converted once, unit transforms, named sockets, baked deform bones and clips. Base color and emissive are sRGB. Normals, occlusion, roughness and metallic remain linear. Use separate collision, interaction anchors and physical surface IDs. Supply a shared rig pose, event list, proxy and preview turntable for review.

| Asset class | Starting LOD0 / LOD1 / LOD2 triangle ceilings | Textures to try |
|---|---|---|
| First-person arms and equipped gun | 65k / 32k / world proxy 6k | 2K hands and 2K weapon. Test optional 4K desktop. |
| Named survivor or lead infected | 48k / 20k / 6k | 2K head and wardrobe. Share background clothing trims. |
| Crowd member | 18k / 7k / 2k | Shared 1K atlas and reusable normal detail. |
| Drivable vehicle with interior | 75k / 28k / 6k | 2K finish, 2K interior and shared rubber. |
| Searchable object or wall module | 6k / 2k / 400 | Trim sheets or 512–1K. Keep distinct pickup outlines. |

4 · Validate GLB plus skins, clips, bounds, names and dependencies. Compare Blender and runtime under a neutral rig, wet noon and dusk. Stage KTX2 and compressed meshes only after decoder, fallback and offline verification. Test simplification by screen coverage with hysteresis. Never simplify cover, collision, muting surfaces or usable handles out of existence.

# Light, sound and readable danger

## Art direction

Keep the valley’s limestone silhouettes, damp asphalt and worn enamel. Frame the clinic’s green cross through the broken car window. Carry orange only on rescue routes, with a double stripe and arrow as redundant marks. Let materials vary in roughness before adding dirt. Warm occupied windows against cool wet streets. Give abandoned rooms a direction of escape through wet prints, open drawers and cleaner patches behind moved furniture. Distant ridges soften in haze. Keep the nearest attacker readable in front of any background.

Use overcast, cold dawn, sodium dusk and moonlit rain as the four review looks. Give the sky, weapon and room a shared exposure reference. Keep adaptation below the point that hides the door for a full second. Rain darkens exposed ground, drips from gutters, beads on glass and softens outside noise. Footprints persist briefly on mud and tile. Sunlight and moving bodies cast live shadows on High. Bake indirect light in static rooms. On Low retain contact shadows, selective lamps and all danger silhouettes.

## The sound lead

Every signal has a physical source, a caption and a visible or tactile partner. The first bell is an electronic call, the second is metal struck by hand. Never turn the difference into a hearing test. Use a square pulse for the first and two round marks for the answer. At M39 silence the entire PA bus while keeping footsteps, speech and wind.

| Family | Record or commission | Playback and test |
|---|---|---|
| Human | Cast, effort, radio-filtered alternatives, market chatter, winter whispers | Keep dialogue clear under attacks. Gate repeats and respect interrupted lines. |
| Infected | Three takes per idle, alert, attack, impact and fall for each common type. Custom boss sets. | Reserve voices for nearest attack, main call and urgent ally. Cull distant repetition first. |
| Gear | Separate indoor and outdoor weapons, dry, bolt, seat, cloth, reload, tool strikes and belt use | Drive by accepted action and contact. Cancel old cues on swaps. |
| Buildings and fleet | Wood, tile, broken glass, rain tin, hinges, locks, engine states, cabin filtering and tire surfaces | Route through open portals. Closing a door changes high frequencies. Horn reaches the same crowd it audibly alerts. |

Keep separate speech, threat, ambience, interface and effects levels. Provide night mix and reduced ringing. Test ten left/right approaches and ten indoor/outdoor shots. Target eight correct per group, then retest under fire. No audio production is part of this delivery.

# Making a campaign viable

## Respect the current architecture

Use the production Three.js and WebGL 2 presentation and fixed 60 Hz Rust survival rules through the existing WebAssembly boundary as the starting point. Keep game.js responsible for input, world contacts, motion and effects. Extend the authoritative rules for inventory, throw commitment, persistent story facts and rewards. Review the separate engine story and asset libraries for reuse. The native wgpu reference room does not establish that they are integrated with Deadzone.

## Save and restore

Use three manual profiles, a ring of three checkpoint saves, one protected pre-departure slot per profile and an independent ending album. Store a version, current mission beat, world time, weather, active district, actor and vehicle state, seat IDs, decisions, certificates, dialogue history, gear, item ownership, consumed grants, container remnants, crowd moves, interior changes and action clocks. Keep settings and survival records separate.

Write a full valid checkpoint before replacing the old pointer. Validate the new record and preserve the last readable version on failure. On constrained storage, offer export or cleanup before departure. Offline profiles must load without a network. Associate an action and its inventory mutation with one saved event. On restore place Lev on a safe anchor, clear raw inputs and reconstruct objects before giving control back. Make the M38 snapshot read-only until the player deliberately replaces it.

## Rendering and distribution targets

| Target from existing review | Proposed acceptance check |
|---|---|
| RTX 3060 desktop · Chrome and Windows package | 1080p High. Warm p95 frame interval ≤16.7 ms, three runs, 18 nearby infected, smoke, open doors and rapid fire. Compare dense interiors and vehicle travel. |
| Pixel 7 · Chrome | 720p internal Low. Warm p95 ≤33.3 ms over 15 minutes. Record device temperature, power, touch misses and memory. Retain telegraphs and interactions. |
| Offline | Keep standalone survival. Test local campaign district packs and a versioned manifest in the Windows package. Browser installation checks storage before downloading. Document space and missing-pack recovery. |

The existing review’s short software-rendered stress runs reported 400.6–435.4 ms p95 intervals at 550 × 309 Low. They do not predict the target devices. Profile real hardware. Reduce distant shadows, geometry, overdraw, foliage and reflection updates before resolution. If still over budget, hold the expansion and revise residency with measured data.

# What to build first

| Stage and owner | Output | Pass condition |
|---|---|---|
| 0 · Design and QA | Pin b564959 for comparison. Record aim, reload, throw and touch traces. Inventory existing art. | Reproducible control cases and a named reviewer per asset family. Keep the current survival run available. |
| 1 · Gameplay and animation | One input path, authoritative reload, safe throw gestures, three authored reload sets and nine rendered pickup icons. | All priority cases pass on mouse and physical touch. Review interrupted actions at 0.25×. |
| 2 · Art and level design | West Road clinic, parked hatchback, one I4 home, one live PA pair, Inez, walker, rain and matching sound. | A new player can find the medkit, use both doors, move a crowd, search the car and tell whose house it is without prompts. |
| 3 · World and tools | Nine adjoining sectors, save round trip, 500 m vehicle test road, wet lighting and shelter loop. | No lost objects, duplicated grants, visible streaming gaps or collision changes on three round trips. Hardware budgets reviewed. |
| 4 · Narrative and systems | M01 through M08 with S01–S06, Conductor, yard, automatic beat saves and an eight-hour timing review. | Finish with every side story skipped and then completed. Confirm branch callbacks and death recovery. |
| 5 · Content teams | Produce II–V by district. Each batch includes residences, gear, a threat, accessible signals, witness dialogue, weather, secrets and a return visit. | Story reachability, art kit, device and timing review after every act. Budget work from accepted assets per day. |
| 6 · Release QA | Whole game, offline recovery, ending album, credits, legal notices and localization. | Zero known progression blockers. Test all endings, fresh profiles, long sessions, interrupted writes and every optional hunt. |

## Release matrix

Run all eight LINE / BRAKE / WITNESS combinations. Only the all-true route enables the cable. Test both sources for each flag, redundant completion, no side jobs, late resolutions, a save before each decision, every paired choice and repeated attempts. Check resident and worker totals at each ending. Confirm that menu skip stops on decisions. Review subtitles at double size, a muted run and a run without color cues.

The scope is a design target. Set staff, calendar and cost from the first complete hour, accepted actor-days and measured art throughput. No timetable or platform performance can be guaranteed from the current repository.

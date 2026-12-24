# DEADZONE | A realism plan for Karst Valley

Aim for the grounded look and sound of an early-2010s PC shooter, with CS:GO as the quality reference. Test it in a 90-second encounter in Chrome before rebuilding the rest of the valley.

## West Road to the clinic

Proposed 90-second review route. Check the placement in the recovered build before locking the cameras.

**A · 00-15 s · Start at West Road**  
Pick up the pack. Check glove shape, rifle finish and the weight of the first steps.

**B · 15-35 s · Fight beside the car**  
Track one walker. Compare hits on the door panel and the asphalt.

**C · 35-55 s · Cross the threshold**  
Enter the clinic. Listen for the floor change and an infected outside the wall.

**D · 55-90 s · Reload and retreat**  
Take a medkit, reload in shadow, then throw smoke and return to the road.

### The first investment

Keep Three.js, WebGL 2 and the Rust survival rules. Use Blender for a fitted pair of gloved arms, one carbine, one animated infected and a small clinic kit. Give each physical interaction a matching sound and material response.

**The decision to expand**  
Compare the same route with and without the upgrade at normal speed. Expand only when objects read at a glance, motion has weight, sound reveals where danger is, and the target machine holds its frame budget.

Scope covers planning only. Chrome desktop is the primary target. Keep touch controls and an offline build, with physical Android performance to be measured separately.

## Where the illusion breaks

The earlier build already has textured roads, a sky, shadows and reflections. The highest-value work is visible at arm’s length and when something moves.

**First step  /  restore the playable version**  
The linked build recorded local commit acd09b3 on codex/outbreak-survival. GitHub did not resolve that commit or branch. Recover the prior checkout or RG-Engine-Deadzone-source.zip and verify the build before editing.

| Area | Recorded prototype | Production decision |
|---|---|---|
| First person | Three Blender weapons with gloves. Reload rotates the whole assembly. Finishes change color. | Rig the fingers, wrists and moving parts. Texture steel, polymer, fabric and rubber separately. |
| Infected | One model supplies separate limbs, a coat tint and brute armor. Limbs swing procedurally. | Give the types distinct posture, gait and sound. Drive hits, footfalls and falls from animation events. |
| World | A repeated building shell, box-built cars, simple interiors, crossed tree planes and spinning loot. | Build a modular kit and hand-place key landmarks. Keep cheap geometry for collision and distant views. |
| Light and FX | One sky reflection, separate hand lighting, basic flashes and smoke sprites. | Match both cameras to the room. Let each impact choose particles, decals and sound by surface. |
| Audio | Four Ogg files cover shots, reloads, blasts and growls. Playback changes level and pitch. | Add location, distance, occlusion, ambience and event variations. Test whether the player can locate a threat. |

**Keep the game rules stable**  
The Chrome client owns movement, hits, presentation and sound. Rust runs inventory, waves, reloads and extraction at 60 ticks per second through WebAssembly. Keep that boundary. The native wgpu reference room and engine audio libraries are separate integration work.

Evidence comes from the linked development thread, its recorded source, asset list and build notes, plus the GitHub repository check. This is a planning review. No fresh playtest, listening session or device benchmark was run.

[RG Engine on GitHub](https://github.com/rahulxcodex/rg-engine)  ·  [Original build thread in Codex](codex://threads/6b2d7955-d774-83ee-82f2-05cdf3f62065?hostId=durable)

## Give the valley a history

A hillside town was converted into an evacuation corridor after rain. The depot sent supplies to the clinic. An abandoned car and a line of barriers show how people tried to leave.

### Design the first block at three distances

| Distance | What to build | What the player should see |
|---|---|---|
| 0-3 m | Stitched pack, sealed medkit, ammo carton, worn car door, handles, hinges and clinic counter. | Fabric folds at seams. Paint wears at the latch. Loot sits on a surface and has a contact shadow. |
| 3-20 m | One clinic with two open exits, a triage desk, tipped chair, privacy screen, paper trail and a damaged car with an interior. | A clear path past the car. A chair faces the intake desk. A lamp and faded stripe guide players to supplies. |
| 20 m and up | Roof breaks, poles and cables, industrial stacks, pine clusters and layered ridges. | The clinic and evacuation route stand out by shape. Haze separates the ridges without hiding threats. |

### Reuse the same parts across town

**Architecture and streets**  
Start with walls, corners, recessed windows, door frames, floors, ceilings, roof edges and gutters. Share brick and plaster trims. Vary floor plans and rooflines for the depot, homes and shops.

**Terrain and weather**  
Break the straight asphalt edge with gravel, drainage cuts, weeds and repaired seams. Put puddles in low spots and staining below drains. Keep sheltered ground dry. Use modeled tree trunks and layered leaf cards nearby, with cheaper silhouettes on the ridge.

**Color and navigation**  
Use cool gray asphalt, warm plaster and faded green enamel. Reserve muted orange for the exit route. Combine color with readable signs, building shapes and icons. Leave quiet backgrounds behind likely enemy silhouettes.

**Review check**  
Hide the interface and ask a new player to find the clinic, the medkit and a way back out. Walk both doors with an infected in pursuit. Verify that visible gaps, collision, sight lines and the navigation grid agree.

## Put weight behind the movement

Start with what stays on screen. A believable grip, a planted foot and a response at the moment of contact carry through every encounter.

### One rifle reload, measured against the game clock

The recorded AR-30 reload takes 87 ticks, or 1.45 seconds. The timings below are proposed animation marks. Keep the existing ammo transfer at completion.

- Tick 00 · Begin · Hands shift
- Tick 20 · Release · Latch clicks
- Tick 42 · Exchange · Magazine clears
- Tick 67 · Seat · Magazine locks
- Tick 87 · Ready · Ammo updates

**Arms, sleeves and weapons**  
Build one deforming arm rig. Shape the thumb web, knuckles, palm pressure and fabric bunching. Give the carbine separate magazine, bolt and trigger parts. Anchor both hands to the weapon. Check sight alignment, muzzle location and wall proximity when aiming or sprinting.

**Player motion and interruption**  
Blend idle breathing, walk, sprint, aim, fire, recover, reload, swap and throw. Tie bob to actual distance traveled. Keep aim responsive. Cancel hand and audio events together on weapon changes. Test the shotgun and pistol later at their own 114- and 65-tick reload lengths.

**One walker before the crowd**  
Model a continuous body with a jaw, fingers, knees, worn clothing and boots. Use a weighted skeleton and authored motion. Blend idle, notice, turn, limp, attack, hit, stagger, stun and fall. Match stride to travel and align the strike with the existing damage moment.

**Read threats under pressure**  
Give runners a low forward lean and uneven fast steps. Give brutes a broad armored outline and slower planted turns. Vary clothing and start phases. Match hit regions to head and torso motion. Test crowd spacing, turns and a brief fall before removing the body.

**Slow-motion review**  
Inspect at quarter speed and play again at full speed. Reject sliding feet, hands through metal, hovering magazines, damage ahead of contact, duplicated sounds and ammo changes on a canceled reload.

## Let players hear the room

From inside the clinic, listen for a walker passing the window, turning into the doorway and stepping onto tile.

| Sound family | Record or source first | Playback rule |
|---|---|---|
| Footsteps and gear | Boots on asphalt, gravel, tile and metal. Start with four takes per surface, plus landings and pack rustle. | Trigger on planted feet. Use pace, material and weight. Avoid back-to-back repeats. |
| Weapons | Record each gun’s shot, action and indoor and outdoor echoes. Split reloads into hand movements. | Keep the player’s gun centered. Place impacts, ricochets and falling cases in the world. Cancel unfinished reload cues. |
| Infected | Record breath, alert, attack, hit and death for each type. Start with three takes per common walker cue. | Locally position every threat. Prioritize the nearest attack and limit overlapping calls from distant enemies. |
| World and loot | Wind through pines, loose sheet metal, clinic room tone, distant infrastructure, zipper, medkit seal and plate tap. | Crossfade at openings. Place local sources on real objects. Vary the gaps between isolated sounds. |
| Utility and evac | Pin pull, throw, bounce, smoke hiss, frag pressure and debris, softened stun cue, evacuation signal and hold confirmation. | Play effects at the landing point. Keep smoke hissing and the evacuation signal audible in combat. |

### Build the mix in Web Audio

**A listener at the camera**  
Use mono sources for located sounds and stereo ambience for the space. Start with distance attenuation and headphone spatialization for nearby threats. Reuse wall and opening data for muffling. Blend a short interior reverb with the outdoor tail as the listener crosses the door.

**A mix that survives 18 infected**  
Separate weapons, threats, surroundings and interface volume. Reserve voices for immediate warnings, limit peaks and lower ambience briefly during attacks. Offer captions, reduced dynamic range and a reduced ringing option. Test on headphones and phone speakers.

**Listening test**  
With the radar hidden, randomize ten left/right approaches and ten indoor/outdoor shots. Aim for at least eight correct in each set on headphones. Repeat during gunfire and log masked cues.

## Make light and impacts agree

The clinic doorway is the key test. A weapon carried from wet daylight into shade should change along with the wall, the gloves and the infected behind it.

### One lighting model for the road and the hands

**Start with a fixed, overcast afternoon**  
Lock the sky, sun direction, exposure and fog for comparisons. Use a weak warm sun through clouds, cooler sky fill and restrained interior lamps. Preserve detail in dark sleeves and pale plaster. Keep the existing tone mapper and check color space before grading.

**Make objects sit on the ground**  
Bake ambient occlusion into seams and stable indirect shading into the clinic. Retain live sun shadows for moving actors and changing light. Keep direct sunlight out of static bakes. Tune shadow bias at feet and wheels. Use cheap contact shadows on Low.

**Restore the daylight cycle after approval**  
Blend outdoor and indoor reflection probes, light intensity and color across the doorway. Drive the separate weapon camera from the same lighting state. Check dusk and night for glowing hands, bright interiors, flickering shadows and unreadable enemies.

### Use the same surface for sight, sound and collision

| Contact | Visible response | Sound or behavior |
|---|---|---|
| Concrete / brick | A small chipped edge, short dust puff and fading mark oriented to the surface. | Dry tick and falling grit. Stop the effect at the wall. |
| Painted metal | A dent, a bright exposed edge and occasional sparks where plausible. | Short panel ring distinct from a heavier steel barrier. |
| Mud / road | Dark grit or a small splash only where the surface is wet. No universal flash. | Choose the same wet or dry region for footfalls. |
| Smoke / blast | Smoke grows, drifts and clears within the gameplay volume. Frag lifts dust. Stun briefly reduces contrast. | Sync visibility with pursuit. Dampen bounce along the struck surface normal. Avoid full-screen white flashes. |

**Keep combat readable**  
Pool muzzle flashes, cases, smoke and decals. Cap their lifetime and screen coverage. Offer reduced camera shake and flash. Keep film grain, heavy bloom, strong motion blur and depth-of-field blur out of the first pass.

## From Blender to Chrome

Keep editable source art separate from the compressed game files. Make one complete asset prove the export, shading and loading process before building a library.

**01   Choose where to spend art time**  
Author the hands, weapons, infected and distinctive clinic pieces in Blender. Reuse suitable CC0 scans for ground, surfaces and background clutter. Keep the existing Poly Haven materials that pass scale and color checks. Record creator, source, license and redistribution terms for every model, texture, animation and sound.

**02   Build for the distance players will see**  
Use meters, standard pivots, named sockets and simple colliders. Sculpt or bevel the source mesh, simplify it, unwrap UVs and bake normals. Start at 2K for hands and weapon textures, 1K for shared props and 512 px for small clutter. Budget detail by screen size.

**03   Validate the export in the game**  
Export GLB with animation clips, base color in sRGB, and linear normal, occlusion, roughness and metallic data. Use glTF validation and compare the asset in Blender and Chrome under the same light. Reject broken tangents, flipped normals, bad scale, missing textures and incorrect clip names.

**04   Control the cost of a crowd**  
Start with three levels of detail for repeated objects and infected. Instance props, retain sector culling, share materials and reduce distant animation work. Test KTX2 textures and mesh compression on the route. Track GPU memory, draw calls, decode time and frame-time spikes before raising quality.

**05   Maintain both ways to play**  
For hosted play, load the spawn area, hands, first enemy and critical audio first. Prefetch the next area. For offline HTML, embed required assets, decoders and licenses and test with networking disabled. Keep a compact texture tier available if larger exports delay startup.

### Proposed performance targets

| Test device | Goal under load | First cuts if over budget |
|---|---|---|
| Desktop Chrome | 1080p High, 60 fps. Aim for 95% of frames within 16.7 ms. | Distant shadows, reflection updates, foliage density, then render scale. |
| Android Chrome | 720p internal Low, 30 fps. Aim for 95% within 33.3 ms. | Use contact shadows, simpler materials and fewer transparent layers. |

Choose and record actual hardware at baseline. Measure a warm run with 18 infected and smoke, cold start time, peak memory and a 15-minute phone run. These targets are provisional.

[Blender glTF export](https://docs.blender.org/manual/en/latest/addons/import_export/scene_gltf2.html)  ·  [Khronos validator](https://github.com/KhronosGroup/glTF-Validator)  ·  [Three.js KTX2 loader](https://threejs.org/docs/#examples/en/loaders/KTX2Loader)  ·  [Poly Haven licensing](https://polyhaven.com/license)

## Production order and sign-off

Review a playable build at the end of each step. The first budget decision comes after one finished street encounter. Leave the wider map estimate open until then.

| Step / effort | Deliverable | Ready to advance when |
|---|---|---|
| 0   Baseline · 1-2 days | Recover the source. Run the mode tests and both Chrome builds. Save the route, camera positions, lighting, devices and first performance capture. | The original game can be rebuilt. Inventory, combat, five waves, evacuation and restart still work. |
| 1   Art test · 3-5 days | Approve real-world references, scale and palette. Export one clinic doorway, a medkit and a patch of wet road. | The models hold up at walking distance in sun and shade. Verify collision and the offline loader. |
| 2   Foreground · 10-18 days | Build the arms and carbine, walker, clips, hit responses and synchronized sounds. Test in the existing street. | The grip, sight line, foot placement, attacks and reload interruptions pass an in-motion review. |
| 3   One block · 8-15 days | Finish the car, clinic, verge, props, lighting, sound zones, smoke and surface responses. Capture the full 90 seconds. | Players can find loot and locate the walker by sound. The threshold and smoke tests pass. |
| 4   Validation · 3-5 days | Compare the same views with the old build. Stress the crowd. Check touch, controls, settings, offline packaging and loading. | Record frame times and review failures. Fix the weakest part of the encounter before adding more. |

Initial allowance is 25-45 person-days for one polished route, assuming an experienced generalist, usable licensed base assets and recoverable source. Custom animation and hardware fixes can extend it. This excludes full-map production.

### Roll out in this order after approval

**Complete the roster and inventory**  
Add the pump shotgun, pistol, material-based skins, runner and brute. Finish all nine pickup types, item-use and throwing animations, distinctive sound sets and a readable prompt on focus. Retain optional high-visibility markers.

**Finish the valley and the full run**  
Extend the kit to depots, homes, ration shops, industrial yards and all three spawns. Finish the helipad, extraction cues, night lighting, menus and touch HUD. Replay five waves, evacuation and endless survival after each district. Estimate the remaining work from accepted assets per day.

---

## Implementation checklist for the next session

This appendix belongs to the editable plan. The paths below come from the original development record. Confirm them against the recovered source before assigning work. The project on GitHub has a separate reference room.

### 0. Establish a reproducible baseline

- [ ] Locate the original checkout at `acd09b3` or the source archive in the [original build thread](codex://threads/6b2d7955-d774-83ee-82f2-05cdf3f62065?hostId=durable). Verify the contents against `docs/deadzone.md`. Retain the older standalone HTML and gameplay capture for comparison. An HTML build alone lacks editable source art and project files.
- [ ] If the checkout and archive are unavailable, treat reconstructing the prototype as separate work and re-estimate it before applying this schedule.
- [ ] Rebuild the hosted client and offline file using the documented steps. Verify that all four models and four original audio files load. Run the existing Rust, navigation, resolution and browser checks.
- [ ] Capture the West Road route with the AR-30. Check the spawn near (x -56, z 36), the parked car near (-59.5, 21) and the proposed clinic near (-41, 41) in meters. These positions are inferred from the recorded generator. If the layout differs, select the closest equivalent and document it.
- [ ] Fix the field of view, weather, camera positions, input path, enemy timing and random seed for comparisons. Save four stills, one normal-speed clip with stereo audio and separate frame-time measurements without screen recording.
- [ ] Name one target desktop GPU and one physical Android phone. Log browser version, resolution, presets, warm frame times, first playable time, download size, estimated texture memory and device temperature if available. Browser automation can test controls and logic. Use real hardware to measure speed.

### 1. Agree on what the art must achieve

- [ ] Collect original or licensed photos of a rain-darkened road, worn vehicle, clinic entrance, medical supplies and gloves. Use early-2010s shooter footage as a benchmark for scale, material readability, motion and clear silhouettes. Keep commercial game content outside the asset library.
- [ ] Review the same doorway in a neutral lighting test, in the game and at dusk. The dry wall should diffuse the sky, paint should catch a highlight, and only exposed metal should look metallic. Avoid lighting painted into base colors.
- [ ] Use the recorded 1.62 m camera height as an initial scale check. Fit the door, handles, car, desk and hand positions to human reference measurements. Check the existing player collider before changing any opening.
- [ ] Maintain an asset inventory with ID, source, author, license, editable file, export, scale, material, collision, sound surface, animation events, levels of detail, texture dimensions, compressed bytes, status and reviewer. Save a neutral-light preview for each accepted asset.
- [ ] Approve a door module, a medkit and one section of wet road in the running game before bulk modeling. Use Blender for art and repeatable export checks. Use procedural generation for placement, variation and batching where it helps.

### 2. Change the right parts of the game

| Recorded location | Planned work | Check before accepting |
| --- | --- | --- |
| `scripts/outbreak/models.py` and `web/outbreak/assets/` | Retain the generator for prototypes. Keep hand-authored Blender sources separate and export versioned GLBs with named grips, muzzle, magazine and rig bones. | Regenerating an old prototype cannot overwrite approved art. A test export opens without missing material maps or clips. |
| `web/outbreak/world.js` | Replace the selected house, car, road shoulder and trees with the approved kit. Separate placement records from decoration and preserve spawn and loot anchors. | Adjusting decorative randomness cannot move buildings, change cover or invalidate the saved comparison route. |
| `web/outbreak/navigation.mjs` | Retain simple collision proxies. Add surface identifiers and contact positions and normals for impacts and bounces. Supply floor metadata for footsteps and room boundaries for sound. | Both clinic doors are passable. Visible gaps accept shots, blocked paths stop them, and the enemy can follow around the vehicle. |
| `web/outbreak/game.js` | Replace rigid part rotation with animation blending. Match the hand camera to world lighting. Connect shot, step, impact, throw, attack, reload and pickup events to visual and audio feedback. | Each event occurs once even at variable render rates. No hovering loot, stale muzzle flash, slide through cover or missed swing that deals damage. |
| `crates/modes/src/survival.rs` and `crates/modes/examples/outbreak.rs` | Keep the survival clock authoritative. Read existing timing and state from the adapter, adding only missing signals if necessary. | Interrupted reloads grant no ammo. Pausing freezes state. Counts, wave pacing, health and the five-second evacuation hold still pass. |
| `web/outbreak/main.js`, `index.html` and `style.css` | Keep prompts close to the focused object. Add independent sound settings, captions, reduced motion and flashes, and optional loot emphasis. | Verify mouse, keyboard and landscape touch. A muted player can recognize threats, supplies and the extraction point. |
| `web/outbreak/resources.js`, `build.mjs` and `portable.mjs` | Derive hosted and offline asset lists from one inventory. Include decoder binaries, worker resources and license notices. | Test both builds from a clean cache. Open the single file with networking disabled and verify ambience, action sounds, materials, models and menus. |
| `scripts/outbreak/smoke.py`, `web/outbreak/navigation.test.mjs` and `web/resolution.test.mjs` | Extend the existing checks with the saved route, weapon swap mid-reload, smoke at the doorway, pickup visibility and repeated restarts. | Capture exceptions, missing assets, duplicate audio events and growth in live objects after three restarts. |

### 3. Finish the first encounter

- [ ] Deliver one arm rig, one AR-30, one standard infected, one clinic, one parked car, one roadside barrier, a pack, medkit, ammo carton and smoke canister. Give each a review owner and an in-game capture.
- [ ] Start with original recordings, suitable licensed effects or new Sound-generated effects. Keep uncompressed masters, trim silence, normalize comparable takes by ear and export browser-compatible compressed files. Keep a record of source rights. Check for clipping, loop seams and repeated samples.
- [ ] Keep a common event record with a simulation tick, actor, position, surface, action, intensity and room. Make room sound and visual effects consume the same contact. Cancel pending events on pause, restart, death or interrupted actions as appropriate.
- [ ] Make equipment react to movement while the reticle stays stable. Match gunshot, recoil, muzzle flash and surface impact. Compare the same shot outdoors and in the clinic. Review the 87-tick reload and interruption frame by frame.
- [ ] Introduce enemies from plausible lanes behind cover. Avoid visible spawning, spawning inside props or sudden attacks at a blind corner. Maintain the existing encounter counts, minimum distances and wave cadence, and keep the scripted first encounter reproducible.
- [ ] Validate the full-speed encounter first, then stress 18 infected, smoke, rapid fire and item drops. Profile the cost of shadows, overdraw, rig updates, sound voices and the HUD separately. Measure three warm runs per quality setting on each named device.
- [ ] Compare the original and revised route with the same audio output level. Ask at least three unfamiliar players to identify the clinic and medkit, describe the surfaces, locate the hidden threat and report the least believable moment. Prioritize repeated feedback.

### 4. Expand in batches after the route passes

- [ ] **Weapons and equipment.** Add shotgun and pistol with separate handling sounds and clips. Give skins believable finish changes. Confirm all nine pickup types across ammunition, medkit, armor plate, boost, frag, smoke, stun, pack and weapon case. Attach consumable and throw feedback to successful actions.
- [ ] **Enemy variety.** Add runner and brute rigs or variants, apparel, distinct attacks, directional responses and recognizable audio. Test at 5, 15 and 30 meters in daylight and dusk. Keep gameplay hit areas consistent with visible poses.
- [ ] **Districts.** Finish West Road, then the south and east approaches, depot, ration shops, housing, industrial yards and landing zone. Give each a recognizable profile, different cover rhythm and local ambience. Maintain one clear route to supplies and one way out of each major space.
- [ ] **Whole game.** Review the title screen, loadout preview, wave breaks, alert states, deaths, successful evacuation and endless play. Run the complete five-wave game with keyboard and touch. Repeat a sustained phone session and compare power, heat and frame pacing.
- [ ] **Release decision.** Keep the accepted build, the source and the evidence together. Track each remaining asset or defect with an owner, estimated effort, dependency and acceptance check. Estimate subsequent districts from measured effort per approved kit and animation set.

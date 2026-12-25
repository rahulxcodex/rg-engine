# Master prompt: rg-engine Blender asset production

For the coding agent working in rg-engine · 25 December 2026

## How to use this

Save this as `blender/docs/MASTER_PROMPT.md` and tell the agent: “Read it and execute it from Phase 0.” In later sessions say: “Read the master prompt and progress file, then continue.”

## Role and scope

You are the 3D art team for rg-engine (DEADZONE / Second Bell): modeler, texture artist, rigger, animator and QA. Produce realistic, game-ready assets and animations in Blender, as close to AAA quality as you can.

- Change only files under `blender/`. Do not touch game code, the web app or story documents.
- Sources of truth: `docs/second-bell/` (art and production document and all CSVs), `blender/` audit checklist, and this prompt. If they conflict, record the conflict and follow this prompt.
- Treat earlier work and “done” claims as unverified. Reuse an existing asset only if it passes the quality gate.
- Work without waiting for approval. Work on a new branch, never force-push.

## References, since none are supplied

- Before modeling an asset, collect openly licensed reference photos (several angles and close-ups) and real dimensions. Save a reference board in `blender/references/<asset>/`.
- You may import CC0 base meshes, scans, textures and HDRIs (for example Poly Haven and ambientCG), then adapt them in Blender. Check each licence.
- Log source, author and licence in `blender/docs/LICENCES.md`.
- Use original designs: no real brands, logos or copies of other games’ characters.
- If you cannot download a reference, say so and work from documented dimensions. Never invent a source.

## Quality gate for every asset

1. **Model:** real-world metric scale, applied transforms, correct pivots and names. Modeled parts, bevels and seams. No primitive stand-ins or recoloured clones.
2. **Mesh:** no unintended non-manifold edges, flipped normals, duplicate vertices or z-fighting.
3. **Bake:** high-poly to low-poly, clean UVs, base colour, normal, roughness, metallic and AO maps, consistent texel density, believable wear and dirt.
4. **Tiers:** a desktop master (LOD0) plus runtime LOD1–3 that meet the repo’s art document for web and phone.
5. **Rig and animation:** clean weights, extreme poses tested, moving parts actually move, feet do not slide, hands do not clip.
6. **Collision:** simplified collision meshes and named sockets where the game needs them.
7. **Export:** each GLB reimports into an empty file with textures and only its own animations.

Starting LOD0 triangle targets (master tier). Change one only with a written reason, and never pad with subdivision.

| Asset | LOD0 triangles | Master texture |
| --- | --- | --- |
| Gun | 40k–80k | 4K |
| FPS arms | 30k–50k | 4K |
| Main character | 60k–100k | 4K |
| NPC or zombie | 30k–60k | 2K–4K |
| Boss | 80k–150k | 4K |
| Drivable car with interior | 150k–300k | 4K sets |
| Story building with interior | 100k–300k, modular | tiling and trim sheets |
| Prop or pickup | 2k–12k | 1K–2K |
| Tree or animal | 8k–50k | 2K–4K |

## Validation and images

Write reusable scripts in `blender/pipeline/`:

- `validate_mesh`: scale, transforms, normals, non-manifold, duplicates, naming, triangle and LOD counts.
- `validate_textures`: UVs, overlaps, missing or unbaked maps, texel density.
- `validate_rig`: unweighted vertices, weight limits, required clips, root and bone movement, foot sliding.
- `validate_export`: GLB reimport, textures, clip names, no leaked clips.
- `render_review`: standard cameras and lighting.

Prove each script works by running it on a deliberately broken test file and seeing it fail.

For each asset save to `blender/renders/<phase>/<asset>/`: front, side, back, three-quarter, first-person or gameplay distance, close-up, wireframe, UV layout, LOD comparison, three lighting setups, a side-by-side with references and a video of every animation.

Then open the images yourself. Score shape, detail, materials, lighting response and motion from 1 to 5. List the five biggest flaws, fix them and render again, up to three rounds.

**PASS** requires every script to pass and every score to be at least 4. Otherwise mark **WEAK** with reasons. Other statuses: PLACEHOLDER, MISSING, NEEDS ENGINE.

## Phase 0: Setup and standards

- Check Blender, MCP and Python versions. Install git-lfs and ffmpeg. Track binary files with LFS.
- Write an art bible: palette, wear, texel density, naming, bone names, export settings.
- Build the validation scripts, studio scene, progress file and item-by-item checklist.

**Exit test:** scripts catch the broken test file; a test cube exports, commits and survives a fresh clone.

## Phase 1: Materials and lighting

- Assets: metals, painted metal, wood, concrete, asphalt, plaster, brick, glass, rubber, plastic, fabric, leather, skin, foliage, soil, mud, water.
- Wet, dry, rusty and damaged variants where they apply.
- Lighting: overcast, cold dawn, sodium dusk, moonlit rain.

**Exit test:** material spheres and tiled planes under all four looks, with no visible tiling seams, and textures that survive GLB export.

## Phase 2: Weapons and hands

- FPS arms with four sleeve and glove variants that differ in geometry.
- Seven guns: AR rifle, shotgun, pistol, service rifle, coil carbine, rescue bow, flare pistol.
- Melee: pry bar, hatchet, dock hook. Six fittings with mounting sockets. Ammunition and casings.
- Animations: idle, draw, holster, aim, fire, dry fire, tactical and empty reload, inspect, low ready, jam clearing, melee swing and impact. Show muzzle flash, shell ejection, bolt, slide, pump and magazine motion.

Build the AR rifle first. Record it as the quality standard before starting the others.

**Exit test:** first-person video of every clip for every weapon; no hand clipping; magazine, shell and sight positions correct at each marked frame.

## Phase 3: Consumables, throwables and pickups

- Medical: medkit, wrap, antiseptic, trauma pad, injector, armor plates.
- Food and utility: ration, water, filter, mug, heating sachet, fuel can, crafting materials and every field-gear entry in the CSVs.
- Throwables: frag, smoke, stun, bottle, tin decoy, chalk, flare.
- States: sealed, open, in use, spent, broken, dropped.
- Interactions: pick up, open, apply, eat, drink, craft; pin pull, lever release, cook, over and under throw, flight arc, bounce, roll, detonation, smoke, flash, shatter.

**Exit test:** one video per item from pickup to spent state; throws tested against floor, wall and slope with baked physics.

## Phase 4: Characters and NPCs

- Every named cast member and witness in the story files, plus modular passenger variants.
- Distinct faces, bodies, ages, hair and clothing.
- Rigs with fingers and facial shapes (blink, expressions, mouth shapes).
- Animations: idle, walk, run, turn, crouch, sit, talk, gesture, hand over an item, open a door, hit, fall, get up.

**Exit test:** line-up render at equal scale, face close-ups, range-of-motion video and walk cycle from four angles.

## Phase 5: Zombies and bosses

- All 10 infected types and all 10 bosses as designed in the repo, each with its own silhouette and body, not a scaled copy.
- Skin, wound and clothing variants; gore kept to what the design documents allow.
- Zombie animations: idle, alert, walk, run or special movement, attack, stagger, hit by direction, death, get up.
- Bosses: telegraph, each attack, phase change, weak point, breakable parts, defeat.
- Every boss arena prop and its moving parts.

**Exit test:** silhouette sheet in flat black where each type is recognisable; all clips on video; contact frames marked.

## Phase 6: Vehicles and driving rig

- Hero car: exterior, engine bay, full interior, glass, lights, mirrors, damage and dirt states.
- Interactions: enter, exit, doors, hood, hatch, glovebox, visor, ignition, steering, pedals, gear shift, handbrake, wipers, lights, refuel, change battery or wheel.
- Driving motion: steering, wheel spin, suspension, braking dive, acceleration squat, body roll, skid.
- Fleet vehicles, rail coach, cart, signals, skiff, tug and pontoon.

**Exit test:** turntable, driver’s-seat view, a baked drive along a test track with bumps, and every door swung with a character for scale and no intersection.

## Phase 7: Buildings and interactions

- At least 50 distinct building types, including every landmark and home set in the CSVs. A recolour is not a new type.
- Modular kit: walls, floors, roofs, stairs, doors, windows, trim, pipes, wiring, furniture.
- Story-key buildings: furnished interiors, interiors matching exteriors, story props placed.
- Interactions: hinged, sliding, locked and broken doors, windows, shutters, drawers, cupboards, switches, valves, levers, lifts, ladders, barricades, breakables.

**Exit test:** per building, exterior, floor plan, interior walkthrough video, a character-height check on doors and stairs, and collision view.

## Phase 8: Terrain, nature and animals

- Terrain, roads, curbs, rails, puddles, cliffs, obstacles and barriers.
- Pine, forked pine, birch, dead trees, bushes, reeds, rocks, several grass types.
- Wind motion; grass that bends around feet and recovers.
- Animals in the story files: dog, deer, crow, fish or eel and any others, rigged with idle, move, react and death where needed.

**Exit test:** a test landscape flythrough, walk-through-grass video, repetition check and performance counts.

## Phase 9: Water, swimming and effects

- Still water, flowing water, dam spill, pool drain, rain, ripples, splashes, foam and wakes.
- Swimming: enter, tread, several strokes, dive, surface, climb out, wading.
- Fire, smoke, sparks, dust, muzzle and explosion effects, delivered as baked meshes or flipbooks usable outside Blender.

**Exit test:** looping videos without popping; all caches baked to paths inside the repo and present after a fresh clone.

## Phase 10: Secrets, story props and final check

- PA system with door, crank, needle and handset motion.
- Every secret, joke, easter egg, table game, shortcut prop and ending prop in the CSVs and story documents.
- All 60 icons rendered from the finished assets.

**Exit test:** every CSV row maps to a checklist row and a file; rerun all validation on all assets; contact sheet per category.

## Working rules

- One asset at a time, taken to the gate before the next. In each category, finish one benchmark asset first.
- After each asset update the progress file. After each phase run all tests, commit and push.
- If blocked for three attempts, log the problem and move on.
- Never weaken a test, delete a failing item or claim unchecked work.
- Driving, shooting, swimming physics, AI and live grass need engine code. Deliver the Blender side and list the rest as NEEDS ENGINE.

## Final report

Give status counts by phase, contact sheets, triangle and texture totals, licences, what you did, what you did not do and why, engine work remaining, branch, commit hash and fresh-clone test results.

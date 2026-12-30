# Second Bell field interactions

This audit covers the Story Mode field in `valley.js`, its Three.js renderer and the Rust room. The practice controls and the separate West Road survival run have different inventories. A field control only appears when its campaign conditions are met.

## Player controls and coverage

| Area | How to use it | Status |
| --- | --- | --- |
| Movement and terrain | WASD, arrows or drag, Shift sprint, C crouch, J jump. Stamina, injury, slope, stairs, decks, water depth and obstacles affect traversal. | DONE · existing |
| Combat | Click or F fire, right mouse aim, R reload, Space shove. Aim, injury, cover, shot noise and hit location affect encounters. | DONE · revised |
| Loadout | Y cycles occupied long slots and the permanent P15. Each magazine belongs to the saved Rust weapon. The P15 has unlimited reserve. | DONE · new field binding |
| Throwables | X cycles carried stacks. Z releases the selected item or the first available stack. A wall at the hand, another throw in flight or a reload blocks release. | DONE · new field binding |
| Doors and gates | T opens or closes the nearest supported entrance on foot. Stand clear to close. Saved door indices precede new yard gates. | DONE · revised |
| Cars | G collects a key, starts or exits. W/S drive and reverse, A/D steer, Space brakes. Stop before exiting. Surface, water, obstacles, fuel, damage and heat affect travel. | DONE · revised access |
| Objectives and choices | E primary, Q alternate. Opening pickups, medical supplies, horn, phone, garden, boards, ladder, evidence, cottage choices, mission journal and fragment discovery are contextual. | DONE · existing |
| Powers and companions | V Knock uses a vehicle as a sound source, H Hush quiets movement, B Recoil interrupts nearby enemies. Unlocks, charge and cooldowns apply. 1–4 issue companion orders during escort. | DONE · existing |
| District actions | Track points, practice stamp, roster, weather reel, PA recording, skiff event and three fitting inspections depend on location. | DONE · existing. The skiff is a scene trigger. |
| Inventory and workshop | The room interface exposes storage, consumables, tool use, repairs, gear, fitting, crafting, trading and equipment controls. | NOT DONE · full spatial workshop and pickup coverage in the field |
| Map and feedback | Local map, bearings, nearby fragment hints, route markers, shelter, footsteps, rain, exposure, sound propagation, enemy hearing and reaction. | DONE · existing |
| Journey | Save, load, checkpoint, regroup, survey, opening pause and mute. Survival uses an independent session. | DONE · existing |

## Weapon art

All 12 entries in `src/weapons.rs` now map to separate GLBs. Y only selects what the player carries. Field lighting retains physically based weapon materials on low graphics. The model pose follows movement, aim, shot, swap and reload ticks.

| Rust ID | Model | Authored motions used |
| --- | --- | --- |
| IC10 | AR-30 | Fire, empty and tactical reload |
| IC11 | S8 Breacher | Fire, empty and tactical reload |
| IC12 | P15 | Fire and tactical reload, also used when empty |
| IC13 | Service rifle | Fire |
| IC14 | Coil carbine | Fire, empty and tactical reload |
| IC15 | Rescue bow | Fire, empty and tactical reload |
| IC16 | Flare pistol | Fire, empty and tactical reload |
| IC61 | Tram Clerk T6 | Fire |
| IC62 | Rainline R18 | Fire, empty and partial reload |
| IC63 | Kiln Bell K4 | Fire |
| IC64 | Snowglass S3 | Fire |
| IC65 | Ferryman F2 | Fire |

**PLACEHOLDER** · Rigs without reload clips use a shared lowering and hand release motion. Older rigs use manually placed palm anchors. The AR-30 and P15 preload. Other models stay hidden until loaded. Pellet groups use estimated hit counts. Special projectile behavior and unique audio for every weapon remain incomplete.

## Throwables and vehicles

The opening supplies two frags, one smoke grenade and one stun grenade. Rust checks and spends each stack. The field simulates flight, cover, timed effects and encounters at 60 Hz. IC05 damages infected, IC06 obscures the player from infected inside the cloud, IC07 interrupts infected, IC34 and IC52 attract them with tin and bottle sounds. IC53 and IC55 leave temporary chalk and paint marks. IC54 emits light. The latter five require stock. The field does not grant them automatically.

**PLACEHOLDER** · The cold flare uses the road flare model. Effects use procedural shapes and existing sound cues. A simple shape covers model streaming. Flight uses ground height and horizontal collision, without full rigid-body bounces. Only the latest flare supplies dynamic light.

The hatchback, utility van and service pickup are the three save-owned drivable vehicles. Other placed vehicles, rail assets and boats are scenery or scripted interactions. Boarding and exiting now check the path for obstructions. The gate layout skips road approaches, overlapping obstacles and steep ground. Gates are open on first visit.

**NOT DONE** · Every parked vehicle becoming drivable, every facade getting an interior, bespoke animation for each interaction, full campaign playthrough and target hardware performance validation.

## Reproduction

Run `npm test` here and `cargo test --locked -p second-bell -p rg-abilities` at the workspace root with LFS assets present. After staging Story Mode, run `node qa/field-wasm.mjs`, `node qa/weapon-models.mjs` and `node qa/rifle-clips.mjs`. Check the opening in both graphics presets. Cycle weapons, reload, throw near a wall, drive to a home, toggle an entrance, save, and reload.

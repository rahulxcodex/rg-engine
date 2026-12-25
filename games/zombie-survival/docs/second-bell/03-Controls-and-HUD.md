# Fix the hands before building the valley

> Priority zero   /   Applies to the current survival run and the new campaign. This section specifies repairs. No game code was changed.

| Report | Source evidence at b564959 | Required result |
|---|---|---|
| Cannot shoot while aiming | web/outbreak/game.js 468–503 updates aim and fire from pointer-down and pointer-up. The move path drives look. Rust Run.fire checks cooldown, reload, life and ammo. It has no aim veto. | Aiming and firing are independent. A held button survives a change to the other. Releasing either always works. |
| Grenades may throw automatically | game.js 456–465 ignores keyboard repeat. Lines 517–518 and 587–611 use the belt click or hotkey to consume and launch immediately. The 24-tick lowering pose is not an action lock. | Decide between deliberate release and one-tap quick throw. One accepted gesture spends exactly one item. No launch from selection, focus loss, hover or empty stock. |
| Reload sometimes feels broken | game.js 783–789 asks for reload on empty fire. 555–563 handles key swaps with cleanup. Touch swap at 522–525 calls select directly. Run.start_reload can return false silently. | Show the specific refusal, unify swap paths and test explicit, empty, interrupted, partial and resumed reloads. No evidence here establishes a particular arithmetic bug. |
| Reload looks weightless | motion.mjs shifts a magazine and fingers on the AR. game.js 1256–1279 adds a whole-weapon roll. S8 and P15 GLBs have no skin or clips. | Author three weapon-specific sets of hand and mechanism motion, plus empty variants and cancellation blends. |
| Icons look like labels | index.html supplies Lucide interface symbols. game.js 504–518 builds text, keys and counts. The asset directory contains no equipment icon atlas. | Commission a Blender product render for every physical inventory type, then derive compact silhouettes and retain readable text. |

## Make each report observable

In a review build log a short local trace of device, control edge, button mask, simulation tick, current weapon, aim fraction, current action, rounds, reserve, projectile ID, state change and refusal reason. No personal input text. Save the previous five seconds on a tester’s command. Reproduce in the packaged window, Chrome with pointer lock, drag fallback and physical touch. Pair the trace with a normal-speed recording and a quarter-speed replay.

# Aiming and shooting together

## Evidence from Chromium

A blank-page mouse check in headless Chromium 156.0.8078.79 produced the sequence below. It checks browser event delivery. The game was not run for this check. The source path explains why blocking fire only when aiming is plausible. Verify with real devices and the game build before closing the report.

| Gesture | Pointer event · buttons mask | Game intent |
|---|---|---|
| Press right | down · 2 | Begin aiming. |
| Add left without moving | move · 3 | Keep aim. Request the first legal shot. |
| Release left | move · 2 | End fire. Keep aiming even while stationary. |
| Release right | up · 0 | Return to hip. Clear both actions. |
| Reverse the order | down 1 → move 3 → move 1 → up 0 | Keep the trigger held throughout the zoom transition. |

## Input contract

Use the complete mouse buttons mask on down, move and up, including events with zero movement and events before the look-drag filter. Compare with the last observed mask to derive edges. Do not count a compatibility mouse event twice. A tap shorter than one tick still produces one request. Clear all holds and pending presses on cancellation, lost capture, blur, pause, death and new run. Reacquisition requires a fresh press. Ignore the pointer used to dismiss menus.

Map aim to right hold by default, with toggle available. Touch uses an aim toggle plus separate fire, movement and look contacts. Track the owning contact on each pad. A finger crossing a grenade tile cannot throw it. Cancel only the released contact. Gamepad proposal uses left and right triggers with 35% activation and 25% release.

## Firing rules

Use one 60 Hz action arbiter. Process cancellation and swaps before new actions. An accepted reload or throw takes both hands. ADS changes camera state independently. Suppress sprint while aiming. Allow shots at any zoom fraction when the gun is ready. Sample aim at the shot tick. Check the muzzle for close cover along the path to the sight point. Show a crossed barrel when blocked.

Test a 30-round AR at rest for 60 ticks starting ready. A held trigger spends ten rounds at ticks 0, 6 … 54 in either view. Zoom must neither reset cooldown nor change the damage ray. Test rapid taps, right-first, left-first, releases in both orders, release outside the canvas, overlay open and 30/60/120 Hz presentation.

# Grenades only on purpose

> Default proposal   /   Hold to preview and release to throw. Offer the existing quick throw as a separate setting. No target or timer should throw for the player.

## A gesture from start to finish

| State | Input and feedback | Ownership of stock |
|---|---|---|
| Idle | G frag, Q smoke, F stun. A tap on a radial slot only selects. A dedicated action key or throw pad starts the gesture. | Check availability. Empty slot gives a single dry response and count. |
| Preview | While held, lower the weapon and show the first bounce and estimated resting area. Keep looking. A brief deliberate tap can release immediately. No fuse runs in hand. | Reserve a single item. Never decrement here. Ignore repeats, second fingers and competing throw requests. |
| Cancel | Swap, cancel key, drag to a marked X, touch cancellation, capture loss before release, pause, focus loss or death before commitment. | Clear preview and reservation. Zero cost. Returning to the game cannot replay a release. |
| Release | On the owning input’s up edge commit once. Quick mode commits on the initial press and ignores its release. Reject if the spawn would intersect a wall. | Spend and create the projectile atomically with the weapon hand at release. A blocked launch returns the item. |
| Recovery | Lower and recover over 24 ticks from launch. After release a live grenade remains live. Pause freezes it. | Ignore fire, reload and additional throws through recovery. Restore held ADS when safe. Require a fresh throw press. |

## Match the effects players see

Keep the current 78-tick flight timer from release, forward speed 14 m/s and initial upward contribution 3.4 m/s for the first comparison. Use the same collision and bounce rules for preview and play. Standard frag affects visible enemies within 8 m, from 320 at center down to a floor of 65. Stun stops exposed common infected for 300 ticks. Smoke screens pursuit for roughly 8.5 seconds. Draw a readable smoke boundary and let wind move both visual and gameplay cover together.

## Regression set for each of the three items

Hold five seconds, release, double tap during recovery, switch types, cancel on blur, pause either side of release, touch drag through the belt, press during reload, throw near a doorway, exhaust the stack and pick up one more. Expect one debit and projectile per accepted action, zero per refusal. The current smoke test checks Q stock. Add trajectory, bounce, obstruction, expiry, recovery and lost-input assertions.

# Reload as a transaction

## One clock for all devices

Rust owns the 60 Hz reload and the single transfer at completion. The browser reads remaining ticks for hands, weapon, sound and HUD. Preserve the original timings in both modes for the first weapons. Display a shrinking ring, current rounds and available reserve throughout. The word “Ready” follows the simulation event. Sound length never advances the gun.

| Case | Rule | Acceptance example |
|---|---|---|
| Manual R or touch | Accept once with room and compatible stock. Show Full, Empty reserve, Busy or Already loading on refusal. | AR with 11/40 becomes 30/21 at tick 87. R spam never restarts it. |
| Last shot | Auto-reload setting on by default. Start on the next eligible tick even if the trigger was released. Off gives a dry click and R prompt. | After an empty P15 reload, show 15 and unlimited reserve. No phantom shot. |
| Low reserve | Take only what fits. Only conventional primaries use common reserve. | S8 with 3/2 becomes 5/0 after 114 ticks. AR with 0/0 stays dry. |
| Aim and fire | Lower sights for manipulation. Keep intent if held. Fire cannot break an accepted transfer. Re-enter sights during recovery. | Continuous automatic fire resumes on the first ready tick. Released trigger stays silent. A semi-auto requires a fresh press. |
| Switch | A legal change before transfer cancels the action, accessory objects and audio. Invalid switch leaves it running. | At 86 ticks switch from AR and return. Expect 11/40. After completed tick 87 expect 30/21. Identical via touch. |
| Conflict | On each tick first resolve loss of control, then accepted swap, active action completion, new reload, new throw, Story power and fire. Reject throw during an active reload. | An accepted swap on the update that would finish reload cancels before transfer. A later swap keeps the rounds. |
| Pause and save | Pause freezes the pose and remaining ticks. Restore actor, hand props, rounds and event cursor together. | Pause at 42. Resume at 42 without a second release cue. A restored game clears held buttons. |

## Close the report only after measuring

For each weapon verify full, one missing, empty, low stock, last tick switch, wall proximity, sprint, rapid R, three swaps, touch swap, menu pause, save restore and death. Compare HUD with authoritative counts every tick. For finite ammo, magazine plus reserve stays constant during an uninterrupted reload. Cross-check 30/60/120 fps and an intentional slow frame.

# The reload performance

The hand tells the player what is happening. Keep the gun low enough to read the threat. Use a shoulder, elbow, wrist and articulated finger rig with two magazine props, independent bolt, trigger, release, charging handle and slide or pump. Anchor the dominant hand. Drive the support hand between grip, pocket and receiver with authored arcs. Let weight settle through the wrists.

| Weapon | Proposed key poses in simulation ticks | What to see and hear |
|---|---|---|
| AR-30 · 87 | 0 break sight, 12 reach, 20 release, 32 clear, 42 exchange at belt, 55 guide fresh magazine, 67 seat, 76 release bolt if empty, 87 grip | Thumb moves before latch. Old magazine follows the hand and leaves frame. A second magazine enters from below. Seat clack, cloth and return are distinct. |
| S8 · 114 | 0 angle port, 18 grasp spent box, 34 remove, 54 bring full box, 78 seat, 90 draw pump if empty, 104 lock forward, 114 settle | Model a detachable eight-round box to match the current single transfer. Keep the support hand on the fore-end during cycling. Retain the existing round on tactical reload. |
| P15 · 65 | 0 tuck, 10 release, 19 clear, 33 fresh magazine reaches well, 46 seat, 54 slide release if empty, 65 two-hand grip | Preserve sight visibility over the pistol. A partially loaded slide stays forward. Check the support thumb clears the moving slide. |

## Build and review in Blender

Author at 60 fps with a reference camera at the game’s arm field of view. Label full and tactical clips separately. Add inspect, dry, low-ready, raise, interrupted return and short ADS blends. Export named event markers alongside GLB actions. Keep scaled transforms out of finger chains. For nonstandard weapons use the same transfer contract with the timings in the armory.

Scrub at 0.25× from both sides and replay at normal speed in sun, shadow, a doorway and the narrowest supported screen. Reject hand sliding, duplicate magazines, floating rounds, clipping through cloth, muzzle jumps or camera roll imposed on the horizon. Keep hand contact within 1 cm at the grip. Visual seat and the matching cue should agree within one simulation tick. The READY event alone changes the counter.

On interruption hide the temporary props as the weapon lowers, suppress unplayed sounds, then show the authoritative magazine when it returns. Never rewind the player’s camera. Reduced motion softens the arc but keeps every functional cue.


# Rendered equipment icons

> Art delivery   /   Every usable object must have a large inspection render and a recognizable small icon. A missing image always falls back to the item name and binding.

## Icon manifest

| Family | Required subjects | Small-size distinction |
|---|---|---|
| Core inventory · 9 | Ammo carton, medkit, plate, boost, frag, smoke, stun, olive pack, orange weapon case | Open lid, square clasp, cut corner, pull tab, segmented ball, tall cylinder, vented barrel, twin straps, paired locks. |
| Armory · 10 | AR-30, S8, P15, service rifle, coil carbine, rescue bow, flare pistol, pry bar, hatchet, hook | Long axis horizontal, muzzle right. Preserve stock profile, magazine and fore-end. Hand tools tilt 35 degrees. |
| Components · 8 | Scrap, cloth, resin, wire, cell, ration, water flask, filter | Fastener, folded strip, drop, coil, flat terminals, tin, loop cap, pleated insert. |
| Field gear · 12 | Patch lead, striker, line launcher, lens, descent kit, lamp, decoy, wrap, brace, bolt bundle, flare refill, token | One defining moving part or large negative space. Add text to quest variants. |
| Fittings · 6 | Low optic, reflector, brake, sling, rubber grip, padded stock | Keep their mounting faces visible and orientation consistent with weapon preview. |
| Clothing · 6 | Rain shell, quilted jacket, quiet soles, wading boots, mechanic gloves, climber gloves | Hood, horizontal baffles, soft toe, tall shank, open cuff, climbing loop. |
| Extra utility · 9 | Bottle, chalk pouch, cold flare stick, paint pot, antiseptic, heating sachet, coffee, trauma pad, fuel can | Narrow neck, tied mouth, bar, paint drip, pump, three heat lines, mug, folded pad, rigid handle. |

## One repeatable Blender studio

Create an orthographic collection per subject linked to its approved mesh. Use a neutral gray environment, large soft key above left, weak cool fill and warm rim. Rotate physical pickups 30° off front and 15° above horizontal. Check the silhouette in solid black before shading. Keep an 8% transparent margin. Render each of 60 subjects to a 512 px straight-alpha master in sRGB with a separate matte. No painted text, background or keycap. Composite shadows inside the padded area.

Export 256, 128, 64 and hand-cleaned 32 px variants. Build atlases with extruded gutters and a stable ID, size and UV manifest. Ship standalone textures for large views. Derive monochrome contrast masks from the renders. Tint and draw the selected frame, busy sweep, lock, zero slash and quantity at runtime. This keeps every count legible at 200% text scale.

## Delivery test

Check nine core pickups first in world, belt, pickup card and loadout on light and dark backgrounds. Shuffle frag, smoke and stun at 32 px with hue removed. Require 9 of 10 correct per item. Validate transparent edges, mip bleed, no missing atlas IDs, offline loading, fallback labels and touch targets at least 48 CSS px. Approve the three grenades together before rendering the rest.

# Interface and action language

## A field kit you can read under pressure

Story adds a charge strip and one selected power beside stamina. See [Resonance controls](10-Resonance.md#the-hand-and-the-receiver). Upper left shows the current objective and the next person at risk. Top middle is clear for navigation. Upper right holds a small north-up map, with discovered speakers, last-heard bearings and the safe route. Distinguish hearing a threat from seeing it. Hide unobserved enemy positions in Story. The old wave radar remains in Survival. Lower left shows health, armor and stamina. Six belt slots sit at bottom center. At right show the rendered weapon, magazine, reserve and reload phase. A hand slot appears for bulky cargo.

| Screen | Decision and action | Exit or recovery |
|---|---|---|
| Title / profiles | Continue, Story, Survival, boss practice, manual, settings. Show most recent safe save and current district. | Confirm new story only over an occupied slot. Preserve survival records separately. |
| Loadout / pack | Rotate item, compare recoil, sound radius and weight, pin up to two recipes, select finish. | Red outline and plain reason for invalid fits. Undo a fitting until leaving the bench. |
| Field / inspect | Tap E to take or talk. Hold for doors, carry, listen and machinery. One highlighted target with distance and verb. | Prefer threatened ally, mission control, loose loot, then scenery. Cycle candidates. Release cancels safely. |
| Receiver / map | Hear a live sample, read its caption, pick a destination speaker, preview affected streets, confirm. | Map pauses solo play. Keep danger live while using physical boxes. Back returns without spending a cell. |
| Journal / roster | List leads, portraits, district, payoff deadline, evidence, seat totals and unanswered calls. | Mark late alternatives explicitly. Reopen complete dialogue as a text log. |
| Bench / depot | Choose repair, fit, make, sell, buy or assign shelter supplies. Show before and after counts. | Confirm a sale of equipped gear. Repurchase the last five sales at original proceeds until departure. |
| Death / departure | Restore checkpoint, restart mission, change assists, inspect commitment or finish. | Warn of lost unsaved progress. Give a text summary before every irreversible choice. |

Keep precise symbols for navigation and basic controls. Pair every icon with a localized accessible name. Use tap/hold alternatives, independent size and opacity, left-handed touch layout, safe areas, remapping with conflict checks, spoken prompts, subtitle backing, speaker labels and directional captions. Accessibility options remain available while paused.

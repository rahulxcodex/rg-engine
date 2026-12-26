# DEADZONE · Second Bell | Weapons, supplies and Karst Valley

[1 · Build the playable inventory around Lev’s hands](#phase-1)  
[2 · Assemble the valley, roads and lived-in districts](#phase-2)  
[3 · Connect weather, wildlife, transport and the fragment hunt](#phase-3)

**Production plan 1 of 2 · Three development phases** · [Campaign and dialogue](Second-Bell-Campaign.md)

Start at West Road. Lev hears his own evacuation order from a speaker, sees a walker turn toward the car, and finds a piece of the meteorite that lets him ring an empty locker from across the ward. Those three ways of moving a crowd must stay distinguishable from the first street to the dam.

<a id="phase-1"></a>

## Phase 1 — Build the playable inventory around Lev’s hands

### Source decisions

This is a planning handoff. Evidence comes from the [main tree](https://github.com/rahulxcodex/rg-engine/tree/447efd9f4cd8e3a17281ffa04e86bb8fae7aeb9c), [game art scripts, manifests and exports](https://github.com/rahulxcodex/rg-engine/tree/447efd9f4cd8e3a17281ffa04e86bb8fae7aeb9c/games/zombie-survival/blender), [root art library](https://github.com/rahulxcodex/rg-engine/tree/447efd9f4cd8e3a17281ffa04e86bb8fae7aeb9c/blender), [master plans and registers](https://github.com/rahulxcodex/rg-engine/tree/447efd9f4cd8e3a17281ffa04e86bb8fae7aeb9c/games/zombie-survival/story-mode/plan/master), [map brief](https://github.com/rahulxcodex/rg-engine/tree/447efd9f4cd8e3a17281ffa04e86bb8fae7aeb9c/games/zombie-survival/story-mode/plan/map), [Story hooks](https://github.com/rahulxcodex/rg-engine/tree/447efd9f4cd8e3a17281ffa04e86bb8fae7aeb9c/games/zombie-survival/story-mode/src) and [power design](https://github.com/rahulxcodex/rg-engine/tree/447efd9f4cd8e3a17281ffa04e86bb8fae7aeb9c/engine/docs/powers-and-skills.md). Repository inspection only. Mesh quality, local libraries, clip bindings and behavior in a running build remain unverified. Proposed numbers are first test values. Keep Story additions isolated from five-wave and endless balance.

- **G** means games/zombie-survival/blender. G02–G09 mean the matching numbered masters and manifests. **P** means root blender. P1–P8 refer to its numbered packs. Check out LFS contents before opening. Use one source per instance. Old production GLBs in Asset-audit.csv are fallback references.
- **Take** means a matching export exists for import testing. **Adapt** means extract the named part, fit, rig or finish it. **New** means commission the described addition. Check local artist copies before sculpting. **Branch** means [blender/phase-9-10-aaa at f352b28](https://github.com/rahulxcodex/rg-engine/tree/f352b2836009781d5e60e04f1b1fae740499947e/blender) only in this comparison. Never assume that work landed on main.
- G01 studio and P1 Materials And Lighting supply dry and wet comparisons. Use P2 FPSArms V1 OliveField for Lev, V2 Mechanic and V3 Climber for gloves, V4 QuarryLeather for a cosmetic. G02 ART01 supplies the reference grip. Compare the four wrists against it before retargeting. Preserve a torn left cuff, a dark sliver and two cream stitches across all four.
- Inventory rule from 06-Survival-and-combat. Two long slots, permanent P15, one tool, six belt actions, pack and one garment per slot. Start with AR 30/90, P15 loaded, pry bar, two kits, one plate, one boost, two frags, smoke and stun. Leave the pack on the street. Test every route with empty primary reserve.

### Blender brief shared by every new weapon

Model exterior game props at 1 unit per metre, Z up, nose along local +Y. Dimensions below are overall length × width × height in cm. Center root on the right palm. Place GripSocket, SupportSocket, ADSAnchor at the actual rear sight line, Muzzle at visible tip, Eject where applicable and MagazineSocket at the removable prop. Separate loose parts before beveling. Keep the eye line clear with both sleeve thicknesses. Preserve source axes on existing rigs via a parent. Export glTF +Y up. Test a 1 m reference and a left-handed presentation with readable decals.

Block profile in orthographic view, then check the back third in first person. Give cast housings a 1–2 mm edge catch and rubber a softer 3 mm lip. Keep screw slots, fabric weave and chipped paint in normals. Put UV seams under grips, retain unique space for serials. Use dark blue steel #303B42, worn enamel #D4C8A7 and ochre service paint #CF782E. Roughness targets 0.32 exposed metal, 0.56 paint, 0.8 cloth. Expose metal only at thumb rubs, corners and sling contact. Keep all readable marks on the camera-facing side. No real brands.

Budget new first-person models at 18–32k triangles, one 2K material set plus glass if needed. Make a 6k pickup and 1.5k distant silhouette with one convex pickup proxy. At 60 fps author draw, idle, aim in/out, fire, last round, empty press, reload partial/empty, interrupt, sprint, lower and inspect. Separate root, moving cover, feed prop and accessory bones. Mark release, seat, ready, flash and return. The gameplay clock owns inventory changes. Cancel before seat restores the old count, after seat preserve the committed count. Check clips individually since G02 action lists accumulate across collections.

### Production sequence

1. Import G/exports/art02_ar30_rigged.glb, art03_s8_breacher_rigged.glb, art04_p15_sidearm_rigged.glb and phase03_core_pickups.glb into a review scene alongside the P2 olive arms. First establish draw, reload, throw, use and interrupted pickup on the clinic street. Compare inventory silhouettes to the existing studio renders.
2. Extract the remaining ART17 and ART16 models. Finish one of each grip type before posing the rest. Bind the G03 pickups in hand, on the ground and in storage. Render all held tools from the player's actual sight height.
3. Prove Rainline first as a complete new weapon with a removable reader. Reuse its new stance and fitting conventions for Kiln Bell and Snowglass. Finish Tram Clerk and Ferryman with no reader. Compare each to its category partner with zero Resonance charge.
4. Approve only when the fallback route can be played with no optional asset. Keep separate names for collision, display, equipped and inspect variants. Require a front, side, rear, player view and a strip of the critical hand contacts per new prop.

### Four families · twelve ranged choices

G02 contains **six firearms and one bow**. Keep the stable weapon names in saves. The workshop names below are fictional markings. Take the first three matching rigged GLBs in G/exports. Adapt the four ART17 collections individually. Existing balance below comes from the combat plan.

| Weapon and source | Damage · load · cycle/reload in ticks | Useful range · noise · carry | Identity |
|---|---|---|---|
| AR-30 · M01 | 35 · 30 · 6/87 | 45 m · 95 m · 3.3 kg | Automatic. Vertical climb after three rounds. Controlled bursts under signs. |
| S8 Breacher · M06 | 9 × 20 · 8 · 44/114 | 12 m · 115 m · 3.7 kg | One press per pump. Center pellet plus eight spread. Pushes an unarmored attacker at close range. |
| P15 · M01 | 28 · 15 · 13/65 | 24 m · 55 m · 0.9 kg | Semi-auto. Unlimited reserve. A reliable way out that makes noise. |
| Service rifle · M16 | 92 · 5 · 56/108 | 85 m · 120 m · 4.1 kg | Manually cycled. Read an armored gap with the low optic. |
| Coil carbine · M28 | 27 · 24 · 5/96 | 30 m · 70 m · 2.8 kg | Named for the coil works. Fires a three-shot mechanical burst with a 16-tick pause. Stops when empty. |
| Rescue bow · E1 | 78 · 1 · 45/48 | 35 m · 9 m · 1.8 kg | Draw and release. Recover a marked bolt on a clean hit. Partial draw reduces range. |
| Flare pistol · L1 | 12 · 1 · 45/80 | 28 m · 65 m · 0.7 kg | Illuminates a destination for 15 s and redirects unengaged dead. Occupies a long slot. |

| Family and workshop mark | Exact G02 source and silhouette | Finishing pass and motion |
| --- | --- | --- |
| Patrol · Switchback | ART02_AR30_Rifle, 96.5 cm. Keep long vent strip and square magazine. | Cream inventory stripe behind sight, three rubbed tally cuts. Support hand drops for swap. Check magazine clears sleeve and the upper rail remains level at ready. |
| Close · Door Eight | ART03_S8_Breacher, 96.5 cm. Broad ribbed fore-end and stout rear pad. | Orange pump ends, soot at front, chipped locker number eight. Left palm rides pump back and returns before a second press. |
| Sidearm · Clerk | ART04_P15_Sidearm, 23.3 cm. Low square top and narrow heel. | Ivory rear dots, checkered dark panels, brass desk tag flush at heel. Keep thumb below traveling cover. Hold open on empty. |
| Precision · Milepost | ART17_Service_Rifle, 122.1 cm. Long straight spine above shallow forewood. | Varnish pale at cheek, stamped survey marks on left. Animate raised hand clearing sight, cycle and reseat. Supply missing support anchor. |
| Patrol · Bobbin | ART17_Coil_Carbine, 80.5 cm. Short front with copper works badge. | Three inset copper lozenges at rear, blue tape under palm. Three discrete kicks, visible pause. Coil is a mill name. |
| Precision · Lifeline | ART17_Rescue_Bow, 149.3 cm high. Preserve negative space between recurved limbs. | Black limb tips, cream serving, yellow rescue wrap. String center follows drawing fingers, both tips flex, let down without spending. |
| Signal · Harbor | ART17_Flare_Pistol, 25.6 cm. Oversize round nose, tiny handle. | Red enamel with white flotation stripe, thumb wear. Separate pivot and spent insert. Open down, show empty circle, close with heel of hand. |

### Five new fictional guns

All five take a long slot, including the auxiliary sidearm. Keep P15 reachable. Extend shared reserve rounds to the first four and IC38 for the last. No unique ammunition grind. The five new icon proposals follow IC60. Give each a base cap of one per occupied long slot. Cycle and reload are ticks. Seat is the reload commit.

**IC61 · Sidearm / Tram Clerk T6 · K3 lost-property drawer after M07.** 29 × 6 × 17. 48 damage, six shots, 23/91, seat 68, 32 m useful, 68 m audible, 1.25 kg. Deliberate single shots. Block an octagonal top over a swept brown handle. Offset a flat ticket cassette to the left and leave a crescent cutout at its heel. Six ivory windows darken in order. A red conductor’s punch mark identifies the last. Slide the cassette sideways into the open palm, flip the wrist, seat from left and press the ticket tab. Inspect by counting windows with the thumb. Keep the top brass notch centered despite the asymmetry. Empty sound is a ticket punch.

**IC62 · Patrol / Rainline R18 · G1 lift cage after M14.** 71 × 8 × 24. 32 damage, 18 shots, paired 7 ticks apart with 20 ticks between pair starts, reload 84, seat 61, 38 m, 82 m, 2.65 kg. A final single is legal. Shape an open triangular shoulder loop, slab center and twin parallel rain gutters above a narrow front. Blue ceramic side tiles, chalk arrow on heel, dry shadow beneath a tan hand band. Separate left tile for the Knock option. Drop the short box straight down, return with palm up, brush water off the rear notch. Animate twin short pulses on a sprung enamel pointer. Leave loop interior visible in pickup silhouette.

**IC63 · Close / Kiln Bell K4 · H3 cooled bay after M28.** 82 × 12 × 27. Seven pellets × 19, four shots, 39/102, seat 79, 10 m, 103 m, 3.35 kg. Trade sustained fire for a quick turn in the casting lanes. Block a squat oval hood with a broad flat underside and a hooked rubber shoulder. Cut four deep flutes into the clay-red top. One white ceramic tile sits over each. Use blackened seams and a polished front palm shelf. Tilt the entire four-window supply block toward camera, lift out by its cloth loop, replace, rock shut. Give the forward hand a visible recovery dip. Use a heavy hollow report and a small counterweight swing for the Recoil variant.

**IC64 · Precision / Snowglass S3 · B2 fire stairs after M21.** 112 × 7 × 23. 109 damage, three shots, 69/121, seat 94, 98 m, 128 m, 4.35 kg. Narrow tapered shroud, high comb wrapped in two bands of faded green felt, bridge sight with a rectangular opening. Split one brass range plate into three frost-white steps. Chip the nearer corner and show an old finger wipe on glass. The hand draws a slim tray toward the cheek, swaps it below frame center and pushes the numbered tab flush. Tip the sight away on cycle. A hinged felt leaf indicates Hush. Test the leaf against the 2.5× optic.

**IC65 · Signal / Ferryman F2 · L4 dry locker after M12.** 48 × 10 × 19. Two successive single flares, 8 damage each, 55/110, seat 88, 22 m, 52 m, 1.6 kg. Each light lasts 9 s, only the newest diverts. Make a double-lobed yellow shell like two floats inside one slate yoke. Add a knotted blue keeper, raised left/right arrows and a crescent white salt line along the bottom. Hinge the yoke forward, turn both empty circles toward player, replace a paired carrier and snap back. For a partial reload preserve the occupied side. Two distinct soft clicks precede the return. Inspect by tugging the keeper. Never trigger an actual mission signal.

### Resonance fittings · new, optional

Use a common 55 × 32 × 8 mm black ceramic reader with a chipped cream rim and a recessed three-line mark. Mount on the camera side in place of one handling fitting. It reads the sliver in Lev’s wrist. No collectible is consumed. Workshop rank three permits camp fitting. Fit at a rested bench otherwise. Keep the normal power input, charge, ranks, visibility tests, cooldown and hand lock. Each enhancement below is a proposed extension to test against the existing Story events. Default to ordinary behavior if removed.

- **Rainline / Knock.** A thin copper pointer rotates toward the last eligible metal surface deliberately inspected while aiming. For 3 s retain its outline while still visible, so the player can lower sights and cast there. Recheck range and cover. Lose the mark through a door. No auto-cast or enemy tag.
- **Snowglass / Hush.** Fold the felt leaf against the comb while Hush holds. Remove the ordinary walking aim bob by half during that window. Retain breath and injury sway. The shot ends Hush at full noise. Return the leaf on sprint or damage.
- **Kiln Bell / Recoil.** After a successful stagger the side weight catches on a notch. For the next 3 s the first aimed recovery delay is 20% shorter. Spend on shot or clear on swap. Do not multiply with a padded stock. No boss stagger, extra hit or shorter hand lock.

#### Knock / One fragment

Strike one visible, marked metal surface at up to 14 m. Make a single irregular clang with an 18 m hearing radius at that point. A walker looking at Lev keeps coming. A walker behind him may turn. Doors, rails and empty cabinets are useful targets. Exclude living bodies, bells, active machinery controls and occupied refuge interiors. A blocked surface returns the reservation.

#### Hush / Two fragments

For 300 ticks, reduce the hearing radius of Lev’s walking and crouching steps by 60%. A 7 m walk becomes 2.8 m. Footwork still governs landings. Glass, carried objects, companions, coughs, alarms and camera visibility are unchanged. Sprint, gunfire, injury or another committed power ends Hush before the new sound is heard. A quiet passage can still leave Lev in plain view.

#### Recoil / Four fragments

Send a pressure wave into a 70-degree forward cone reaching 4 m. Stagger up to three exposed walkers, runners or listeners for 60 ticks. They keep their footing. A 35 m crack at Lev draws attention. A target resists another stagger for 300 ticks from the hit. Bosses, heavy infected, companions, shutters and quest objects are immune. No eligible target at commit means no cast.

| Power | Charge | Wind-up | Cooldown | Tactical cost |
|---|---|---|---|---|
| Knock | 20 | 6 ticks | 360 ticks | Puts a crowd where you may need to go. |
| Hush | 35 | 12 ticks | 900 ticks | Only protects a careful approach. |
| Recoil | 60 | 18 ticks | 1,200 ticks | Other rooms can hear the escape. |

#### How charge returns

Start at 100 charge, capped at 100. After a cast, wait 180 active ticks, then gain one point per 30 ticks. The first point arrives at tick 210 after commitment. Each cast locks hands for 24 ticks and all powers for 120 ticks from commitment. Pause and map time do not count. Food, sleep, travel and refits never refill charge instantly.

#### Skills, fragments and choices

> A person teaches Lev a skill. A fragment changes what his hand can do. Show both on the same bench with separate balances and a preview before confirmation.

#### Training / Twelve marks

Keep the four tracks below. Each even mission from M02 through M24 pays one mark on first completion. Spend one per rank, in order. Twelve marks buy three full tracks or a mixed build. No experience for kills. At a rested bench, return any track from its highest rank down. Send excess kits to a named chest, or keep the original build if it has no room.

#### Resonance / Eight facets

Count unique fragments including R01 to unlock the three base powers. Each optional find also grants one facet to spend. Unlocking a power is free and permanent. For each power buy rank one for one facet and rank two for two more. Both benefits apply together. All six ranks cost nine, so even a complete collection leaves a choice. A rested bench refunds facets separately. Never reset charge or cooldowns there.

| Power | Rank one / 1 facet | Rank two / 2 more |
|---|---|---|
| Knock | Reach 18 m instead of 14 m. | The cooldown drops from 360 to 270 ticks. |
| Hush | Duration rises from 300 to 420 ticks. | Charge cost falls from 35 to 25. |
| Recoil | Cone reaches 5 m. | The crack carries 25 m instead of 35 m. |

| Track | First and second marks | Third and fourth marks |
|---|---|---|
| Dispatch | See an active speaker’s radius. Preview which route a crowd will take. | Delay a relay by five seconds. Combine two discovered horns into a single timed diversion. |
| Field care | Apply wraps while walking. Show injured allies through their own callouts. | Carry one extra kit beyond cap. Recover 10 health after a successful ally rescue, once per encounter. |
| Workshop | Inspect a vehicle from 5 m. Recover one extra scrap from a dismantled fixture. | Fit a handling part at a camp. Repair a stalled vehicle without returning to a garage. |
| Footwork | Reduce climb drain 15%. Quieter landings on dry ground. | Retain a two-handed carry through shallow water. One free shove after a successful timed brace, 20 s cooldown. |

### Contact weapons, fittings and supplies

| Tool | Reach · damage · stamina · recovery | Utility and risk |
|---|---|---|
| Pry bar · I1 | 1.4 m · 38 · 42 · 30 ticks | Quiet thrust, wedge a door or pry a cabinet. Prying makes a sharp report. |
| Woods hatchet · B1 | 1.1 m · 64 · 68 · 42 ticks | Short committed arc. Clear boards, rescue a pinned coat or chop wood. |
| Dock hook · L2 | 1.9 m · 30 · 54 · 39 ticks | Drag a loose crate or trip one unarmored target. A missed hook takes longer to reset. |
| Empty hands | 1 m · 5 · 60 · 24 ticks | Shove to create a gap. Hold a brace to survive a single ordinary lunge. Cannot stagger bosses. |

Use swept contact during the actual swing. Friendly bodies block swings without taking damage. Holding attack 0.5 s gives 1.5× damage for 1.5× stamina. A well-timed shove within 0.2 s before contact interrupts an ordinary bite. Worn tools work more slowly at zero condition. No mandatory tool breaks. Allow a one-press shove and an alternative to rapid escape tapping.

#### Fittings and outfits

At benches fit one sight and one handling part. Low optic grants 2.5× zoom and costs 0.12 s to raise. Reflector gives a clearer fast sight. Muzzle brake cuts vertical rise 25% and raises noise 12 m. Sling cuts swap by three ticks. Rubber grip halves wet sway. Padded stock cuts recovery delay by 20%. Only guns with the relevant socket accept a fitting. Never stack two handling bonuses. Paint finishes affect no numbers.

| Wearable | Slot and source | Benefit and price |
|---|---|---|
| Rain shell | Coat · I3 | Halves rain gain. Rustles 2 m farther when sprinting. |
| Quilted jacket | Coat · A3 | Adds 30 cold tolerance. Adds 1.5 kg. |
| Quiet soles | Boots · F1 | Crouch radius down 2 m. Slower deep-mud travel. |
| Wading boots | Boots · L4 | Full speed in shallow water. +1 kg. |
| Mechanic gloves | Hands · H4 | One fewer scrap for bench repairs, minimum one. +3 ticks on container searches. |
| Climber gloves | Hands · E2 | Climb with half stamina cost. Occupy the same slot as mechanic gloves. |

Carry at most one per slot. Distinct sleeve seams, boots reflected in puddles and hand poses make equipment visible in first person. Show differences before equipping and preserve the rig’s sight alignment.

#### Consumables and throwables

| Belt or pack item | Use, duration and constraint | Typical source |
|---|---|---|
| Medkit / wrap | 60 HP in 3 s or stop bleed in 2 s. Hurt interrupts before completion without consuming. | Clinic lockbox / cotton cupboard |
| Armor plate | Add 50 shield to a cap of 100 in 2.5 s. Crack overlay matches remaining capacity. | Locker, van door |
| Boost / coffee | 15 s free sprint or 90 s of 20% faster stamina recovery. Refresh only when expired. | Pantry / working stove |
| Antiseptic / trauma pad | Clear bite penalty in 4 s or cancel the next bleed within ten minutes. | Ambulance / staffed cot |
| Ration / water | Recover 45 food or 55 water over 2 s. Fill up to two flasks. A filter cleans three fills. | Kitchen / marked tap |
| Heating sachet | Remove 60 exposure in 6 s. Does not switch off rain. | Keeper cabin |
| Frag / smoke / stun | 78-tick fuse, 8 m exposed blast or stun range, smoke cover about 8.5 s. See control contract. | Uniform locker, case, rescue station |
| Tin decoy | Bounces once then rattles every 2 s for 10 s within 38 m. | Bench or pantry |
| Bottle | Shatters at first hard impact, sound reaches 22 m. Occupies one utility slot. | Kitchen, market |
| Chalk pouch | Marks a landing and nearby tracks for 30 s. No x-ray through walls. | Quarry workshop |
| Cold flare stick | A quiet 45 s path light. Reveals waders, draws sighted enemies at night. | Ferry kit |
| Paint pot | Breaks on contact. Visible splash lets the player recognize one moving target for 25 s. | Housing works |

For a deliberate throw, show the path while held, let cancel return the item and spend it once when released. Quick throw uses the same release point. A wall near the hand blocks release with feedback. Follow the detailed bindings in 03-Controls-and-HUD.md. The three grenades keep dedicated bindings. Select an alternative utility with the wheel to replace one binding temporarily. Show its icon and name before accepting input. Restore the player’s preferred belt after a mission loan.

### Pickup register · all sixty original icon subjects

Mass, base cap and slot follow Render-icons.csv. IC01–09 share the G03 core pickup export where present. Check membership before extracting a missing piece from the master. Names without a prefix in supplies use G03 ART18, fittings use G02 ART16. All finish and motion notes are proposed. A studio icon alone does not prove an in-world asset exists.

| ID | Item | kg / cap / slot | Source and Blender direction |
| --- | --- | --- | --- |
| IC01 | ammo carton | 0.015 / 150 / Reserve round | Take G03 carton. Turn one crushed buff corner toward player, print round count on flap. Open only on transfer. |
| IC02 | medkit | 0.45 / 3 / Inventory | Take G03 medkit. Reuse hinged open action. Put red cross-stitch on cream handle, hold by base while interrupted. |
| IC03 | plate | 0.75 / 3 / Inventory | Adapt ART06 ArmorPlate. Swap intact and cracked faces against vest. Chalk arcs stay visible in inventory. |
| IC04 | boost | 0.2 / 2 / Inventory | Adapt ART06 Boost. Orange pen with a sliding white band. Thumb covers cap until use completes. |
| IC05 | frag | 0.35 / 3 / Inventory | Adapt ART06 Frag. Ribbed dark egg, triangular tag. Palm covers base, spin around short axis. |
| IC06 | smoke | 0.32 / 2 / Inventory | Adapt ART05 Smoke. Tall white can with twin blue bands. Roll onto side, vent from cap marker. |
| IC07 | stun | 0.28 / 2 / Inventory | Adapt ART06 Stun. Short perforated sleeve, yellow square. Show separate bright and reduced flash cues. |
| IC08 | olive pack | 0.6 / 1 / Inventory | Take G03 OlivePack. Lift by web loop, flatten back against coat. Full pack shows twin extended straps. |
| IC09 | weapon case | 0 / 1 / Opened in world | Adapt ART06 WeaponCase. Open on rear hinge after twin latch clicks. Swap foam silhouettes on removal. |
| IC10 | AR-30 | 3.3 / 1 / Long slot | Take ART02 Switchback. Prioritize magazine and rear notch in thumbnail. |
| IC11 | S8 | 3.7 / 1 / Long slot | Take ART03 Door Eight. Center orange pump in crop. |
| IC12 | P15 | 0.9 / 1 / Pistol | Take ART04 Clerk. Angle heel outward to read tag. |
| IC13 | service rifle | 4.1 / 1 / Long slot | Adapt ART17 Milepost. Preserve long cheek line at distance. |
| IC14 | coil carbine | 2.8 / 1 / Long slot | Adapt ART17 Bobbin. Show three raised marks in icon. |
| IC15 | rescue bow | 1.8 / 1 / Long slot | Adapt ART17 Lifeline. Keep entire string in square crop. |
| IC16 | flare pistol | 0.7 / 1 / Long slot | Adapt ART17 Harbor. Show broken-open silhouette on refill. |
| IC17 | pry bar | 1.4 / 1 / Melee | Adapt ART16 PryBar. Red bent toe, chipped black shaft. Pivot between palms, tip contact marker doubles as wedge. |
| IC18 | hatchet | 0.85 / 1 / Melee | Adapt ART16 WoodsHatchet. Retain swing rig. Tan heel wrap, flaked green eye. Add reverse extraction from board. |
| IC19 | dock hook | 1.2 / 1 / Melee | Adapt ART16 DockHook. White cord at hand span, asymmetric iron crook. Bind crate to tip until release. Extend reset on miss. |
| IC20 | scrap | 0.15 / 12 / Components | Adapt ART18 ScrapBundle. Two mismatched zinc offcuts, black ties. Remove top piece at bench. |
| IC21 | cloth | 0.05 / 12 / Components | Adapt ClothRoll. Frayed blue selvedge, soft flattened base. Pull strip along local tangent for repairs. |
| IC22 | resin | 0.08 / 12 / Components | Adapt ResinJar. Amber meniscus, white drip below threaded lid. Turn lid away at seal repairs. |
| IC23 | wire | 0.05 / 12 / Components | Adapt WireSpool. Black reel with copper free end. Unwind a short curve toward relay. |
| IC24 | cell | 0.35 / 12 / Components | Adapt BatteryCell. Large box, ceramic corners, inset polarity marks. Slide into lamp or speaker tray. |
| IC25 | ration | 0.3 / 3 / Components | Adapt RationTin. Stamped date and bent pull tab. Show peeled lid and empty interior. |
| IC26 | water flask | 0.55 / 2 / Components | Adapt WaterFlask. Navy sleeve, cork on cord. Tilt by neck, show empty/full line. |
| IC27 | filter | 0.1 / 3 / Components | Adapt WaterFilter. White barrel, three raised beads. Depress one per fill. |
| IC28 | patch lead | 0 / 1 / Protected gear | New I4 patch lead. 42 cm coiled blue cord, two 6 cm cream plugs and numbered collars. Pin ends independently to PA jacks. Sag middle curve after connection. |
| IC29 | striker | 0 / 1 / Protected gear | New K1 striker. 17 cm brass paddle, black felt handle, flattened head on wrist loop. Hinge at grip and add contact marker for manual bell test. |
| IC30 | line launcher | 0 / 1 / Protected gear | New L3 line launcher from Ota at M10. 32 cm ochre rescue spool inside a U handle. Separate rotating wheel and white guide loop. Extend rope curve only between painted traversal anchors. |
| IC31 | survey lens | 0 / 1 / Protected gear | Adapt SurveyLens at M17. Brass rim and crosshair, separate focus collar. Lift to eye, align E2 marks and lower. |
| IC32 | descent kit | 0 / 1 / Protected gear | New C4 descent kit at M24. 25 cm slate canvas bag with three orange rope turns, silver oval clip and web belt. Pin clip to marked ring. Extend rope with descent and coil on return. |
| IC33 | hooded lamp | 0 / 1 / Protected gear | Adapt HoodedLamp at M33. Sliding black visor, warm inset disk. Rotate shield to narrow light. Hang from pack hook. |
| IC34 | tin decoy | 0.28 / 3 / Field gear | Adapt TinDecoy. Ribbed silver can, bent tab, loose red bead. Rock on landing. Stop wobble with final rattle. |
| IC35 | wrap | 0.06 / 3 / Field gear | Adapt FieldWrap. Cream cotton spiral with pinned end. Stretch free strip between hands. |
| IC36 | brace | 0.4 / 3 / Field gear | Adapt DoorBrace. Yellow scuffed bar with rubber feet. Extend end to frame and settle under load. |
| IC37 | bolt bundle | 0.045 / 12 / Bolt | New B2 bolt bundle. Six 65 cm shafts, alternating ochre fins, two web ties. Instance two bundles at cap. Free one shaft at draw and mark recoverable fins. |
| IC38 | flare refill | 0.09 / 6 / Flare | New L1 flare refill. 12 cm red sealed tube with raised white ring and printed wave. Hand over by base. Dim ring on spent prop. |
| IC39 | shift token | 0 / 1 / Protected gear | Adapt ShiftToken. Scratched brass disk with a square bite and stamped ID. Pass edge-on at A2. Keep face consistent at M36. |
| IC40 | low optic | 0.25 / 1 / Fittings | Adapt ART16 LowOptic. Black tube, flip cover, separate lens. Place eye at exit ring. |
| IC41 | reflector | 0.15 / 1 / Fittings | Adapt Reflector. Sloped glass, enamel dot, dark frame. Test sky contrast. |
| IC42 | muzzle brake | 0.12 / 1 / Fittings | Adapt Muzzle Brake. Three dark lateral cuts. Slide to nose mount and move flash marker. |
| IC43 | sling | 0.1 / 1 / Fittings | Adapt Woven Sling. Split loop into two pinned ends. Drape beside arm on lower. |
| IC44 | rubber grip | 0.08 / 1 / Fittings | Adapt Rubber Grip. Diamond emboss with bare thumb oval. Refit glove pose over shell. |
| IC45 | padded stock | 0.25 / 1 / Fittings | Adapt Padded Stock. Stitched brown pad. Align to rear socket and adjust shoulder clearance. |
| IC46 | rain shell | 0.5 / 1 / Clothing | New rain shell. Hip-length waxed teal panels, welded shoulder seam, folded hood, two drain tabs. Weight hem to pelvis, crease elbow at aim, darken shoulders wet. |
| IC47 | quilted jacket | 1.5 / 1 / Clothing | New quilted jacket. Plum diamond panels, cord collar, cream lining. Inflate torso 3 cm over base, taper cuffs, compress shoulder under stock. |
| IC48 | quiet soles | 0.5 / 1 / Clothing | New quiet soles. Ankle canvas shoes, pale felt tread, frayed heel tabs. Separate toe roll, darken felt in mud. |
| IC49 | wading boots | 1 / 1 / Clothing | New waders. Knee-high blue rubber, twin raised ribs and orange pull loops. Bend at ankle with shin guard, add tide mask up to calf. |
| IC50 | mechanic gloves | 0.18 / 1 / Clothing | Adapt P2 V2. Carry mechanic knuckle seams to a new third-person pair. Transfer finger weights, test pinching a cell tab. |
| IC51 | climber gloves | 0.2 / 1 / Clothing | Adapt P2 V3. Preserve reinforced palm and add a matching world pair. Check finger curl on ladder and rope. |
| IC52 | bottle | 0.18 / 3 / Utilities | Adapt ART18 Bottle. Preserve intact glass and eight shard actions. Offset dusty label. Hide intact object at impact, remove sharp debris collision. |
| IC53 | chalk pouch | 0.15 / 3 / Utilities | Adapt ChalkPouch. Squashed linen square with knotted mouth. Burst white footprint cards on landing. |
| IC54 | cold flare stick | 0.1 / 3 / Utilities | Adapt ColdFlareStick. Frosted green rod, black hook, inner luminous strip. Bend to light, fade from tip. |
| IC55 | paint pot | 0.3 / 3 / Utilities | Adapt PaintPot. Dent the red rim, leave cream lid. Separate lid on hit and project local splash. |
| IC56 | antiseptic | 0.12 / 3 / Utilities | Adapt Antiseptic. Brown cylinder with white safety collar. Tip onto cloth, hide cap in other palm. |
| IC57 | heating sachet | 0.08 / 3 / Utilities | Adapt HeatingSachet. Flat rust envelope, diagonal tear notch. Crumple once between palms. |
| IC58 | coffee | 0.18 / 3 / Utilities | Adapt CoffeeMug. Blue enamel, white ring stain. Rotate handle clear of lip. Steam at stove only. |
| IC59 | trauma pad | 0.22 / 3 / Utilities | Adapt TraumaPad. Sealed cream square, two red tabs. Peel upper sheet, press to sleeve. |
| IC60 | fuel can | 1 / 4 / Fuel unit in one can | Adapt FuelCan. Olive rectangular body, recessed X, black cap. Tilt by top loop, show four embossed units. |

Base caps follow the production run for primary ammo, kits, plates, boosts, frag, smoke and stun at 150 / 3 / 3 / 2 / 3 / 2 / 2. The olive pack doubles these. Story extras stack to three, bolts to 12, flares to six, materials to 12 each. Fuel rides in one four-unit can. One ammo unit feeds one round of the four conventional primaries. A loaded gun keeps its magazine when stored. Show mass and remaining capacity at pickup. Render-icons.csv lists unit weights. Loaded rounds count within weapon mass.

#### Loot where it belongs

#### Supply generation

Give each primary expedition a guaranteed opening cache containing one field heal, 30 compatible rounds and one appropriate utility. Boss checkpoints restore the actual entry stock and a fixed arena cache. P15, shove and environmental routes keep every encounter solvable at zero primary reserve. On Standard, start M01 with AR 30/90, P15 15, a pry bar, two kits, one plate, one boost, two frags, one smoke and one stun. Keep the pack on the street.

The table describes one bonus roll per searchable container. Choose a family by place, then roll once. Unique story items and guaranteed supplies sit outside the table. A roll gives one item unless specified. Label private property. Show a short empty take animation only for containers the player deliberately checks.

| Container | 1–45 | 46–75 | 76–95 | 96–100 |
|---|---|---|---|---|
| Clinic | Wrap | Antiseptic | Medkit | Trauma pad |
| Kitchen | Ration | Bottle | Coffee | Boost |
| Vehicle | 2 scrap | 1 fuel | Cell | Plate |
| Rail or guard | 30 ammo | Plate | Smoke or stun | Frag |
| Workshop | 2 scrap | Wire | Resin | Fitting voucher |
| Trail or ferry | Flask fill | 2 bolts | Cold flare stick | Filter |

Store a stable seed per container and its remaining quantity. Reloading cannot reroll it. Cleared homes never refill. Depots receive a marked resupply once at act transition. Roughly one in five ordinary infected carries one personal remnant or small material. No farming a respawned boss for a second weapon. A dropped quest item returns to the giver’s locker.

#### Making and trading

| Recipe or service | Cost | Result |
|---|---|---|
| Field wrap / decoy | 2 cloth / 1 scrap + 1 wire | One wrap / one tin decoy |
| Stove / filter | Water + ration / 2 cloth + 1 resin | Two coffees / one three-use filter |
| Repair / brace | 2 scrap + 1 resin / 2 scrap + 1 wire | Restore 40 tool condition / one barricade |
| Bow / heat | 1 scrap + 1 cloth / 1 resin + 1 cloth | Two bolts / one heating sachet |

Use depot tickets. One salvage bundle earns 4, a side story 12. Buy a ration for 3, wrap 4, ammo 8, fuel 5, plate 10, kit 12, fitting 20. Buyback excepted, merchants pay half, rounded down. Free drinking water, a story loan kit and shelter never depend on trade.

**Exit test.** Lay out all 65 subjects at I1 in a temporary review scene. Inspect silhouettes at 48 px on light and dark backgrounds. Give new icons a 512 px transparent master and matte. Prove a full inventory, pre-release cancel, interrupted seat, wet sleeves, both aim modes, storage and reload without duplication. Keep story gear recoverable at the next service hatch.

<a id="phase-2"></a>

## Phase 2 — Assemble the valley, roads and lived-in districts

Choose an 8 × 6 km planning rectangle, or 48 km². The 30 × 30 alternative covers 900 km², 18.75 times as much ground. Reserve 6 km² for cliffs, deep water and scenic edges. Target about 42 km² with traversal, including shallow water and skiff routes. Measure actual reachable area on the finished navigation mesh. Caves and interiors overlap the footprint.

### A street inside a much larger place

The production branch describes one 160 × 160 m arena, 0.0256 km². The proposed rectangle covers 1,875 such footprints. Keep Sector 07 centered at 1 km east, 1 km north. Add local X in kilometers to east and subtract local Z in kilometers from north. West Road spawn becomes (0.944, 0.964), the pad (1, 1) and the clinic center (0.959, 0.959). Preserve the clinic doors at local Z 36 and 46. Keep the original five-wave arena as a separate ruleset.

### Reading the atlas

The southwest corner is (0, 0). Each letter covers 2 × 2 km. North is up. Each numbered anchor has two entries, a reason to visit and a signature find in Locations.csv. The four anchors in each district connect in a walking loop 1–2–3–4–1 with a shorter 1–3 link earned when its main route is solved. Show shortcuts with a double stripe. Open a dry cot at each refuge. The district pages specify additional spaces between anchors.

Every 120–220 m on primary footpaths add a meaningful decision such as a locked yard, a sight line, tracks, a tool cache or an alternate crossing. Leave intentional long vistas on the ridge. Avoid repeat interiors on adjacent blocks. Audit each main travel leg in both directions with map pins off.

| North to south | West 0–2 | 2–4 | 4–6 | East 6–8 |
|---|---|---|---|---|
| 4–6 km | A Crown Mine | B Pine Line | C Lake Vela | D Spill Crown |
| 2–4 km | E Chalk Step | F Civic Steps | G Crosswire | H East Works |
| 0–2 km | I West Road | J Ration Row | K Rail End | L Reed Port |

### Routes that remember

| Cross-district edge | Unlock and evidence in the world |
|---|---|
| I4–J1, J2–K1, K2–L1 | Open the clinic fence in M02, the coal passage in M05 and the freight gate in M08. New orange signs mark each. |
| L4–H1, H3–G1, G2–F1 | Raised bridge after M12, rooftop cable walk in M14, hotel shutters at M15. |
| F4–E2, E4–A1, A4–B1 | Survey trail in M17, dry shaft in M18, high path at M21. Each keeps a lower walk back after power loss. |
| B4–C1, C4–D1, D3–H4 | Firebreak in M23, crest bridge in M25, penstock in M26. High hotel footpath replaces exposed mud at spill warning. |
| G3–F3, F3–J4, J4–K3 | Witness route in M30, cart overpass in M31. Open both lanes for the return. |
| I2–E1, E1–A3, G2–K2 | M34 relief bypass and quarry lift. Exchange freight link starts with the trial train in M32. |

### Ways to travel

A foot crossing at 4.7 m/s takes about 28 minutes straight across eight kilometers before obstacles. A practical 1 km walk at 3 m/s is 5½ minutes. Give the first long return a shortcut. After M06 let Lev signal a rail cart K2–J1–I2. After M12 extend through L2 and H1. M32 joins all visited refuges via scheduled transfers. Show the vehicle and two lines of conversation, with a skip after boarding. Advance daylight by the route distance at its travel speed. Never skip an active pursuit or a loaded escort.

Road travel uses marked, continuous stretches of West Road, the southern market road and East Works bypass. Restrict heavy vehicles to roads with adequate clearance. The foot network works without fuel. The skiff uses L1, L2, L3 and L4 moorings. M37 opens a supervised cable staging transfer. A test car cannot evacuate passengers until all three safety conditions are met.

### Streaming proposal

Use 250 m sectors, 32 × 24 across the rectangle. Keep a 3 × 3 neighborhood live on foot and preview the next two along the velocity vector. Major interiors get vestibules and independent light data. Save moved crowds as count, type, destination and last crossing. Never unload an occupied car, active pursuit or a quest mechanism mid-motion. Treat the first nine sectors as a performance experiment. A whole-valley single file is an unproven packaging assumption.

### Which buildings to take

Take P7 ART09_I1_WestRoad_Clinic, ART11_I4_Deni_Cottage, BLDG_D4_Master_relay and P7_ModularKit_And_Interactions exports. Adapt other shells from P7_66_Buildings_Catalog.blend by the exact object names below. Its I1 and I4 stand in only at distance. G05 phase05_buildings_interactive offers an alternate blockout and interaction reference. Do not add its reported 68 to the P7 count. The 66 comprise 48 landmarks and 18 home variants.

Use MOD_Wall_Solid, Door and Window on a 4 m grid with slate 4 × 4 roofs, 3 m stair flights, conduit racks and vertical ladders. Pair FRM frames with matching INT hinged, sliding, chained or broken doors. Reuse sash, casement, shutter, drawer, cupboard, switch, valve, lever and lift cage. Split PROP barricade and crate destruction states. New outposts below each use two adjacent 4 m bays, a roof over one, a counter facing the path, a rear gap and one searchable cabinet. Offsets are proposed from the named anchor. They provide directions and salvage, never another required key.

**New moving parts in the atlas.** For each described addition keep the shell origin at threshold center. Snap separate control, moving part, interaction point and blocked/open collision to that root. Place controls 0.85–1.25 m high, allow 1.5 m turning space and keep a second route usable. Use 4 cm raised symbols plus painted labels. Moving decks need stationary landings, warning state, indexed stops and a recovery ladder. Dress the listed find inside the route, visible from the return side. Existing location facts follow Locations.csv and Districts.csv. The last column specifies new work or dressing to check on the shell.

### A · Crown Mine | refuge A3

Cold limestone, rust hatches, pine frost. Vent towers above the cloud. A1 to A2 is a low tunnel. A lift rises 65 m to A3. Cross a roof spine to A4. Protect the return with a descending cage. Workers light the upper floor after M20. Clingers above white dust and unheated stairs below.

**Outpost A5** · A1 east 180 m · Fan hut / ribbon windsock / spare filter / fan duct

| P7 source | E, N km | Access | Action / find | Add or stage |
| --- | --- | --- | --- | --- |
| BLDG_A1_Extractor_stairs | 0.55, 4.31 | Rock stair or fan duct | Read airflow ribbons / Filter | Hang three frayed ribbons over fan throat. Pivot grate inward. White dust reveals overhead clinger. |
| BLDG_A2_Gallery_grille | 1.23, 4.60 | Mess hall or supply slot | Pass a token through / Ration | Waist-height brass slot through black grille. Finger clearance both sides. Rear mess light frames Ana. |
| BLDG_A3_Ridge_shelter | 0.92, 5.28 | Freight lift or ladder | Count the beds / Wrap | Tier bunks around central lift, stripe freight edge. Clear a 24-bed annex behind flag curtains. |
| BLDG_A4_Listening_post | 1.69, 5.54 | Ice path or service cabin | Trace an echo / Cell | Low roof catches snow. Isolate short caster and chalk scuff from writing desk. Open downhill hatch. |

### B · Pine Line | refuge B2

Copper pylons in a dark conifer saddle. Amber studio glass. Chair line runs above a fire road. Studio has two glazed rooms and a rear booth. A suspended cable guides the player back to the tower. After M35 the horns turn away from the railway. Listeners track metal paths.

**Outpost B5** · B2 south 160 m · Needle hut / broken vane / bolts / pine shelf

| P7 source | E, N km | Access | Action / find | Add or stage |
| --- | --- | --- | --- | --- |
| BLDG_B1_Chair_station | 2.25, 5.31 | Loading bay or chair line | Balance the chair / Wire | Number paired chairs, suspended boot rack and a brass level. Make chair platform a separate moving deck. |
| BLDG_B2_Lookout | 2.60, 4.54 | Fire stairs or pine shelf | Check a signal flag / Bolt bundle | Wrap fire stairs around red beacon. Three vane pivots above a glass map case. Bare pine shelf below. |
| BLDG_B3_Radio_studio | 3.16, 5.57 | Glass hall or sound booth | Splice an order / Tape copy | Forked pine framed twice in angled glass. Separate reel spindles, splice lever and lamp behind frosted window. |
| BLDG_B4_Firebreak | 3.70, 4.72 | Shed ramp or fallen tower | Turn three horns / Flare | Three turntable horns above a scorched bowl. Flat rear inspection plates cast long shadows. Peelable bark at ramp. |

### C · Lake Vela | refuge C2

Turquoise drowned tile, pine needles and tilted umbrellas. East-west promenade with two dry roofs. Hotel kitchens link a raised pool rim to luggage lifts. Provide a high outer route past the lake. Spill warning covers the low promenade after M24. Waders occupy lit shallows.

**Outpost C5** · C1 west 130 m · Lost luggage / red parasol / dry wrap / tram stairs

| P7 source | E, N km | Access | Action / find | Add or stage |
| --- | --- | --- | --- | --- |
| BLDG_C1_Resort_gate | 4.31, 4.55 | Lake tram or hotel ramp | Mark the high flood line / Cloth | Blue flood ticks climb gate pillar. String canceled luggage tags across low entry. Roof flags mark high path. |
| BLDG_C2_Lake_infirmary | 4.64, 5.30 | Roof or luggage hoist | Lift medicine boxes / Medkit | Divide linen beds from loading edge by a glass wall. Trolley handle flips, loose room digit rotates. |
| BLDG_C3_Drowned_hotel | 5.30, 5.02 | Pool balcony or kitchens | Drain the pool / Filter | Build pool as empty tiled shell with stepped rim, twin intakes, high kitchen pass and movable water plane. |
| BLDG_C4_Cable_landing | 5.74, 5.61 | Promenade or service rail | Lift a ballast car / Brace | Yellow cable stripe crosses passenger rail. Eight footprint pairs, ballast carriage, folding guard and load pointer. |

### D · Spill Crown | refuge D1

White concrete arcs over a black basin. Warning lamps reflect in spray. Face D4 across moving grid gates. Connect the crest office above D2 to the penstock below. Three gantries converge on the final bell. M39 stills the lamps for the first time. A mass beyond the road obeys the PA.

**Outpost D5** · D3 west 190 m · Gauge shed / black float / spare battery / trench

| P7 source | E, N km | Access | Action / find | Add or stage |
| --- | --- | --- | --- | --- |
| BLDG_D1_Crest_house | 6.33, 5.32 | Footbridge or ridge path | Signal the departure / Plate | Frame far ridge in square window. Eight test drums in two fours. Hang separate brass return bell over platform. |
| BLDG_D2_Counterweight_hall | 7.14, 5.65 | Gallery or catwalk | Lock a moving arm / Scrap | Expose weight runway behind mesh, keep inspection flags legible from both levels. Pin housing opens at rest. |
| BLDG_D3_Penstock_stairs | 7.61, 4.42 | Stairs or basket | Measure the load / Cell | One hollow tread above a brass plaque, basket with folding lip. Dry bypass under overhead pressure pipes. |
| BLDG_D4_Master_relay | 6.62, 4.65 | Valve arch or dry trench | Stop Lev’s voice / Patch record | Fan three grated lanes around a relay cabinet. One thick lead reaches a hand-height patch bay. Leave room for Choir. |

### E · Chalk Step | refuge E1

Exposed bench quarry, lemon survey poles, narrow shadows. Two switchbacks around a deep cut. One accessible lift and two foot grades. The sump opens into a lit service tunnel. Pumps lower the water in M18. Avoid downward sight traps and chalk sleepers.

**Outpost E5** · E3 north 150 m · Lime weighbridge / yellow scale / chalk / scree

| P7 source | E, N km | Access | Action / find | Add or stage |
| --- | --- | --- | --- | --- |
| BLDG_E1_Spoil_camp | 0.67, 2.46 | Trail or chalk ramp | Open the bypass / Water | Windbreak of old road signs. Blue bowl and rescue lead beside canvas survey table. Keep bypass visible through tent. |
| BLDG_E2_Survey_rim | 1.41, 3.14 | Pines or cradle rail | Align a mirror / Lens case | Pivot silver mirror on twin axes. Two sight stakes, split rock and pale crescent. Shield glint from noon washout. |
| BLDG_E3_White_pit | 1.67, 2.42 | Cradle or scree | Balance ballast / Scrap | Chalk-white chute frames two bins and a sliding grille. Loop whistle cord on dark cleat. Return ladder in shadow. |
| BLDG_E4_Sump_shaft | 0.51, 3.68 | Pump walk or drain | Route water pulses / Resin | Stripe two handwheels differently. Frog on wet wall. Animate water bands down shaft to reveal yellow footholds. |

### F · Civic Steps | refuge F1

Faded plum hotel plaster, cream canvas, green bath tiles. A terraced square fits between registry and theatre. Street colonnade and interior lift lead up to the baths. Names appear on the hearing hall wall after publication. A crowd narrows the market exit.

**Outpost F5** · F2 south 170 m · Copy booth / violet stamp flag / blank tags / laundry court

| P7 source | E, N km | Access | Action / find | Add or stage |
| --- | --- | --- | --- | --- |
| BLDG_F1_Shelter_hotel | 3.54, 2.68 | Courtyard or laundry | Read numbered hooks / Ration | Number 48 hooks in six groups. Laundry hatch frames a trolley passage. One strip of fresh unpainted wall beyond. |
| BLDG_F2_Registry | 2.91, 3.41 | Lobby or dumbwaiter | Dispute a tag / Seal | Queue rails reverse into a sorting desk. Twin tag trays and chained seal under green lamp. Service hatch at rear. |
| BLDG_F3_Public_baths | 3.68, 3.67 | Skylight or deliveries | Vent the steam / Wrap | Steam curtains between waist-high tile dividers. Brass vent rods and a dry chair. Light ceiling exit through haze. |
| BLDG_F4_Hearing_hall | 2.31, 2.94 | Stage door or stalls | Break the sound loop / Ammo | Horseshoe stalls around removable lectern. Hinged seat B12. Hang acoustic curtains clear of two aisle exits. |

### G · Crosswire | refuge G2

Blue ceramic insulators and peach apartment interiors. A high figure eight along balconies, a street loop below. Empty wire conduits connect listening stations without floor loading pauses. The M14 call turns on service lifts. Watch drop points above the ringing kiosks.

**Outpost G5** · G1 west 140 m · Splice kiosk / hanging blue loop / wire / cage stairs

| P7 source | E, N km | Access | Action / find | Add or stage |
| --- | --- | --- | --- | --- |
| BLDG_G1_Exchange_lift | 5.68, 3.05 | Roof or cage | Call a floor / Wire | Cage with perforated floor, mechanical floor drum and counterlamp. Align at every sill before gates open. |
| BLDG_G2_Phone_bank | 4.64, 2.47 | Cable alley or foyer | Match three callers / Cell | Three numbered cords cross an operator shelf. Privacy screen blocks notes. Give each line a distinct plug profile. |
| BLDG_G3_Balcony_flats | 4.35, 3.66 | Fire escape or kitchen | Hang a listening line / Cloth | Open kitchen hatch to fire stair. Sag washing line between two anchor eyes. Leave painted escape arrows below. |
| BLDG_G4_Relay_tenement | 5.24, 3.59 | Roof gap or stairwell | Intercept a promise / Boost | Chip one ceramic insulator. Loose receiver against a dented cradle. Trace scrape through balcony door to rear stair. |

### H · East Works | refuge H1

Oxide red beams, blue shade, cold puddles beside furnace spill. Pressed-paper stacks break up the west lane. Coil store overlooks two casting bays. Keep the overhead route exposed to silhouettes. The crane moves after M28. Shadows travel with working lights. Heat blocks the direct lane.

**Outpost H5** · H1 north 120 m · Tire bay / red jack / plate / truck gap

| P7 source | E, N km | Access | Action / find | Add or stage |
| --- | --- | --- | --- | --- |
| BLDG_H1_Convoy_gate | 6.58, 2.46 | Truck line or underpass | Read a lamp number / Ammo | Offset trucks into a gate. One lamp number reflects in a puddle. Place pedestrian bypass behind inspection booth. |
| BLDG_H2_Paper_press | 6.43, 3.29 | Roller deck or office | Copy a seal / Resin | Raised roller bed with side wheel, paper catch tray and mirrored stamp. Show stopped state with falling red pennant. |
| BLDG_H3_Casting_floor | 7.39, 2.74 | Crane stair or bays | Cool an apron / Plate | Two dark casting channels, an apron cooling rack and crane shadow. Pivot overhead hook away from stair on clear. |
| BLDG_H4_Coil_store | 7.66, 3.74 | Loft or penstock | Exchange a battery / Cell | Raised battery cradles with painted empty silhouettes. Cable tray drops to penstock. Isolate exchange lever. |

### I · West Road | refuge I1

Wet slate asphalt, cream render, green clinic sign, double pines. Original Sector 07 at center. Widen outward to garden paths and the household power run. One safe exit goes south behind intake. Power changes window light. M33 reuses the street under blackout. Guard the quiet entrance.

**Outpost I5** · I3 east 180 m · Garden pump / white sheets / flask tap / drain

| P7 source | E, N km | Access | Action / find | Add or stage |
| --- | --- | --- | --- | --- |
| BLDG_I1_West_Road_clinic | 0.959, 0.959 | North or south door | Pass the case / Medkit | Keep both clinic doors. Tray beneath shutter, cup cord, numbered bands and pharmacy slot on opposite approach. |
| BLDG_I2_Sector_07_pad | 1.00, 1.00 | West or east gap | Wind the phone / Pack | Retain painted H and three sight lanes. Field phone handle and folding cot behind low jersey barrier. |
| BLDG_I3_Blue_laundry | 0.48, 1.53 | Garden or attic | Change the feed / Cloth | Three linked laundry drums, colored feed cord, icebox and an attic skylight over a sloping garden shed. |
| BLDG_I4_Line_cottages | 1.69, 1.40 | Porch or cellar | Trace the PA / Wire | Porch meter and cellar lead converge at patched wall. Copper thread on sewing table points upstairs. |

### J · Ration Row | refuge J1

Dull orange awnings, bread flour, painted freezer doors. Stagger shops along a central sloping lane. A low alley connects the coal grate to linked attics. Give the cart two turning bays. M31 changes the tight shopping street into a marked evacuation path. Cold motors attract runners.

**Outpost J5** · J3 east 165 m · Milk stop / striped churn / ration / rear awning

| P7 source | E, N km | Access | Action / find | Add or stage |
| --- | --- | --- | --- | --- |
| BLDG_J1_Ration_hall | 2.36, 1.19 | Awnings or queue | Sort date stamps / Ration | Orange awnings show through flour haze. Separate date wheels, bread drawer and two queue gates. |
| BLDG_J2_Tin_alley | 2.88, 0.44 | Tunnel or arcade | Tap a pipe / Scrap | Pin a loose gutter above coal chute. Cut a reachable elbow. Sorted bottle bin at arcade ladder foot. |
| BLDG_J3_Cold_store | 3.23, 1.56 | Roof or storeroom | Start the freezer / Boost | Frosted doors hide a blue pilot light. Slide crate between freezer bays. Hand release on both faces. |
| BLDG_J4_Transformer_row | 3.70, 0.88 | Attics or court | Choose a live feed / Cell | Expose two feed paddles under separate ceramic symbols. Link attics by removable plank above cart lane. |

### K · Rail End | refuge K2

Galvanized sheds, red baggage, black wheel grease. Parallel tracks, diagonal passenger bridge, short underpass. Hold a clear yard sight line from K4 with warning lights above every moving route. The coach moves in M08. The return run opens a freight platform. Rail noise masks fast steps.

**Outpost K5** · K2 south 140 m · Signal hut / crossed boards / smoke / bridge

| P7 source | E, N km | Access | Action / find | Add or stage |
| --- | --- | --- | --- | --- |
| BLDG_K1_Ticket_office | 4.30, 0.68 | Chute or street | Unlock the window / Flare | Hinged ticket pane faces two approach lanes. Place card punch on tether. Hide coal chute behind schedule board. |
| BLDG_K2_Coach_shed | 4.89, 1.19 | Apron or undercarriage | Release a brake / Ammo | Mark 48 coach seats as six bays of eight. Brake car sight window looks into occupied mechanism space. |
| BLDG_K3_Baggage_room | 5.22, 1.66 | Carousel or back alley | Copy the roster / Pack | Carousel bends around a copy desk. Dotted spur switch and a low lost-property drawer beneath red suitcase. |
| BLDG_K4_Dispatch_perch | 5.63, 0.94 | Tracks or bridge | Set the points / Stun | Elevate sight booth over both points. Twin striped stops, crawl gap, opposite signal levers and rehearsal board. |

### L · Reed Port | refuge L2

Silver reeds, faded yellow pontoons, low roofs and tide paint. Use four moorings as corners of a channel loop. Link the market roof and the stranded bow by ladders. Keep dry edges in view. The low lock becomes walkable in M11. Shifting water hides bodies but leaves a tell.

**Outpost L5** · L2 west 175 m · Bait shop / cork crown / filter / plank walk

| P7 source | E, N km | Access | Action / find | Add or stage |
| --- | --- | --- | --- | --- |
| BLDG_L1_Boathouse | 6.22, 0.95 | Siding or reed walk | Launch a skiff / Resin | Skiff rolls on sloped timber rails. Knot board and chipped oars face reed walk. Moor empty hull for joke. |
| BLDG_L2_Ferry_market | 6.85, 1.50 | Fish gate or pontoon | Set two moorings / Water | Three pontoons form a broken rectangle around fish stalls. White rings, slack floats and ladders at corners. |
| BLDG_L3_Grounded_boat | 7.39, 0.56 | Hatch or cabin | Inspect the hold / Smoke | Heel tug toward sandbar. Open skylight over compass and numbered drawers. Leave twin passages around mast. |
| BLDG_L4_Eel_lock | 7.71, 1.28 | Rack or lock wall | Read the tide / Filter | Yellow teeth on tide dial, pivoting rack and dry locker. Retract water from plank before inviting crossing. |

### Home assembly and addresses

#### The house in which time stopped

> First environmental prototype   /   I4, the line worker’s cottage. Give a stranger enough evidence to tell who lived here, what interrupted dinner and how to get out.

#### A connected floor plan

Use a 10 × 12 m plaster cottage. North faces the yard. Enter from the south through a mudroom with wet boots, a raincoat, a fuse panel and a short bench. Left is a sitting room with a copper cup hanging by the radio. Right is a kitchen where the cooker is cold and two bowls have skins on the soup. A pair of low hatches connects the rooms across the mudroom bench. The rear hall joins the pantry to a bathroom and the back door. Stairs from the hall reach a bedroom, a narrow sewing room and a window onto the shed roof.

A ceramic patch on the kitchen floor matches shards under the table. One chair lies by the front door with a telephone line tied to its leg. Follow it upstairs to the bedroom. Its owner has rigged an inexpensive alarm and escaped across the roof, leaving a crescent of flour on the sill. A later visit finds fresh boot prints going in. Deni has come home.

#### Five minutes of possible play

| Place | Quiet choice | Costly alternative and world change |
|---|---|---|
| Porch | Read a scratched bell plate and knock twice. | Force the swollen door. The latch can no longer keep walkers out until repaired. |
| Kitchen | Take the ladle off the line before opening a drawer. | Pull hard. Metal clatters and a sleeper outside approaches the window. |
| Sitting room | Turn the volume down to listen privately. | Leave it high as a decoy. An answering call comes from a different cottage. |
| Stair | Step across a loose tread by its darker nail heads. | Let it creak to draw an upstairs watcher down, then go out the serving hatch. |
| Bedroom | Return Deni’s meter to its case for a later repair. | Borrow it to reveal the shortcut now. Deni asks for it at the next meeting. |

#### What stays changed

Persist each door angle band, latch, broken pane, open drawer, alarm, power state, meter owner, looted slot and refuge occupancy. Re-entry restores the room before the camera sees it. The final tableau depends on those facts. If the player took the meter, the repaired receiver sits unfinished beside a handwritten IOU.

#### Build rooms around people

#### Housing program

Target 72 fully enterable homes. Homes.csv specifies a household, location and interaction for each. Put six in every district as a mix of worker quarters, flats, cabins or family homes. Per district build one authored residence, three adapted homes and two damaged homes. Additional inaccessible shells need a visible reason such as collapse or flood. Mark occupied private space before entry. No repeated dead handle with a search prompt.

| Household and placement | Connected spaces and evidence | Action and alternate exit |
|---|---|---|
| Two-up cottage · I, J | Mudroom, kitchen, sitting room, pantry, bath, bedrooms. Hand-me-down gloves dry above the heater. | Read a meter, reset a bell or climb from the sewing room to the shed. |
| Rail lodging · K, H | Boot wash, shift kitchen, bunk aisles, lockers, washroom and back stoop. Only the night beds are still made. | Match locker stamps. Pull a folding partition into cover. Leave by coal ramp. |
| Flood house · L, C | Water line in a downstairs shop. Upstairs kitchen, net loft, sleeping alcove and deck. | Lower a dinghy, hang nets to slow pursuit or jump to the next deck. |
| Walk-up · F, G | Vestibule mail, distinct flat doors, galley, living room, bath, balcony and roof tanks. | Hear a neighbor through a vent. Trade on the landing. Climb the fire escape. |
| Quarry terrace · E, A | Shared wash yard, boiler, family room, pantry, bedroom and angled rock cellar. | Divert steam, shove the coal bin or take the cellar connection. |
| Keeper cabin · B, D | Weather vestibule, instrument desk, kitchen, paired bunks and underfloor store. | Pull storm shutters, light the porch or crawl beneath the generator grating. |

#### Modular Blender kit

Work on 0.25 m snaps. Model interior and exterior faces, deep reveals, lintels, pipes, wiring, skirting, door leaves, window sashes, breaker boxes, stairs with under-stair volumes and weathered roof backs. Fit plumbing vertically. Each room gets one use, one human trace and a clear path. Vary occupation, income, repairs, season and interruption before swapping colors. Give each authored house a unique skyline and domestic object.

Aim for a 1.1 m clear opening, 1.25 m circulation and at least one 1.5 m turn near the exit. Verify the 0.43 m player radius, companions, wide enemies, sight rays, vault links, hands reaching both hinges and furniture collisions. Every occupied floor needs two exits, an accessible alternate route and cover that survives low detail.

Adapt the following catalog triplets in household order. Suffixes Authored, Adapted and Damaged select the source. Keep the same postal ID through damage states. Furnish only after both exits work. Use shared new furniture modules where absent. Give each bed a 2 × 0.9 m frame, mattress depression and separate blanket. Make a 1.2 × 0.7 m table with rounded corners, two 45 cm chairs, shelving at 35 cm intervals and a separate 12 cm deep family evidence tray. Vary displaced chairs, cloth, wall fade and light according to the household clue. The home count is independent of the evacuation roster.

- HOME_TwoUp_Cottage · all three conditions
- HOME_Rail_Lodging · all three conditions
- HOME_Flood_House · all three conditions
- HOME_WalkUp_Flat · all three conditions
- HOME_Quarry_Terrace · all three conditions
- HOME_Keeper_Cabin · all three conditions

| Home | Near | Household | Evidence of life | Interaction and consequence | Floor plan | Condition | Place in relation to anchor entrance |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A01 | A3 | Shift seamstress | A dozen shortened sleeves hang by length. The last still has pins. | Hang spare flag cloth between bunks and reveal the caretaker’s note about quiet hours. | Quarry terrace | Authored | 90 m southwest |
| A02 | A1 | Fan keeper | Paper swallows point at a grille. | Open a vent for direction. The draft slams an unsecured door. | Quarry terrace | Adapted | 140 m east |
| A03 | A2 | Night cook | The last pan fits only half the stove. | Slide it aside to find two dry rations for the gallery. | Quarry terrace | Adapted | 110 m south |
| A04 | A4 | Rock inspector | A thumb-smoothed notebook holds limestone chips. | Tap a hollow wall and uncover a tool niche. | Quarry terrace | Adapted | 180 m west |
| A05 | A3 | Sisters in adjoining rooms | A clothesline of messages crosses a collapsed stair. | Pull the line to read one last reply and recover cloth. | Quarry terrace | Damaged | 130 m north |
| A06 | A1 | Retired blaster | Hearing defenders still warm beside a kettle. | Cut the whistling stove before the sleepers turn. | Quarry terrace | Damaged | 160 m southeast |
| B01 | B2 | Fire watcher | A chair has worn a complete circle into the floor. | Rotate to a pencilled bearing and mark a clear ridge path. | Keeper cabin | Authored | 90 m southwest |
| B02 | B3 | Voice actor | A blanket tent encloses a kitchen microphone. | Duck inside to take a private radio call. | Keeper cabin | Adapted | 140 m east |
| B03 | B1 | Chairlift mechanic | A cracked chair hangs from exposed rafters. | Lower it for a step to a high medicine cupboard. | Keeper cabin | Adapted | 110 m south |
| B04 | B4 | Wildlife painter | An unfinished canvas places a deer on the fire road. | Swing the easel to hide the lit window. | Keeper cabin | Adapted | 180 m west |
| B05 | B2 | Twin apprentices | Two camp beds stand over one intact floor joist. | Shift a bed to cross the rotten boards safely. | Keeper cabin | Damaged | 130 m north |
| B06 | B3 | Overnight producer | A scorched recording slate sits in an ash pan. | Wipe the slate to reveal the studio’s alternate entry sign. | Keeper cabin | Damaged | 160 m southeast |
| C01 | C2 | Lakeside orderly | Towels line the stairs above each former water level. | Unroll a clean strip down the dry stair to guide an injured visitor. | Flood house | Authored | 90 m southwest |
| C02 | C1 | Boat painter | Sample boards float face down in the kitchen. | Flip one for a reflective signal plate. | Flood house | Adapted | 140 m east |
| C03 | C3 | Wedding photographer | Prints dry along the bedroom fan cord. | Turn off the fan before opening a fragile album for the journal. | Flood house | Adapted | 110 m south |
| C04 | C4 | Holiday porter | Luggage tags cover a tea chest used as a seat. | Tilt it into position as a step onto the porch roof. | Flood house | Adapted | 180 m west |
| C05 | C1 | Retired lifeguard | A split paddle braces a damaged wall. | Take the spare line without pulling the brace or use the safer balcony. | Flood house | Damaged | 130 m north |
| C06 | C3 | Bath attendant | A tilted bath still holds dry folded towels. | Pull its plug to drain the entry and expose a fallen locker key. | Flood house | Damaged | 160 m southeast |
| D01 | D1 | Pressure reader | A wall of colored string connects the windows to meter sketches. | Follow one to a blind corner that overlooks the lower floodgate. | Keeper cabin | Authored | 90 m southwest |
| D02 | D3 | Basket operator | The coat hook carries a homemade rope seat. | Lower supplies through the kitchen floor instead of using the stairs. | Keeper cabin | Adapted | 140 m east |
| D03 | D4 | Night announcer | A breakfast plate sits under a stopped clock. | Wind it for a ten-second mechanical diversion. | Keeper cabin | Adapted | 110 m south |
| D04 | D2 | Gate mechanic | Old valve wheels make a circular table. | Unclip a spare handle to open the pantry shutter. | Keeper cabin | Adapted | 180 m west |
| D05 | D3 | Window washer | A bent scaffold crosses a broken balcony. | Pin it to the sill and use the outside return path. | Keeper cabin | Damaged | 130 m north |
| D06 | D1 | Rescue diver | A cracked brass mask reflects the room upside down. | Use it to inspect a blind stair without leaning over. | Keeper cabin | Damaged | 160 m southeast |
| E01 | E1 | Quarry medic | Every household jar bears a handwritten injury date. | Compare the labels to find a sealed trauma pad behind a cracked jar. | Quarry terrace | Authored | 90 m southwest |
| E02 | E2 | Survey assistant | Survey lines cross a family map of walking holidays. | Stack two transparent pages to mark the shallow scree route. | Quarry terrace | Adapted | 140 m east |
| E03 | E4 | Pump crew | A blanket plugged into a cellar seam flutters. | Pull it to inspect the tunnel. Replace it to reduce the sound upstairs. | Quarry terrace | Adapted | 110 m south |
| E04 | E3 | Stone cutter | A home-made chess set is missing a rook. | Return a carved offcut to its base and open a hidden drawer. | Quarry terrace | Adapted | 180 m west |
| E05 | E4 | Roof repairer | Rain pours through one half of a shared bed. | Stretch a tarp to create a dry resting point. | Quarry terrace | Damaged | 130 m north |
| E06 | E2 | Kennel volunteer | The dog flap is jammed with limestone dust. | Clear it to see fresh tracks moving uphill. | Quarry terrace | Damaged | 160 m southeast |
| F01 | F1 | Volunteer teacher | Children’s absent names have been replaced by drawings of their bags. | Match an umbrella to a desk for a handwritten shelter route. | Walk-up | Authored | 90 m southwest |
| F02 | F4 | Stage carpenter | The dining table doubles as a tiny model theatre. | Test a working miniature stage curtain before the hearing. | Walk-up | Adapted | 140 m east |
| F03 | F2 | Retired clerk | A date stamp lies in a flattened loaf. | Check the impression against an evacuation slip. | Walk-up | Adapted | 110 m south |
| F04 | F3 | Sauna attendant | A folded uniform covers a ventilation wheel. | Turn it to clear the steam between two flats. | Walk-up | Adapted | 180 m west |
| F05 | F1 | Wedding tailor | A dress form blocks a fire exit in a damaged flat. | Roll it aside or move it to the window to cast a misleading shadow. | Walk-up | Damaged | 130 m north |
| F06 | F2 | Post collector | Pigeonholes have fallen through the ceiling. | Sort three cards to find a letter signed before the evacuation. | Walk-up | Damaged | 160 m southeast |
| G01 | G3 | Two estranged tenants | Two chairs face opposite sides of the same plugged vent. | Remove the cloth and listen to both sides of S12. | Walk-up | Authored | 90 m southwest |
| G02 | G2 | Repair apprentice | Cable offcuts are knotted into coasters. | Unravel one for wire or leave it on the table for Min. | Walk-up | Adapted | 140 m east |
| G03 | G1 | Lift operator | A row of slippers faces the lift doors. | Jam the call button to keep the cage on this floor briefly. | Walk-up | Adapted | 110 m south |
| G04 | G4 | Switchboard widow | The kitchen phone rings through a cup on a string. | Move the cup to the far room to relocate the sound. | Walk-up | Adapted | 180 m west |
| G05 | G1 | Roof gardener | Tomatoes grow through the broken roof glazing. | Roll the tank to water them and open a crawl route. | Walk-up | Damaged | 130 m north |
| G06 | G4 | Late-shift journalist | A scorched press card is pinned to the window. | Use the readable half to identify a voice in the exchange log. | Walk-up | Damaged | 160 m southeast |
| H01 | H2 | Mill steward | Signed wages dry over a cold iron. | Take a rubbing of a pay envelope and give it to Vik. | Rail lodging | Authored | 90 m southwest |
| H02 | H3 | Crane operator | A coat pocket is full of tiny paper cranes. | Follow the paper trail to a viewing hatch over the hot floor. | Rail lodging | Adapted | 140 m east |
| H03 | H1 | Convoy driver | One wall is a map made from postcards. | Pin the dashboard chit to the route to learn an early shortcut. | Rail lodging | Adapted | 110 m south |
| H04 | H4 | Battery technician | A dinner lamp runs off a charged spare. | Take the cell or spend the night in a lit room. | Rail lodging | Adapted | 180 m west |
| H05 | H2 | Printer | A fallen roller blocks the only dry mattress. | Push it into its cradle to open a warm cot. | Rail lodging | Damaged | 130 m north |
| H06 | H3 | Furnace worker | Ash coats everything except two fresh sets of boot prints. | Follow the second pair to a clean coat under the stairs. | Rail lodging | Damaged | 160 m southeast |
| I01 | I4 | Deni’s line cottage | Flour on a sill, wet boots and a trip line tied to a chair. | Disarm the kitchen bell, inspect the meter and leave via the sewing room. | Two-up cottage | Authored | 90 m southwest |
| I02 | I3 | Clinic driver | The face on a visor photograph appears on a wash-day calendar. | Match the coat from the car to its owner in S02. | Two-up cottage | Adapted | 140 m east |
| I03 | I2 | Airfield cleaner | An entire kitchen drawer holds bent windsock clips. | Clip up a red rag to see which way smoke will travel. | Two-up cottage | Adapted | 110 m south |
| I04 | I1 | Night nurse | The freezer contains sealed medical jars beside melting peas. | Recover a cold pack for the walk to the laundry. | Two-up cottage | Adapted | 180 m west |
| I05 | I3 | Plasterer | A drainpipe has punched through the back wall. | Fit a bucket to slow the drip and hear a hidden walker. | Two-up cottage | Damaged | 130 m north |
| I06 | I4 | Retired bus driver | A broken front room is full of route boards. | Shift one to expose a safe crossing behind the garden. | Two-up cottage | Damaged | 160 m southeast |
| J01 | J1 | Baker’s upstairs flat | A tiny bread oven feeds the adjoining kitchen through a hatch. | Send a warm ration to the queue or use the hatch to retrieve the baker’s ledger clue. | Two-up cottage | Authored | 90 m southwest |
| J02 | J3 | Freezer mechanic | A desk fan chills a row of bottled drinks. | Take a boost or switch the fan to cover quiet movement. | Two-up cottage | Adapted | 140 m east |
| J03 | J2 | Bottle collector | Every wall has a different color of sorted glass. | Pull one intact bottle without disturbing the metal rack. | Two-up cottage | Adapted | 110 m south |
| J04 | J4 | Electrician | A toy village lights up with the street circuits. | Preview how M04 will change one street or the other. | Two-up cottage | Adapted | 180 m west |
| J05 | J1 | Market singer | Loose awning cloth has fallen through an upstairs shop. | Tighten a cord to make a dry entry into the arcade. | Two-up cottage | Damaged | 130 m north |
| J06 | J4 | Produce sellers | A cracked window has been packed with orange crates. | Lift the top crate to reveal a family evacuation arrow. | Two-up cottage | Damaged | 160 m southeast |
| K01 | K2 | Brake crew | A service uniform has two left gloves sewn into its belt. | Trace a thumb patch to Bo and hear why he no longer wears one. | Rail lodging | Authored | 90 m southwest |
| K02 | K1 | Ticket inspector | A paper chain stretches over the bunk beds. | Unfold it to learn the coach numbering system. | Rail lodging | Adapted | 140 m east |
| K03 | K4 | Flag stitcher | An old railway map backs the sewing table. | Slide the lamp to locate a dry crawl path beneath the rails. | Rail lodging | Adapted | 110 m south |
| K04 | K3 | Porter’s family | There are luggage scales where the bathroom mat should be. | Weigh a pack to preview its load limit before a long escort. | Rail lodging | Adapted | 180 m west |
| K05 | K2 | Wagon cleaner | A collapsing coal rack leans on the rear gate. | Shovel a narrow opening to unlock the gate from outside. | Rail lodging | Damaged | 130 m north |
| K06 | K1 | Telegraph clerk | A dead receiver clicks whenever a cart passes the damaged window. | Jam its plate with a folded note to prevent repeated noise. | Rail lodging | Damaged | 160 m southeast |
| L01 | L2 | Dock witness | A jacket sleeve stitched with sealing wax hangs above a tide line. | Compare wax impressions for the packet hunt and dry a witness card. | Flood house | Authored | 90 m southwest |
| L02 | L1 | Net mender | A hairbrush is being used to space knots. | Repair a snag to open an alternate exit onto the dock. | Flood house | Adapted | 140 m east |
| L03 | L3 | Ship cook | Spoons mark the water level along the kitchen skirting. | Remove the noisiest before a wader crosses underneath. | Flood house | Adapted | 110 m south |
| L04 | L4 | Lock assistant | A wooden fish on a bedroom mobile points toward the sluice. | Spin it to see its painted yellow tooth and hear the lock clue. | Flood house | Adapted | 180 m west |
| L05 | L2 | Flood evacuees | A bathtub is lashed into a makeshift cargo boat. | Float a crate of blankets to the dry steps. | Flood house | Damaged | 130 m north |
| L06 | L1 | Lantern maker | Dented lamp shades cover a collapsed pantry window. | Hang one over the jetty lamp to cut glare and reveal the waterline. | Flood house | Damaged | 160 m southeast |

**Exit test.** Walk all 48 loops of entry through alternate exit, then all twelve district circuits in reverse. Check every home offset against slopes, rail clearance and outpost footprints. Move the outpost first. Confirm M01 doors and pad remain aligned and that a powerless return never needs a lift.

<a id="phase-3"></a>

## Phase 3 — Connect weather, wildlife, transport and the fragment hunt

### Terrain pass from ridge to delta

Adapt P8_Terrain_Trees_Grass.blend as a kit. Its terrain is a reference tile. Build the continuous heightfield against the atlas. Proposed elevation datum is L2 tide at 0 m. Place I at +18, J +15, K +9 and H +32. Terrace F from +45 to +72, G +40 to +66. E rim +120, pit floor +52, A1 +160 and A3 +225. B saddle +210, C lake +152 and D crest +166. Run the high basin east to D, then a stepped spillway south past H4 toward L4. Cut the E4 drainage tunnel separately and use a rising switchback to A1. At major grade breaks use viaducts or loops. Keep vehicle grades below 10% where possible and inspect crossings against interior floor levels.

- Take P8_Karst_Rocks, ScotsPine_Hero and Birch GLBs. Use pale rock strata in E and A, dense pines on B’s windward face and isolated birch at I and C. Extract ForkedPine_B3 as a unique mirrored clue. DeadSnag at B4, shrub and fern cards at G courtyards, reeds and cattails at L, wet sedge below D, dry fescue above E. Preserve open views from fire stairs. G07 provides alternate vegetation and a small ground-contact demonstration.
- Adapt P8 road curbs, puddles, ballast, obstacles, lamps, wires and chevron cards to snapped straight, bend and grade-change modules. Add 6 m two-way asphalt with 1 m shoulders, 3.5 m service lanes with passing bays, 2 m footpaths and 4 m bridge panels. Match rail gauge to P6 coach wheels. Use low painted stones at trail junctions. End scenery at impassable cuts, signed washouts and open water visible before the player commits.
- Bake representative grass clusters from Interactive_Grass_Field. Keep WalkerFoot_Collider as an authoring reference. Bend only near feet, recover from base outward and disable distant response. Preserve chalk tracks and dropped items in low detail.

### Water and weather

**Adapt G08** phase08_fluids_swimming. Use Pool_Drain_Sequence at C3 and SWIM_Tread_Water / SWIM_Freestyle_Cycle as reference. Use rain ripples in I and dam spill simulation as a bake source. **Branch P9** Water_Systems, VFX_Flipbooks and Swimming_Rig offer higher-detail alternatives. The swimming manifest lists Enter, Tread, Freestyle, Breaststroke, Dive, Surface, ClimbOut and Wading. Verify wrist continuity and scale. The water export lists a rain card action. Budget separate work for gameplay water levels.

| Site | New layers and motion | Player safety and persistence |
|---|---|---|
| I and F | Shallow masked puddles on cambered roads, ripple decals below gutters, dry rectangles under awnings. Steam strips at F3 thin when vented. | Wetness follows exposure. Puddle is never a swim volume. Keep shutter taps audible. |
| L2–4 | Transparent edge ribbon, opaque deep center, foam decals on piles, floating reed litter. Bind skiff and pontoons to level. | Show tide teeth above water. M11 drops low reach to plank. Ladders extend below low tide. Keep high catwalk. |
| E4 | Three nested wall stain bands, descending surface, mist cards and separate dry stair collision. | Mark pump completion in M18. Restore level before placing player. A top ladder works at any level. |
| C1–4 | Separate hotel pool and lake. Reveal tile numbers as pool drains. Lake warning adds floating debris and wet low promenade after M24. | Keep two roof routes dry. Pool state never drains the lake. Provide climb sockets at every corner. |
| D2–4 | Use opaque racing sheet under gantries, two crossed spray cards, short foam loops and low mist. Turn lamps off at M39. | Fence intake. Recovery landing upstream of visible hazard. Keep the final plug legible in reduced particles mode. |

Mark banks by shin, waist and swim depth. Use wade below waist, swim only with body clearance, surface at the nearest clear point. Holster while swimming. Provide a dry path beside every required crossing. Author overcast, dusk, blackout and cold morning from G01 looks. Save spill stage independently of time and cosmetic storms. Test silent cues with flow arrows, ladder stripes and captions.

### Wildlife and road life

Take five ANIM exports from P8, edit P8_Valley_Animals.blend for new poses. Use idle, move and reaction clips. Reserve death tracks for review. No hunting requirement. Keep G07 dog and crow as fallback motions. Never spawn animals inside an active cue or let them take an interaction prompt.

| Actor | Placement, action and new detail |
|---|---|
| RescueDog_E1 | Empty harness at E1, distant bark above E3, live dog on upper return trail. Add head tilt and a sit beside Kim after S15. Independent from infected B09. |
| ValleyDeer_B04 | Pair on B4 tree line. One looks up, both break uphill on horn. Give hind animal a pale ear tip. Clear route before M35. |
| CarrionCrow | Three perches on K2 coach, H1 lamp and F4 cornice. Lift away from noise in staggered order. Never answer the cup rhythm. |
| RiverEel_L4 | Thread the exposed rack at high water, dart under shelf as tide falls. Hide in deep pool at low stage. |
| RiverTrout | Three staggered loops at C1, face inlet and dart away from skiff. Cull near dry edge. No fish in drained pool. |

### Fleet dispatch

Take P6 individual p6_art10, art20 and art21 exports. Use p6_art10_hatchback and p6_all_vehicles_overview masters for modifications. G04 has an alternate cockpit, wipers and steering study, plus skiff oars. Compare dimensions before retargeting. Assign the West Road hatchback to I1, drivable utility van to H1 and a parked duplicate to I4 meter, drivable service pickup to E1 and a survey duplicate to E2, delivery van to J3, taxi to F1, ambulance to C2, flatbed to H3, salvage truck to H1, maintenance jeep to B2 and stripped wreck to K1. Give each a readable plate tied to its home. Keep the wreck immobile.

Rail coach K2, rail service cart on the I–J–K spur, crossing signals at K4, rowable skiff at L1, pontoon mooring repeated four times at L2 and grounded tug at L3. **New** brake-car interior uses the coach shell with folded steel linkages filling all passenger space. Add a broken bridge vista beyond K4 and a second stranded coach. For C4 build a suspended 3.6 × 2.4 m basket with waist rail, folding gate, overhead yoke, eight foot stencils and separate line wheels. Create an opposite landing beyond the D skyline as a contained ending set, with hut, return bell and eight numbered lamps.

#### Cars with a history

The existing West Road car at local (−59.5, 21) has seats, fitted doors and stripped glass. That placement comes from the earlier atlas. Use the P6 model for the new street. Preserve that car’s open window geometry. Make it a stranded clinic worker’s hatchback with a ferry chit, a cracked mirror, a coat used as a seat cover and one muddy rear wheel.

| Focus point | Player action and feedback | Persistent result |
|---|---|---|
| Driver door | Look through the missing window, reach in to lift the pin, ease open or kick it wide. Check swing space. | A soft click or loud impact. The swung door blocks the passage until moved. Fingers meet the actual handle. |
| Cab | Sit, look around, flip the visor for a photograph, open the glove box and read the duty card. | Find an address in I3. Dash clock shows when the car died. A spent compartment stays open or empty. |
| Wheel and stalk | Tap horn, hold for two seconds, flash lamps, run wipers, use hazards or play a stored radio call. | Charge drains. Lights draw attention at night. An outside survivor can reply. A flat battery clicks once. |
| Hood | Pull release from inside. Prop the hood, inspect condition, take or fit a cell, repair a belt with workshop parts. | Battery powers the PA or car, never both. Starting feedback distinguishes empty tank, missing part and dead battery. |
| Rear hatch | Use the duty key in the coat or pry the bent latch. Slide a first-aid box under the cargo net. | Pry noise carries 20 m. A broken lock cannot secure shared storage until repaired. Cargo persists by vehicle ID. |
| Outside | Brace at a push point and roll a stalled car downhill into a marked stop. Break intact side glass on other vehicles. | Route, sound, cover, shards and navigation update together. No repeated smash reward. |

#### A small unscripted rescue

Take the car’s cell to power Inez’s shutters. A later horn attempt produces only a click. A runner enters the lane. Lev can roll the car across it, duck into the trunk’s open sight break or trade for a battery and use the horn. When Deni returns from I4 he recognizes the coat and asks who got the power. The player answers with the world they left behind.

#### Driving and physical interactions

#### Fleet rules

Place one recoverable hatchback at I1, a harder-to-repair utility van at H1 and a high-clearance service pickup at E1. Each needs its key or a signed handover, charge, fuel and working running gear. Eight additional searchable vehicles per district include a delivery van, two cars, a taxi, ambulance, flatbed, salvage truck and maintenance jeep. Mark stripped wrecks with removed wheels and an inspection label. All searchable cars support doors, storage and inspection. Dashboard functions require power.

| Vehicle | Tank and range target | Tradeoff |
|---|---|---|
| Hatchback | 12 units at 1/km · 12 km | 50 km/h cap, four cargo slots, easy parking, poor on flooded roads. |
| Van | 16 units at 2/km · 8 km | 42 km/h, ten slots, slow reverse, loud side door and a portable bench. |
| Pickup | 15 units at 1.5/km · 10 km | 45 km/h, six slots, climbs quarry grades, exposed cargo can rattle. |

Use progressive acceleration and braking, camera-independent steering, reverse lamps, suspension compression, seat-height views and a low-speed parking assist. Mud extends stopping distance, flat tires pull toward damage and engine heat brings smoke before failure. Collisions trade speed for damage. No instant car explosions. Reject exits facing walls, use the other front seat or roof hatch, and offer a safe recovery to the last turnout when genuinely wedged. Move cargo with the vehicle. No fast travel while pinned.

#### Interaction language

At 1.8 m show one high-contrast verb. A tap performs a normal action. A held alternative slows a door or reveals force options with noise preview. Use reachable hand targets, object-specific sounds and material response. A locked door shows a chain, keyhole or live reader. Push chairs and light carts within bounded lanes. Carry a crate with both hands, lower it to shoot or hand it to an ally. Close curtains, open cupboards, turn taps, fill a flask, switch lights, mark danger, sit by a stove, patch a pane and barricade a door. Cosmetic books and dishes stay still unless deliberately authored as props.

#### Proof before multiplying

Build one furnished cottage, one parked car, a 500 m wet road and a working turnoff. Have testers enter, loot, distract, repair, drive, reverse, store and return after a save. Check mirrors or a clear rear camera, day and night instrument contrast, bullets through empty panes, passengers, ramp contacts, stuck recovery and streaming during a turn. If driving fails its performance test, retain the interactions and fixed transfers while the road system is revised.

### The impact trail

**New** shared shard master. Sculpt a lopsided 35 mm black glass wedge with one smooth bowl face and a raw silver seam. Add an off-center groove for each site's numeral on the journal replica only. Tilt the seam toward a grazing key. Make a 4 mm wrist splinter, shallow empty socket decal, loose pickup and paper rubbing. On contact draw dust toward the seam, flex two fingers then settle the hand. Replace flicker with a steady wedge in reduced motion. Keep location IDs independent of collection order. Within 8 m show direction, caption and optional vibration. Offer a prop hint after 30 active seconds. Inspect within 1.8 m and clear reach. A damaged holder exposes its fixed recess. On repeat show the empty recess.

| ID | First lead | Anchor | Site | Clue | Action | Return route | Reward |
| --- | --- | --- | --- | --- | --- | --- | --- |
| R01 | M01 | I1 | Intake tray | The tray hums through the split cuff. | Lift the first wristband. A black chip sticks to Lev's palm. | The pharmacy copy resolves the same intake event. | Knock and 100 charge |
| R02 | M05 | J2 | Tin alley | One gutter keeps ringing after the wind drops. | Pin the loose gutter and slide the chip out of its elbow. | Use the arcade ladder above the chute. | 1 facet |
| R03 | M10 | L3 | Grounded boat | A compass leans toward an empty locker. | Read the reflected number and open its matching drawer. | Reach the dry cabin from the skylight. | 1 facet |
| R04 | M13 | H2 | Paper press | A blank sheet has a crescent dent. | Stop the rollers and turn the inspection drum by hand. | Use the exterior service wheel behind the office. | 1 facet |
| R05 | M17 | E2 | Survey rim | One fleck glints off the survey line. | Align two marks on the mirror and lift the cracked stone. | Return by the lower pine shelf. | 1 facet |
| R06 | M21 | A4 | Listening post | The empty chair leaves a fourth scrape. | Roll the chair onto chalk and check the short caster. | Climb from the service cabin with the chair parked. | 1 facet |
| R07 | M25 | D2 | Counterweight hall | One flag rises against the stroke. | Lock the inspection arm at slack and open the flag housing. | Use the fixed landing above the bypass. | 1 facet |
| R08 | M29 | G4 | Relay tenement | An unplugged receiver scratches its cradle. | Trace the scuff across balconies to a chipped insulator. | Take the fire stairs after the call ends. | 1 facet |
| R09 | M35 | B4 | Firebreak | A pine casts a broken shadow across the horn plate. | Sight along the plate and peel a strip of charred bark. | Use the shed ramp after the horns move. | 1 facet |

### Speakers, secrets and return visits

Take G09 art14_pa_system.glb. Separate horn, service door, needle and routing dial for use. Branch P10_PA_System has a rig but its manifest flags 128 non-manifold cabinet edges. Inspect before substitution. Put a box at each refuge threshold and a horn facing away at the next anchor clockwise. Give the other two anchors one isolated horn each. I1 and I4 form the first wired pair. Route wire overhead or in marked conduit. Show a warm needle when unavailable and a falling needle as the line cools. Preserve last crowd destination across boundaries. Never route a player power to a story bell.

Adapt G09 display objects by removing their plinths. Take A2 locker, A3 boots, B2 vane, C2 trolley, C3 duck, D1 drums, D3 model, E4 frogs, F3 towel boat, F4 B12, I2 helicopter, J2 glass bin and L4 tide clock as mesh sources. Split joined parts for motion. Use ART33 plaque and tag bag at departure. Compare branch P10 Discoveries_And_StoryProps before filling gaps. Branch P10 icon studio supplies an alternate set for IC01–60. Compare at actual HUD size before choosing one style.

**New missing interactions.** Use twin reflective panels and a paper spool label at B3, triangulated brass stakes at E2, two keyed patch plugs and a spring-loaded dead bell at G, mirrored copper type and a wet reflection plane at H, stitched shirt hem and rotating drum pointer at I3, hollow hinged loaf on a weighing pan at J, a dotted platform dial and five-state paper stamp at K, and an idle rowing loop on grounded L1 oars. Build reward papers as double-sided 15 × 10 cm cards with readable inspect backs. Give each clue untouched, solved and collected states.

| District | Secret and clue | Solution and reward | Easter egg and trigger | Payoff |
| --- | --- | --- | --- | --- |
| A | A2 · Thirteenth locker. Twelve hooks cast thirteen shadows. | Swing the loose hook into the beam and open the wall panel. Find a hand-stitched glove finish. | A3 · Straighten three pairs of muddy boots. | Tavi quietly turns one pair backward on the next visit. |
| B | B3 · Clean room. A reel label shows a tree with two trunks. | Line up the studio mirrors with the forked pine. Slide out the hidden reel for Ana’s first weather report. | B2 · Aim the survey lens at all three weather vanes in a storm. | One points down at a handwritten apology from the roofer. |
| C | C2 · No room 6. A guest register skips a number. | Read the floor relief upside down and pull the room 9 trolley. Enter a dry linen cache with a trauma pad. | C3 · Return a rubber duck to the marked high-water line. | It floats past the same window in the last storm. |
| D | D3 · A dry note. One stair rings hollow underfoot. | Read the underside plate from the basket and open its matching inspection door. Unlock the old dam model for the journal. | D1 · Count eight test drums twice without moving them. | Rafi writes “still eight” on the test board. |
| E | E2 · Long noon. Two survey stakes have arrows pointing away from the pit. | Align their sight line at any hour using the lens projection. Lift a stone under the bent pine for a brass sight finish. | E4 · Turn both idle handwheels to point at the painted frog. | A second painted frog appears on the drain cover. |
| F | F4 · Balcony B. The usher’s map shows one extra seat. | Fold seat B12 and inspect the ticket underneath. Open the projection booth to view the town before the storm. | F3 · Leave a damp towel on the reserved chair. | The baths return it folded into the shape of a boat. |
| G | G2 · Nobody home. A switch tag lists the same extension twice. | Connect the two ends through G4. A cupboard clicks open on the landing. Find a tenant’s route map. | G3 · Ring the door marked “bell out of order” twice. | A hand changes the card to “intermittent.” |
| H | H2 · Negative space. A print block has a backwards tree. | Press it onto a clean scrap and follow the arrow to the pulp bin. Recover a rare copper grip finish. | H1 · Flash a parked truck’s lights at its reflection. | The security mirror reveals a tiny painted driver waving. |
| I | I3 · Lost wash. An embroidered shirt has a numbered hem. | Find the matching drum and turn the wheel to the stitched knot. Recover a family photo and 8 tickets. | I2 · Stand on the quiet pad for exactly five seconds after M08. | The dispatcher says “Too early.” A tiny paper helicopter drops from the board. |
| J | J1 · Missing loaf. The baker’s ledger is one loaf short every Thursday. | Weigh the display loaf against a tin. A hidden bread drawer contains the stove’s coffee mug finish. | J2 · Throw an empty bottle into the sorted glass bin. | A handwritten scorecard updates from zero to one. |
| K | K3 · Unclaimed. A suitcase tag names a platform that never opened. | Set the carousel to the rail plan’s dotted spur. Retrieve an unused ticket and a luggage patch. | K4 · Stamp an empty practice card five times. | Bo asks if the card survived all five waves. |
| L | L4 · Tide clock. The lock mural shows a fish under a yellow tooth. | Turn the dial until the tooth meets the fish and follow the exposed plank. Find a waterproof field notebook. | L1 · Sit in the beached skiff and row in place. | Ota calls out the shortest crossing on record. |

### Small games with an audience

| Activity | Rules and opponent | Reward and replay |
|---|---|---|
| Two taps · I1 | Inez knocks a sequence of two to five long or short taps. Repeat by timing or choose matching symbols. Win three rounds before two misses. | First win decorates the opening cup. Later wins get a new reaction from the onlookers. |
| Short line · K4 | Play Bo on a 3 × 3 track board. Alternate turning one elbow piece by 90°. Connect west to east before he connects north to south. Twelve moves is a draw. | Stamp the first winning route on the practice card. A draw lets the player go first. |
| Float test · L2 | Ota drops three sealed floats. Using two directional gates, guide at least two to the correct colored and numbered slip in one tide cycle. | The skiff gets a painted name. An untimed option advances one current step per input. |

### Release walk

1. Test I1–I4 in rain with both feeds, the P15 alone and all powers unused. Repeat with every gun and the three readers. Save while a crowd crosses the arena edge.
2. Travel all interdistrict links in both directions before and after each change. Recover a stranded vehicle, re-enter every wet zone from a dry save and confirm no submerged spawns.
3. Compare high and low detail at each clue. Open every household twice. Revisit all nine shard recesses after changing a machine state. Confirm eight facets maximum, no repeated rewards and no inaccessible detour before M38.
4. Run the three departures against actual seats, water and power. Profile the crowded yard, wet hotel and misty crest separately. Record reachable area, frame time and memory before accepting the 42 km² target. Audit lighting, collision, captions and rights on every chosen export.

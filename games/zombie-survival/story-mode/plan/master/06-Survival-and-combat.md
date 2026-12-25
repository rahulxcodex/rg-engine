# A day on the road

## Player loop

Wake at a cot. Read the forecast and roster. Carry two long weapons, the P15, one melee tool, six belt actions, clothes and the pack. Choose a job and trace two ways home. Listen before entering a block. Identify an exit, take what the crew can use and decide what noise is worth making. A return visit shows the result of that choice. Put surplus stock in the shared rail locker, feed a refuge or improve equipment before resting.

## Story rules  /  Standard

| Resource | Behavior and feedback | Escape from scarcity |
|---|---|---|
| Health and plate | 100 health. Begin at 25 shield. A hit deducts up to 75% of its value from shield first, rounding down. No passive healing above 25. | Quiet breath restores to 25 after ten safe seconds. A cot restores health after one ration. A medic clears a serious wound once per visit. |
| Wounds | A grapple or severe fall can cause one bleeding wound. Lose 1 HP per 4 s to a floor of 20. Holding pressure for 6 s stops the drain. | Wraps take 2 s. A bite leaves a visible bandage and a stamina penalty until treated. Lev is immune to turning. Treat the wound and its stamina penalty. |
| Stamina | 360 ticks, drain 1 per sprint tick, recover 2 per ordinary tick. At zero keep walking. A shove costs 60. | Boost lasts 900 ticks. Stamina doesn’t drain on sprint while active. Winded breathing is captioned. |
| Food and water | Start at 100 each. Per ten active minutes lose 6 food and 9 water. Below 25 lose 15% recovery speed per depleted bar. | At zero retain basic combat. Ration +45, safe water +55. Free meal and refill at every staffed refuge once per visit. |
| Wet and cold | Exposure rises 1 per 10 s in cold rain, drops 2 per 10 s under cover. At 70/100 hands sway 20% more. | Dry by a stove for one minute or use a heating sachet. Show visible breath, a sleeve shake and a muted meter. |
| Load | Soft limit 18 kg, 24 with pack. Over limit adds 15% sprint cost. Hard stop 6 kg above soft limit. | Offer a swap or mark a cache. Key items weigh zero and occupy a protected page. Never block a pickup needed for story. |

A world day is 96 active minutes, with 60 of daylight and 36 of dusk and night. Sleep until dawn or dusk at cots. Major story lighting uses a visible “wait until” prompt and a free time jump. Pause, dialogue choices and journal screens stop all clocks. Shelter transfers advance daylight only. Storm stage follows acts, never the sleep count.

# Firearms and tools

Figures below are starting values for Story. Three existing weapons retain their magazine sizes, base hit values and reload ticks. Survival keeps its current control balance except for the input repairs. The new roster never enters the five-wave economy automatically.

| Weapon and source | Damage · load · cycle/reload in ticks | Useful range · noise · carry | Identity |
|---|---|---|---|
| AR-30 · M01 | 35 · 30 · 6/87 | 45 m · 95 m · 3.3 kg | Automatic. Vertical climb after three rounds. Controlled bursts under signs. |
| S8 Breacher · M06 | 9 × 20 · 8 · 44/114 | 12 m · 115 m · 3.7 kg | One press per pump. Center pellet plus eight spread. Pushes an unarmored attacker at close range. |
| P15 · M01 | 28 · 15 · 13/65 | 24 m · 55 m · 0.9 kg | Semi-auto. Unlimited reserve. A reliable way out that makes noise. |
| Service rifle · M16 | 92 · 5 · 56/108 | 85 m · 120 m · 4.1 kg | Manually cycled. Read an armored gap with the low optic. |
| Coil carbine · M28 | 27 · 24 · 5/96 | 30 m · 70 m · 2.8 kg | Named for the coil works. Fires a three-shot mechanical burst with a 16-tick pause. Stops when empty. |
| Rescue bow · E1 | 78 · 1 · 45/48 | 35 m · 9 m · 1.8 kg | Draw and release. Recover a marked bolt on a clean hit. Partial draw reduces range. |
| Flare pistol · L1 | 12 · 1 · 45/80 | 28 m · 65 m · 0.7 kg | Illuminates a destination for 15 s and redirects unengaged dead. Occupies a long slot. |

## Shooting model

Conventional bullets use a center ray with an independent muzzle obstruction test. Give full damage to useful range, falling linearly to 60% at double range. Maximum ray 180 m in Story. Bow and flare use visible arcs. Tripled head damage on exposed ordinary targets. Legs take 0.7× and can stumble. Armor on marked plates absorbs 70% until broken. No damage scaling with player progression.

Start AR hip spread at 2°, aimed at 0.25°. Add 0.12° per sustained shot up to 1.5° extra. Recover after 0.18 seconds at 4°/s. An aimed first shot after settling has no random spread. Give shotgun a 3.7° outer cone. Offer recoil assistance without automatic targeting through walls. Let ADS sensitivity vary independently.

# Close quarters and field gear

| Tool | Reach · damage · stamina · recovery | Utility and risk |
|---|---|---|
| Pry bar · I1 | 1.4 m · 38 · 42 · 30 ticks | Quiet thrust, wedge a door or pry a cabinet. Prying makes a sharp report. |
| Woods hatchet · B1 | 1.1 m · 64 · 68 · 42 ticks | Short committed arc. Clear boards, rescue a pinned coat or chop wood. |
| Dock hook · L2 | 1.9 m · 30 · 54 · 39 ticks | Drag a loose crate or trip one unarmored target. A missed hook takes longer to reset. |
| Empty hands | 1 m · 5 · 60 · 24 ticks | Shove to create a gap. Hold a brace to survive a single ordinary lunge. Cannot stagger bosses. |

Use swept contact during the actual swing. Friendly bodies block swings without taking damage. Holding attack 0.5 s gives 1.5× damage for 1.5× stamina. A well-timed shove within 0.2 s before contact interrupts an ordinary bite. Worn tools work more slowly at zero condition. No mandatory tool breaks. Allow a one-press shove and an alternative to rapid escape tapping.

## Fittings and outfits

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

# Consumables and throwables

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

All thrown utilities use the cancellation contract in the control chapter. The three grenades keep dedicated bindings. Select an alternative utility with the wheel to replace one binding temporarily. Show its icon and name before accepting input. Restore the player’s preferred belt after a mission loan.

## Carry scale

Base caps follow the production run for primary ammo, kits, plates, boosts, frag, smoke and stun at 150 / 3 / 3 / 2 / 3 / 2 / 2. The olive pack doubles these. Story extras stack to three, bolts to 12, flares to six, materials to 12 each. Fuel rides in one four-unit can. One ammo unit feeds one round of the four conventional primaries. A loaded gun keeps its magazine when stored. Show mass and remaining capacity at pickup. Render-icons.csv lists unit weights. Loaded rounds count within weapon mass.

# Loot where it belongs

## Supply generation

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

## Making and trading

| Recipe or service | Cost | Result |
|---|---|---|
| Field wrap / decoy | 2 cloth / 1 scrap + 1 wire | One wrap / one tin decoy |
| Stove / filter | Water + ration / 2 cloth + 1 resin | Two coffees / one three-use filter |
| Repair / brace | 2 scrap + 1 resin / 2 scrap + 1 wire | Restore 40 tool condition / one barricade |
| Bow / heat | 1 scrap + 1 cloth / 1 resin + 1 cloth | Two bolts / one heating sachet |

Use depot tickets. One salvage bundle earns 4, a side story 12. Buy a ration for 3, wrap 4, ammo 8, fuel 5, plate 10, kit 12, fitting 20. Buyback excepted, merchants pay half, rounded down. Free drinking water, a story loan kit and shelter never depend on trade.


# Growth, shelter and difficulty

## Skills learned by doing

Award one training mark on each even-numbered mission through M24, for twelve total. Spend one per step in order within a discipline. Refit free at a rested bench. Optional jobs still grant people, routes and tools. Weapons and districts have no levels. Spend fragment facets separately on Resonance (pages 73-80).

| Track | First and second marks | Third and fourth marks |
|---|---|---|
| Dispatch | See an active speaker’s radius. Preview which route a crowd will take. | Delay a relay by five seconds. Combine two discovered horns into a single timed diversion. |
| Field care | Apply wraps while walking. Show injured allies through their own callouts. | Carry one extra kit beyond cap. Recover 10 health after a successful ally rescue, once per encounter. |
| Workshop | Inspect a vehicle from 5 m. Recover one extra scrap from a dismantled fixture. | Fit a handling part at a camp. Repair a stalled vehicle without returning to a garage. |
| Footwork | Reduce climb drain 15%. Quieter landings on dry ground. | Retain a two-handed carry through shallow water. One free shove after a successful timed brace, 20 s cooldown. |

## A refuge is a place to return to

Every district has a cot, drink, radio and locked chest. Add one bench for 4 scrap and 2 wire, a kitchen stove for 2 scrap and 1 resin or a weather station for 1 cell and 2 wire. Build all three eventually. Show each improvement as a changed room, an assigned worker and one new activity. A staffed hub never disappears. A bad diversion can temporarily close its front door, so preserve a second access. The central clinic, yard and ridge provide mandatory services regardless of construction.

## Difficulty and recovery

| Preset | Differences from Standard |
|---|---|
| Story | 65% incoming damage, double wound grace, 150% loose ammo, optional auto-brace and puzzle hints after 30 s. |
| Standard | Tables as written. Checkpoint at safe joints, before each boss phase and before every lasting decision. |
| Lean | 125% incoming damage, 75% loose ammo, faster night alerts and visible manual saving at cots. Retain boss and commitment backups. |

Keep remapping, narration, aim assist, one-button holds, high contrast, camera motion, flash reduction and difficulty independent. Preserve progress on change. Offer reduced gore, static horizon, mono captions and a text alternative for every sound puzzle. No locked ending or achievement for refusing assists.

# How a diversion changes the street

## Every call has a destination

Place one numbered speaker and a local service box at each of the 48 anchors. Mark the physical cone with its district letter and number. After tuning a box, the player can sample each connected cone without broadcasting. The receiver displays a direction, a rough crowd estimate, the nearest inhabited doorway and a recent status from a lookout. It never shows precise positions behind a wall.

A local wired call needs five seconds at the box and draws from building power. A remote transmission after M14 costs one cell and works across a discovered pair in one district. The M35 rehearsal links districts for a single scripted call. A flat panel can be hand-cranked for ten seconds. Story panels always have this fallback. Prevent rapid oscillation with a 45 s thermal reset on each cone. Show the needle cooling. A lamp or a paper flag is always available to signal people quietly.

| Intent | Sound and human interpretation | What the infected do |
|---|---|---|
| Clear one lane | Six-second maintenance tone. Workers shelter in place. | Unengaged listeners within 150 m move toward the cone. They investigate the source, then disperse locally. |
| Bring people across | A short call followed by the recipient’s two taps or flag. Nobody crosses until Lev signals again. | Call pulls within 65 m. The hand response pulls within 8 m. Let the player see the effect before committing. |
| Buy time | A prerecorded argument runs for 12 s. Inhabited rooms complain over the radio. | Nearby pursuers that lose sight investigate the argument. A visible target still takes priority. |
| Cut a line | Stop the active loop at its service box. Radio confirms the district is silent. | Crowds keep their last destination for 12 s before wandering. Existing danger does not disappear. |

## Worked encounter at West Road

Four walkers stand near the clinic. One sees Lev. Another is behind two solid walls, out of effective earshot. A street call turns the remaining two toward the helipad. Watch the silhouettes turn and check the map estimate. Slip behind the car, break sight, then open the rear door. The redirected walkers now sit at the pad exit. Inez warns Lev on the radio. A tin decoy moves them again, or the laundry path avoids them. A later visit retains the broken door and crowd location.

# What changes when you leave

## Room and vehicle state

Record the following fields with stable IDs. Small debris, temporary splashes and loose receipts can be cosmetic. Any item that supplies cover, weight, clues, noise, storage or access needs an authoritative state. Spawn it before the player or a pursuer can cross its threshold.

| Object | Possible states and transitions | Edge case to test |
|---|---|---|
| Door | Shut, cracked, open or blocked. Latch intact, broken, braced or repaired. Close quietly in 1.8 s or slam in 0.4 s. | When the swing volume is occupied, stop short and show what obstructs it. No trapping the actor in a wall. |
| Window | Intact, cracked, shattered, cleared or boarded. Use the pry bar to clear glass in 2 s. | Climbing through uncleared glass risks a wound. A cleared window remains safe after travel. |
| Cupboard | Locked, shut, open or emptied. Replenishment only for marked depot stock. | Taking half an ammo stack leaves the rest in its exact slot. |
| Power | Mains, backup, battery or dark. Record the attached cell’s unique identity and charge. | Unplugging a cell stops the connected light, radio, alarm or engine. A mechanical release still works. |
| Vehicle | Record pose, condition, occupants, cargo, keys, running state, tank, charge and four tires. | Save during a turn only at the next stable stop. A road failure restores the previous turnout with the same cargo and spent fuel. |

## A measurable driving loop

Start the I1 hatchback at 45% battery, two fuel units and one stuck door. A start costs 8% and a horn 4%. Lights cost 1% per 20 s. Driving replenishes 10% per km. The car stalls at zero fuel and coasts until stopped. A paid garage recovery costs 6 tickets. Once per act a staffed refuge can tow for free.

Accelerate the hatchback to 40 km/h in about eight seconds. Test braking from 40 km/h at 13 m dry and 21 m wet. Ease steering near the speed cap. The van takes 25% longer to stop. Forbid damage to protected groups with an early speed limiter at a visible barrier and an automatic parking boundary. Offer a camera with fixed horizon and independent look sensitivity.

# Second Bell · Missing assets and audio

**Production handoff · all 12 districts · story spoilers**
Based on the campaign, equipment atlas, district plans and [rg-engine commit f8202a58](https://github.com/rahulxcodex/rg-engine/tree/f8202a58a855524a039f1789bbc5a5be0a360a6d).

## Assignment

Complete the seven missing Lev sounds and supply four separate icon mattes. Then inspect the shared art sources against the checklists below. Create only what is absent, and adapt existing art where a moving part, pose or state is missing. Preserve approved files and stable IDs. Report each completed row with its source path, output path and test result.

| Queue | Evidence | Work |
| --- | --- | --- |
| [Record](#record) | 7 confirmed missing take IDs | Deliver 7 WAV masters and 7 OGG previews, 28 seconds of finished audio. |
| [Export](#export) | 4 standalone matte files absent under the existing naming convention | Extract or render from the matching icons. |
| [Supplemental dialogue](#supplemental-dialogue) | Additional district and PA scripts | Bind events and record separately. |
| [Inspect](#inspect) | Art may be inside shared scenes, generated at build time or partly animated | Check the equipment, cast, encounters, districts and finale below. These are work checks, not a count of absent files. |

## Record

The repository’s `assets/audio/second-bell/missing.tsv` independently lists these seven B061 takes. All other 1,454 IDs in `plan/audio/takes.tsv` match both a master and a preview. They remain pending review. Keep their performances intact.

Use `games/zombie-survival/story-mode/assets/audio/second-bell/` as the audio root. Each row requires `masters/<ID>.wav` and `staging/<ID>.ogg`. Offsets are source reel seconds. Export clips individually without the intervening three-second gaps.

| ID | Length | Reel window | Direction |
| --- | --- | --- | --- |
| `breath_brisk` | 5 s | 0–5 | Close light nasal breathing after brisk walk, two ordinary cycles. |
| `breath_exhausted` | 6 s | 8–14 | Three short mouth breaths after sprint, ragged inhale, declining effort. |
| `pain_breath` | 3 s | 17–20 | Low swallowed pain inhale, press air out through teeth. |
| `cold` | 4 s | 23–27 | Unvoiced small shiver and involuntary short breath. |
| `cough` | 3 s | 30–33 | One muffled cough into green cuff. |
| `dive` | 3 s | 36–39 | Full breath held, lips seal. |
| `surface` | 4 s | 42–46 | Surface gasp and wet exhale. |

Match Lev’s existing B061 shove, climb and brace recordings. Use dry mono, 48 kHz 24-bit PCM WAV and 48 kHz Vorbis OGG. Leave natural tail room within each length. Keep peaks below −1 dBTP. No words, music, slates or processing for rooms or radios. The previous reel failed. Work from these seven directions only.

Check each pair for decoding, timing, clipping, unintended speech and audible starts and ends. Update the manifest with actual source, activity, levels, OGG SHA-256 and pending review status. Clear only delivered rows from missing.tsv. Verify 1,461 distinct IDs with both formats. Test walking, exhaustion, pain, exposure, coughing and the underwater transition in that order. Hush must leave breath and cough audible.

## Export

Under `games/zombie-survival/blender/renders/second_bell_phase1/`, the five color icons exist. IC62 already has a separate matte. Match its channel convention and compare edges against the existing color image at 512 px and 48 px. Reuse valid alpha if present.

- [ ] IC61 · `ic61_tram_clerk_t6/icon_512_matte.png`

- [ ] IC63 · `ic63_kiln_bell_k4/icon_512_matte.png`

- [ ] IC64 · `ic64_snowglass_s3/icon_512_matte.png`

- [ ] IC65 · `ic65_ferryman_f2/icon_512_matte.png`

## Supplemental dialogue

Dialogue work was authorized. The new English scripts in [district-dialogue.js](../../../district-dialogue.js) cover the B3 reel, K4 fifth stamp, L1 beached row, the 12-second PA argument and two resident replies. These are new scripts, separate from the recorded bank. Campaign actions at B3, K4, L1 and G1 play timed subtitles. Recording, performance review, PA audience selection and localized narration remain open.


These lines have no fixed take count. Keep them outside B061 and the 1,461-take total.

- B3 · Ana’s first weather report on the hidden reel.
- K4 · Bo’s fifth-stamp practice-card joke.
- L1 · Ota’s shortest-crossing joke when rowing the beached skiff.
- PA network · the spoken dispute and radio replies. Keep existing effect cues.
- Interface · localized narration follows the final strings. The I2 dispatcher line already has text.

## Inspect

**Correction to the earlier map audit.** Story Mode ignores `pkg/` in Git. Its build.sh runs export_valley.py to generate `pkg/catalog.glb` and export_cast.py for `pkg/worker.glb`. Run that build before diagnosing absent runtime meshes. The Phase 7 manifest records 66 objects, covering 48 landmarks and 18 home variants. Do not commission 66 replacement models.

Inspect the actual Blender collections, GLB nodes, actions, materials, engine-controlled states and generated output. A PNG establishes icon coverage only. A static mesh can still be animated by code. Mark each item **reuse**, **adapt**, **create** or **blocked**, citing the existing object or the missing behavior. The audit checked paths, plans, build scripts and manifests. It did not open scenes or audition audio.

### Equipment with explicit new art requirements

Start with the ten subjects the atlas labels new. Their icon renders already exist. Check for usable 3D pickup, carried, equipped and interaction states. Locations are the first proposed placements in the district plans.

| ID | Site | Subject | Required art |
| --- | --- | --- | --- |
| IC28 | I4 | patch lead | I4 patch lead. 42 cm coiled blue cord, two 6 cm cream plugs and numbered collars. Pin ends independently to PA jacks. Sag middle curve after connection. |
| IC29 | K1 | striker | K1 striker. 17 cm brass paddle, black felt handle, flattened head on wrist loop. Hinge at grip and add contact marker for manual bell test. |
| IC30 | L3 | line launcher | L3 line launcher from Ota at M10. 32 cm ochre rescue spool inside a U handle. Separate rotating wheel and white guide loop. Extend rope curve only between painted traversal anchors. |
| IC32 | C4 | descent kit | C4 descent kit at M24. 25 cm slate canvas bag with three orange rope turns, silver oval clip and web belt. Pin clip to marked ring. Extend rope with descent and coil on return. |
| IC37 | B2 | bolt bundle | B2 bolt bundle. Six 65 cm shafts, alternating ochre fins, two web ties. Instance two bundles at cap. Free one shaft at draw and mark recoverable fins. |
| IC38 | L1 | flare refill | L1 flare refill. 12 cm red sealed tube with raised white ring and printed wave. Hand over by base. Dim ring on spent prop. |
| IC46 | I3 | rain shell | rain shell. Hip-length waxed teal panels, welded shoulder seam, folded hood, two drain tabs. Weight hem to pelvis, crease elbow at aim, darken shoulders wet. |
| IC47 | A3 | quilted jacket | quilted jacket. Plum diamond panels, cord collar, cream lining. Inflate torso 3 cm over base, taper cuffs, compress shoulder under stock. |
| IC48 | F1 | quiet soles | quiet soles. Ankle canvas shoes, pale felt tread, frayed heel tabs. Separate toe roll, darken felt in mud. |
| IC49 | L4 | wading boots | waders. Knee-high blue rubber, twin raised ribs and orange pull loops. Bend at ankle with shin guard, add tide mask up to calf. |

Check the remaining shared-kit details before making separate exports. Reuse the five IC61–65 weapons and the ceramic reader. Verify Rainline’s copper pointer, Snowglass’s hinged felt leaf and Kiln Bell’s catching weight. Test the service rifle support socket, reload contacts and sleeve clearance.

| ID | Subject | Adaptation check |
| --- | --- | --- |
| IC19 | dock hook | Adapt ART16 DockHook. White cord at hand span, asymmetric iron crook. Bind crate to tip until release. Extend reset on miss. |
| IC20 | scrap | Adapt ART18 ScrapBundle. Two mismatched zinc offcuts, black ties. Remove top piece at bench. |
| IC21 | cloth | Adapt ClothRoll. Frayed blue selvedge, soft flattened base. Pull strip along local tangent for repairs. |
| IC22 | resin | Adapt ResinJar. Amber meniscus, white drip below threaded lid. Turn lid away at seal repairs. |
| IC23 | wire | Adapt WireSpool. Black reel with copper free end. Unwind a short curve toward relay. |
| IC24 | cell | Adapt BatteryCell. Large box, ceramic corners, inset polarity marks. Slide into lamp or speaker tray. |
| IC31 | survey lens | Adapt SurveyLens at M17. Brass rim and crosshair, separate focus collar. Lift to eye, align E2 marks and lower. |
| IC33 | hooded lamp | Adapt HoodedLamp at M33. Sliding black visor, warm inset disk. Rotate shield to narrow light. Hang from pack hook. |
| IC36 | brace | Adapt DoorBrace. Yellow scuffed bar with rubber feet. Extend end to frame and settle under load. |
| IC39 | shift token | Adapt ShiftToken. Scratched brass disk with a square bite and stamped ID. Pass edge-on at A2. Keep face consistent at M36. |
| IC40 | low optic | Adapt ART16 LowOptic. Black tube, flip cover, separate lens. Place eye at exit ring. |
| IC41 | reflector | Adapt Reflector. Sloped glass, enamel dot, dark frame. Test sky contrast. |
| IC42 | muzzle brake | Adapt Muzzle Brake. Three dark lateral cuts. Slide to nose mount and move flash marker. |
| IC43 | sling | Adapt Woven Sling. Split loop into two pinned ends. Drape beside arm on lower. |
| IC44 | rubber grip | Adapt Rubber Grip. Diamond emboss with bare thumb oval. Refit glove pose over shell. |
| IC45 | padded stock | Adapt Padded Stock. Stitched brown pad. Align to rear socket and adjust shoulder clearance. |
| IC50 | mechanic gloves | Adapt P2 V2. Carry mechanic knuckle seams to a new third-person pair. Transfer finger weights, test pinching a cell tab. |
| IC51 | climber gloves | Adapt P2 V3. Preserve reinforced palm and add a matching world pair. Check finger curl on ladder and rope. |

### Shared environments and vehicles

**Implementation pass on main 9115de8.** Adapt the existing booth and P6 fleet. The booth now switches roof geometry, emits dust and has glass, a tethered pencil and jack rotation. Check the B3 scratch match and hand contacts in the opening. The P6 van and pickup were offset by −4.4 m and +4.4 m in their exports. Center them at runtime. Only the hatchback has wheel joints. The other two need articulated wheels and doors. The generated catalog has 66 buildings.

**District pass.** Reuse the P6 rail coach twice, signals, cart, beached skiff, tug and four pontoons. The build stages these under `pkg/p6_art21_*.glb`. Placement and collision share `district-layout.js`. K4 switch and stamp progress use world deltas. C3 and L1–4 have provisional shore volumes, visible water, ripples and ladder meshes. Test progression-specific levels, pontoon traversal, climbing and navigation before accepting the full water row. The animated weapon inspections are available at G1, H3 and B2 in Survey. They exercise the parts without granting combat abilities.


- [ ] **West Road opening** · Build a 5 × 4 m dispatch booth, wired-glass wall west toward E2, brass patch desk 78 cm high, three cream receivers on separate cradles, pivoting jack, pencil on string, clock with detachable minute hand and a roof panel with clean and punctured states. Match the desk scratch to B3 tape evidence. Use two light states and a dust card instead of requiring a flash. Keep the player’s left wrist visible.

- [ ] **Road and access kit** · straight, curved and graded road pieces, shoulders, footpaths, bridge panels, trail stones, route barriers, signs, double-striped shortcuts and open, closed and failed states. Reuse Phase 7 door, window, drawer, switch, valve and lift modules. Provide interaction points, collision and usable alternate access.
- [ ] **Rail** · adapt the existing coach into a brake-car interior filled with folded linkages. Add a stranded second coach, K4 broken-bridge vista and working track controls. Crossing signals already exist in p6_art21_rail_crossing_signals.glb.
- [ ] **Road fleet** · reuse P6. Check door pins, seats, glass, power, horn, cargo, repair points, removed wheels, inspection labels and unique plates. The 96 searchable placements are instances. The three recoverable vehicles have separate driving requirements.
- [ ] **Port and cable** · reuse the skiff, four pontoon instances, tug and C4 basket. Check four mooring stops, oar contacts, ballast, gate, yoke, line wheels and eight floor marks. Add the opposite landing, hut, return bell, eight numbered lamps and arrival controls beyond D.
- [ ] **PA** · reuse P10’s existing door, idle and pulse actions. Check the routing dial, independently moving needle and cone, hand crank, cooling state, power loss and separate service and story circuits. Use overhead wires or marked conduit.
- [ ] **Weather and water** · check four light sets, wet surfaces, dry shelters, ripple decals, steam, water-level swaps, foam, submerged recovery ladders and shoreline transitions. Inspect P9 swimmer materials, body fit and wrist continuity. Its older audit flags missing embedded textures.
- [ ] **Resonance** · reuse R00 and the R01 wristband. Add any absent palm transfer, sliver under cuff, charge strip, pressure effects, region sketch and distinct filled, broken and empty holder states. Recovery must never duplicate a grant.
- [ ] **Physical interactions** · I1 horn brace, J3 bottle trolley, K4 cart broadcast, L4 floating crate, G3 lit window and E3 cradle shadow. Save the changed state on return.
- [ ] **Small games** · I1 Two Taps cup and symbols, K4 Short Line rotating elbows and stamped card, L2 Float Test floats, gates and skiff name. P10 supplies several static pieces.
- [ ] **Engine work** · record missing collision, water recovery volumes, safe boundaries, navigation, room audio portals, transfer markers and map overlays separately from new art.

### Characters and animation

**First pass.** Adapt the shared G06 rig. Six scale combinations are available, with three used in the opening. These are provisional proportions. Inez, Deni and the ladder worker have sampled forearm and head poses. Run `node qa/cast_p06.mjs` after building to check their sockets. The build stages all 21 Phase 4 rigs with a 512 px texture cap for this web pass. Eleven witnesses stream near campaign sites. Survey adds nine principal and supporting actors. Lev stays first person. K2 displays the 72 cards in twelve-person pages. Vera and Lena are rows 17 and 25, and Ana is W24. Independent clothing, full-resolution variants, physical baggage, evacuation blocking and the actor-specific performance list remain open.


Make six adult bases with two shoulder widths and three statures, four hairlines, three jacket lengths and independent scarf, boot and baggage sets. Fit a shared rig. Keep a stable face, tag, pronunciation and bag for each ID. Use Roster 01–24 for medical priority, 25–48 for remaining residents and W01–24 for workers. These labels are separate from fragment IDs. Ana is W24. Allocate the guard, ladder worker, courier, clerk, volunteer and foreman to rear-guard extras. Keep the two claimants to seat 17 visually distinct, one with a checked bag, one with a white kettle. They occupy different roster rows after arbitration. No double counting.

Keep a grounded pelvis, foot IK, shoulder roll, five independent fingers, gaze targets and jaw. Author closed lips, narrow vowels, open vowels, teeth contact, rounded lips, brow pinch, cheek raise, blink and asymmetric breath. Use 2K face and garment sets for principals, 1K for distance variants. Preserve the speaking mouth and working hand at conversation range. Bake clothing folds at elbows. Keep ear cups, spectacles, scarf tips and paper clips separate. Rig prop sockets at palm, hip, breast and table. Check passing an actual 48 mm token between different heights. For Lev match the first-person cuff to his full body in reflections. Keep him first person during play.

The 21 Phase 4 character exports include the ladder worker. Check the following 20 campaign performances on existing bodies.

| Actor source | Costume and performance check |
| --- | --- |
| CAST_Lev_Orra | 179 · stooped, narrow jaw, dark stubble. Green rolled overshirt and split cuff. Add sliver, badge clip and two finger taps. Swallow before the PA speaks. |
| CAST_Ana_Orra | 173 · squared shoulders, short windblown hair. Orange ear cups on belt, scuffed boots. Pull a half-token from collar. Sit only after public admission. |
| CAST_Inez_Tal | 161 · chin forward, graying braid. Paper clip at pale blue elbow. Separate cuff pinch, cup push and cold box lift. Change to first names after rescue. |
| CAST_Oren_Saye | 183 · heavy lids, tucked chin. Old plum tie on gray thermals. Smooth tie before making a promise. Press seal with both hands and release slowly on loss. |
| CAST_Bo_Ender | 168 · broad cheekbones, cap pushed up. Cut left glove thumb, high brass coat buttons. Check brake clearance with bare thumb, punch then count. |
| CAST_Min_Roe | 166 · level gaze behind round blue lenses. Make lenses translucent with an opaque low-detail fallback. Two pencils tuck behind ears. Unplug with one hand while shielding notes. |
| CAST_Deni_Vale | 175 · long nose, bent cap with copper stitching. Stitch repair catches lamp light. Tip head toward receiver, hang slack wire over wrist, rub crown. |
| CAST_Nara_Pham | 171 · sturdy stance, tied dark curls. Flour crescents on forearms and orange apron hem. Spoon taps rim once. Turn empty bowl over when refusing. |
| CAST_Rafi_Pell | 181 · uneven rain hood, one fogged lens. Slate notebook with elastic. Draw slope in air with index finger, lock knees as weight descends. |
| WITNESS_Ota_Fen | 177 · bent cork cap, salt beard, tar hem. Tie rope with thumb loop, check twice and brace oar against hip. |
| WITNESS_Bela_Ilyan | 174 · hard center part, white collar with soot crescent. Fold winding rag into pocket, set copper saint upright. |
| WITNESS_Kim_Quill | 163 · blunt fringe, lemon vest, graph pad with missing corner. Sketch with pencil side, whistle then crouch for dog. |
| WITNESS_Sal_Mendel | 180 · thin spectacles, padded amber headphones. Keep reel upright between palms. Hover finger over red key awaiting consent. |
| WITNESS_Pavel_Din | 169 · silver brows, date ink on left hand. Retract stamp before wet ink, offer statement through slot. |
| WITNESS_Mira_Kale | 176 · high bun, red scarf tucked in. Loop flags at wrists. Lift shoulders with wheezing laugh and teach stop with palms still. |
| WITNESS_Yara_Severn | 178 · tall black choir collar and worn gold braid. Brace packet against ribs and inspect wax edge against light. |
| WITNESS_Vik_Leto | 172 · ruddy cheeks, rolled coveralls and dented blue tin. Count envelopes under lid. Offer cup before terms. |
| WITNESS_Eda_Noll | 158 · swept silver hair, hotel key braid and flat shoes. Look at shoes before faces. Trace a room number upside down. |
| WITNESS_Yun_Bale | 167 · patchy chin, split yellow tape on knee. Carry two sticks at different angles, sight one eye down lengths and mark load. |
| WITNESS_Tavi_Moss | 164 · broad mittens, flag-cloth scarf, patched knees. Pin curtain with teeth, tuck bed edge and test draft. |

### Infected and boss arenas

All ten regular infected and all ten boss GLB paths exist. Check anticipation, failed attack, hit, containment, recovery and return-to-task clips. Reuse one rig per body. Keep White Dog distinct from the rescue dog.

| Body | Required tell and motion |
| --- | --- |
| INF01 | Walker · loose right sole flaps at toe. Drag a crescent in wet grit and reach with the opposite hand. |
| INF02 | Runner · split red windbreaker exposes pale lining. Two unequal landings then planted heel. Fold over a missed tackle. |
| INF03 | Breaker · plaster ridges on both arms, broken pencil lodged in wrap. Test with wrists, commit with shoulder, recoil from empty frame. |
| INF04 | Brute · rust vest with open back straps. Scuff heel, rotate weight visibly and drop one knee after impact. |
| INF05 | Wader · hem floats on three bones with stained tide seam. Bubbles lead head. Lift dripping sleeve first, drag hand down on miss. |
| INF06 | Listener · bare heels, torn hearing protectors at neck. Tilt ear toward impact, click jaw twice and overshoot into wall. |
| INF07 | Sleeper · accordion collar breathes under chalk. Raise sternum, unfold elbows then plant feet. Distinguish from harmless bodies. |
| INF08 | Clinger · orange safety buckle, chalky fingers. Open one hand to release grit, widen shadow and drop into bent knees. |
| INF09 | Bell carrier · chime strap with independent brass strips. Pull taut before shake. Switch to quiet broken strap after severing. |
| INF10 | Shadow · reflective patch and matte split coat. Shift between pools of light in a crouch. Show both elbows before spring. |

| Encounter | Set pieces | Model and animation check |
| --- | --- | --- |
| B01 · The Conductor · M08 · K4 | Striped baggage stops, reversing lamps, carriage loop and capture cage | Navy half cape, torn cap visor, punch at wrist and hinged lantern. Rig punch jaw, lantern arc and two independent shoulder plates. Animate checking air after containment. |
| B02 · Net Mother · M12 · L2 | Three active pontoons, corner ladders, lifering, net, two mooring handles and float knots | Waterlogged ochre skirt, asymmetric cork collar and gray float cords. Weight three float chains separately. Animate bubble sweep, missed grip and slack-net drift. |
| B03 · The Usher · M16 · F4 | Breakaway rails, movable microphone, paired catches and curtain | Plum tails, ticket-white gloves and a dragging velvet braid. Rig cane tip and rope buckles. Record the same cane tap against wood and tile. |
| B04 · The Rigger · M20 · A3 | Twin lift decks, cage, nets, counterline and brake | Oversized chalk hood, one hanging boot and orange hoist hook. Separate line attachment above spine from body root. Add four-second suspended recovery and loose-chain pass. |
| B05 · The Bathers · M24 · C3 | Four lanes, three swimmers, numbered tiles, valves and anchor floats | Instance three swimmers with distinct cap stripes and torn lane numbers. Separate rise curves and lane ropes. Keep heads below water until their individual ripple. |
| B06 · The Apron · M28 · H3 | Casting pit, crane lockout, coupling and two cooling curtains | Charred leather skirt of independently swinging plates. Expose two bright rivet groups, one dragging shoe and a cooled dark surface swap after each curtain. |
| B07 · The Coupled · M32 · K1 | Moving wagon, mail car, dual locks, cable hook and safety rail | Make two bodies with unequal coats and opposite limp cycles. Pin one deforming safety line to two waist shackles. Rig a third midpoint to the hook at capture. |
| B08 · The Choir · M39 · D4 to D1 | Three gantries, shutters, gates, live horn, tape, plug and bell line | Use gantry geometry and crowd instances. Split cone, needle, shutters, loose tape and plug. Animate tension and white bars in sync. Keep the mouth of the live horn visible from the high path. |
| B09 · White Dog · S15 · E3 | Two bins, conveyor, hanging bowl, split kennel trail, handprints, harness and grille | Humanoid rescuer on all fours, lime dust on a square frame, empty leash and two shiny clasps. Separate harness pickup. Show a bare human palm before the rush. |
| B10 · The Wax Keeper · S08 · L3 | Parallel gangways, mast, parcel trolley, customs tray, stamp board and passenger door | Wax-dripped customs smock, raised vermilion sleeve, broad rectangular stamp and pocket watch. Add desk-contact and missed-stamp clips. Leave red rectangles on blank paper. |

## District checklists

Work in first-visit order. Each district lists four landmark upgrades, one outpost, two side-story kits and six household interiors. Check the specified pieces against existing shells. Use two adjacent 4 m bays for outposts, with one covered bay, a path-facing counter, one cabinet and a rear exit. I5 has its own export.

The Phase 10 discovery export reports 14 meshes and zero embedded actions. Its source includes the suitcase, hooks, print block, duck, tide clock, frog, dam model, track board, floats, cup, seat-board frame and wristband. Check scripted motion before authoring clips. Remove display plinths for gameplay.

Home IDs use two digits. Prefix them with HOME_ in asset names so B01–B06 never collide with boss IDs. The 51 home anchor disagreements are placement corrections. Use the atlas addresses below. Raise C01, C03 and C06 above the lake exclusion or connect their upper floors. I01 and I4 share one functioning household. Keep the existing I02–I06 exports.

### I · West Road

**Mission props** · Voice-service badge, pocket receiver, band tray, pharmacy copy, case handoff, horn and battery, cup taps, wind-up phone, garden cable, stretchers and blackout lantern marks.

- [ ] **I1 West Road clinic** · Keep both clinic doors. Tray beneath shutter, cup cord, numbered bands and pharmacy slot on opposite approach.

- [ ] **I2 Sector 07 pad** · Retain painted H and three sight lanes. Field phone handle and folding cot behind low jersey barrier.

- [ ] **I3 Blue laundry** · Three linked laundry drums, colored feed cord, icebox and an attic skylight over a sloping garden shed.

- [ ] **I4 Line cottages** · Porch meter and cellar lead converge at patched wall. Copper thread on sewing table points upstairs.

- [ ] **I5** · I3 east 180 m · Garden pump / white sheets / flask tap / drain

- [ ] **S01 · Inez · I1–I3** · Use the G03 resin jar shape with a new blue pharmacy lid. Frost retreats from two shallow trays as Lev balances them. At rehearsal show the treated person tying their own shoes.

- [ ] **S02 · Deni · I4–I3** · Pin the visor photo beside a real checked sleeve under the skylight. Leave either a key spinning on a nail or an open garden gate with freshly cut grass.

- [ ] **R01 · I1 · Intake tray** · The tray hums through the split cuff. Lift the first wristband. A black chip sticks to Lev's palm. The pharmacy copy resolves the same intake event.

- [ ] **Secret** · I3 · Lost wash. An embroidered shirt has a numbered hem. Find the matching drum and turn the wheel to the stitched knot. Recover a family photo and 8 tickets.

- [ ] **Optional scene** · I2 · Stand on the quiet pad for exactly five seconds after M08. The dispatcher says “Too early.” A tiny paper helicopter drops from the board.

| Home | Anchor | Household props and state |
| --- | --- | --- |
| I01 | I4 | Deni’s line cottage · Flour on a sill, wet boots and a trip line tied to a chair. Disarm the kitchen bell, inspect the meter and leave via the sewing room. |
| I02 | I3 | Clinic driver · The face on a visor photograph appears on a wash-day calendar. Match the coat from the car to its owner in S02. |
| I03 | I2 | Airfield cleaner · An entire kitchen drawer holds bent windsock clips. Clip up a red rag to see which way smoke will travel. |
| I04 | I1 | Night nurse · The freezer contains sealed medical jars beside melting peas. Recover a cold pack for the walk to the laundry. |
| I05 | I3 | Plasterer · A drainpipe has punched through the back wall. Fit a bucket to slow the drip and hear a hidden walker. |
| I06 | I4 | Retired bus driver · A broken front room is full of route boards. Shift one to expose a safe crossing behind the garden. |

### J · Ration Row

**Mission props** · Awning gap, rolling trolley, date tins, food ledger, freezer pilot light, loose gutters, chute and live-feed paddles. Show both power outcomes.

- [ ] **J1 Ration hall** · Orange awnings show through flour haze. Separate date wheels, bread drawer and two queue gates.

- [ ] **J2 Tin alley** · Pin a loose gutter above coal chute. Cut a reachable elbow. Sorted bottle bin at arcade ladder foot.

- [ ] **J3 Cold store** · Frosted doors hide a blue pilot light. Slide crate between freezer bays. Hand release on both faces.

- [ ] **J4 Transformer row** · Expose two feed paddles under separate ceramic symbols. Link attics by removable plank above cart lane.

- [ ] **J5** · J3 east 165 m · Milk stop / striped churn / ration / rear awning

- [ ] **S03 · Nara · J1–J3** · Three linked shutter handles shiver in sequence. Mark good tins with a shallow date wheel. Show a moving crowd parting or two porters taking the handles.

- [ ] **S04 · Pavel · J4–J2** · Ink runs in a narrow blue vertex mask. Show the wet sheet turning translucent against a slatted rack. Hang it outside or slide it into a dry folio.

- [ ] **R02 · J2 · Tin alley** · One gutter keeps ringing after the wind drops. Pin the loose gutter and slide the chip out of its elbow. Use the arcade ladder above the chute.

- [ ] **Secret** · J1 · Missing loaf. The baker’s ledger is one loaf short every Thursday. Weigh the display loaf against a tin. A hidden bread drawer contains the stove’s coffee mug finish.

- [ ] **Optional scene** · J2 · Throw an empty bottle into the sorted glass bin. A handwritten scorecard updates from zero to one.

| Home | Anchor | Household props and state |
| --- | --- | --- |
| J01 | J1 | Baker’s upstairs flat · A tiny bread oven feeds the adjoining kitchen through a hatch. Send a warm ration to the queue or use the hatch to retrieve the baker’s ledger clue. |
| J02 | J3 | Freezer mechanic · A desk fan chills a row of bottled drinks. Take a boost or switch the fan to cover quiet movement. |
| J03 | J2 | Bottle collector · Every wall has a different color of sorted glass. Pull one intact bottle without disturbing the metal rack. |
| J04 | J4 | Electrician · A toy village lights up with the street circuits. Preview how M04 will change one street or the other. |
| J05 | J1 | Market singer · Loose awning cloth has fallen through an upstairs shop. Tighten a cord to make a dry entry into the arcade. |
| J06 | J4 | Produce sellers · A cracked window has been packed with orange crates. Lift the top crate to reveal a family evacuation arrow. |

### K · Rail End

**Mission props** · Brass half-token, stencil, manual brakes, carbon roster, baggage tags, dispatch drum, false freight receipt, signal flags, bedding cart, numbered beds and trial coupling.

- [ ] **K1 Ticket office** · Hinged ticket pane faces two approach lanes. Place card punch on tether. Hide coal chute behind schedule board.

- [ ] **K2 Coach shed** · Mark 48 coach seats as six bays of eight. Brake car sight window looks into occupied mechanism space.

- [ ] **K3 Baggage room** · Carousel bends around a copy desk. Dotted spur switch and a low lost-property drawer beneath red suitcase.

- [ ] **K4 Dispatch perch** · Elevate sight booth over both points. Twin striped stops, crawl gap, opposite signal levers and rehearsal board.

- [ ] **K5** · K2 south 140 m · Signal hut / crossed boards / smoke / bridge

- [ ] **S05 · Bo · K1–K4** · Paint twin stop lines five fingers apart. Rig a trolley pointer that scratches the second mark. Stamp its governor plate or latch the coach.

- [ ] **S06 · Mira · K3–K2** · Pack two folded flags under a white shoe. Give each volunteer a different initial mistake. Show correct height in silhouette on the next pass.

- [ ] **Secret** · K3 · Unclaimed. A suitcase tag names a platform that never opened. Set the carousel to the rail plan’s dotted spur. Retrieve an unused ticket and a luggage patch.

- [ ] **Optional scene** · K4 · Stamp an empty practice card five times. Bo asks if the card survived all five waves.

| Home | Anchor | Household props and state |
| --- | --- | --- |
| K01 | K2 | Brake crew · A service uniform has two left gloves sewn into its belt. Trace a thumb patch to Bo and hear why he no longer wears one. |
| K02 | K1 | Ticket inspector · A paper chain stretches over the bunk beds. Unfold it to learn the coach numbering system. |
| K03 | K4 | Flag stitcher · An old railway map backs the sewing table. Slide the lamp to locate a dry crawl path beneath the rails. |
| K04 | K3 | Porter’s family · There are luggage scales where the bathroom mat should be. Weigh a pack to preview its load limit before a long escort. |
| K05 | K2 | Wagon cleaner · A collapsing coal rack leans on the rear gate. Shovel a narrow opening to unlock the gate from outside. |
| K06 | K1 | Telegraph clerk · A dead receiver clicks whenever a cart passes the damaged window. Jam its plate with a folded note to prevent repeated noise. |

### L · Reed Port

**Mission props** · Receipt, salvage cage, transfer book, tide posts, dial, rescue line, low-water mud, stamped truck lamp, pontoon latches and raised bridge.

- [ ] **L1 Boathouse** · Skiff rolls on sloped timber rails. Knot board and chipped oars face reed walk. Moor empty hull for joke.

- [ ] **L2 Ferry market** · Three pontoons form a broken rectangle around fish stalls. White rings, slack floats and ladders at corners.

- [ ] **L3 Grounded boat** · Heel tug toward sandbar. Open skylight over compass and numbered drawers. Leave twin passages around mast.

- [ ] **L4 Eel lock** · Yellow teeth on tide dial, pivoting rack and dry locker. Retract water from plank before inviting crossing.

- [ ] **L5** · L2 west 175 m · Bait shop / cork crown / filter / plank walk

- [ ] **S07 · Ota · L1–L4** · Float a slack net between two brass rings. Animate submerged weights against a scale post. Show the sealed lane or a coiled lifeline on each ladder.

- [ ] **S08 · Yara · L3–L2** · Red wax catches a mast-shaped shadow. Transfer the recovered seal to a brass chain at Yara’s collar. Stamp the certificate or tie dock ribbon to the guide.

- [ ] **R03 · L3 · Grounded boat** · A compass leans toward an empty locker. Read the reflected number and open its matching drawer. Reach the dry cabin from the skylight.

- [ ] **Secret** · L4 · Tide clock. The lock mural shows a fish under a yellow tooth. Turn the dial until the tooth meets the fish and follow the exposed plank. Find a waterproof field notebook.

- [ ] **Optional scene** · L1 · Sit in the beached skiff and row in place. Ota calls out the shortest crossing on record.

| Home | Anchor | Household props and state |
| --- | --- | --- |
| L01 | L2 | Dock witness · A jacket sleeve stitched with sealing wax hangs above a tide line. Compare wax impressions for the packet hunt and dry a witness card. |
| L02 | L1 | Net mender · A hairbrush is being used to space knots. Repair a snag to open an alternate exit onto the dock. |
| L03 | L3 | Ship cook · Spoons mark the water level along the kitchen skirting. Remove the noisiest before a wader crosses underneath. |
| L04 | L4 | Lock assistant · A wooden fish on a bedroom mobile points toward the sluice. Spin it to see its painted yellow tooth and hear the lock clue. |
| L05 | L2 | Flood evacuees · A bathtub is lashed into a makeshift cargo boat. Float a crate of blankets to the dry steps. |
| L06 | L1 | Lantern maker · Dented lamp shades cover a collapsed pantry window. Hang one over the jetty lamp to cut glare and reveal the waterline. |

### H · East Works

**Mission props** · Lamp socket, passenger form roll, impression drum, meter and alternating lights, winding, timecards, tool cage, cold conveyor and crew brake choice.

- [ ] **H1 Convoy gate** · Offset trucks into a gate. One lamp number reflects in a puddle. Place pedestrian bypass behind inspection booth.

- [ ] **H2 Paper press** · Raised roller bed with side wheel, paper catch tray and mirrored stamp. Show stopped state with falling red pennant.

- [ ] **H3 Casting floor** · Two dark casting channels, an apron cooling rack and crane shadow. Pivot overhead hook away from stair on clear.

- [ ] **H4 Coil store** · Raised battery cradles with painted empty silhouettes. Cable tray drops to penstock. Isolate exchange lever.

- [ ] **H5** · H1 north 120 m · Tire bay / red jack / plate / truck gap

- [ ] **S09 · Bela · H2–H4** · Vary three winding tags by cutout. Fit an 8 cm limewood figure in the darkest coil. Hang it on either the return spool or the crane console.

- [ ] **S10 · Vik · H1–H3** · Make a shallow tin with twelve folded packet edges. Move the lid between speakers to signal who holds the floor. Light lamps or unfold matching coats.

- [ ] **R04 · H2 · Paper press** · A blank sheet has a crescent dent. Stop the rollers and turn the inspection drum by hand. Use the exterior service wheel behind the office.

- [ ] **Secret** · H2 · Negative space. A print block has a backwards tree. Press it onto a clean scrap and follow the arrow to the pulp bin. Recover a rare copper grip finish.

- [ ] **Optional scene** · H1 · Flash a parked truck’s lights at its reflection. The security mirror reveals a tiny painted driver waving.

| Home | Anchor | Household props and state |
| --- | --- | --- |
| H01 | H2 | Mill steward · Signed wages dry over a cold iron. Take a rubbing of a pay envelope and give it to Vik. |
| H02 | H3 | Crane operator · A coat pocket is full of tiny paper cranes. Follow the paper trail to a viewing hatch over the hot floor. |
| H03 | H1 | Convoy driver · One wall is a map made from postcards. Pin the dashboard chit to the route to learn an early shortcut. |
| H04 | H4 | Battery technician · A dinner lamp runs off a charged spare. Take the cell or spend the night in a lit room. |
| H05 | H2 | Printer · A fallen roller blocks the only dry mattress. Push it into its cradle to open a warm cot. |
| H06 | H3 | Furnace worker · Ash coats everything except two fresh sets of boot prints. Follow the second pair to a clean coat under the stairs. |

### G · Crosswire

**Mission props** · Roof cable walk, lift cage, patch board, three exchanges, call signs, spare receiver, disputed tag and family evidence.

- [ ] **G1 Exchange lift** · Cage with perforated floor, mechanical floor drum and counterlamp. Align at every sill before gates open.

- [ ] **G2 Phone bank** · Three numbered cords cross an operator shelf. Privacy screen blocks notes. Give each line a distinct plug profile.

- [ ] **G3 Balcony flats** · Open kitchen hatch to fire stair. Sag washing line between two anchor eyes. Leave painted escape arrows below.

- [ ] **G4 Relay tenement** · Chip one ceramic insulator. Loose receiver against a dented cradle. Trace scrape through balcony door to rear stair.

- [ ] **G5** · G1 west 140 m · Splice kiosk / hanging blue loop / wire / cage stairs

- [ ] **S11 · Min · G1–G4** · Set six bell cups on a staggered strip. Dead cup five rocks but makes half a stroke. Put a green shade beside the correct landing and crack the latch on return.

- [ ] **S12 · Eda · G3–G2** · Thread paired envelopes through opposite vent leaves. Route a curtain on three overhead hooks or roll it up and reveal two chairs facing each other.

- [ ] **R08 · G4 · Relay tenement** · An unplugged receiver scratches its cradle. Trace the scuff across balconies to a chipped insulator. Take the fire stairs after the call ends.

- [ ] **Secret** · G2 · Nobody home. A switch tag lists the same extension twice. Connect the two ends through G4. A cupboard clicks open on the landing. Find a tenant’s route map.

- [ ] **Optional scene** · G3 · Ring the door marked “bell out of order” twice. A hand changes the card to “intermittent.”

| Home | Anchor | Household props and state |
| --- | --- | --- |
| G01 | G3 | Two estranged tenants · Two chairs face opposite sides of the same plugged vent. Remove the cloth and listen to both sides of S12. |
| G02 | G2 | Repair apprentice · Cable offcuts are knotted into coasters. Unravel one for wire or leave it on the table for Min. |
| G03 | G1 | Lift operator · A row of slippers faces the lift doors. Jam the call button to keep the cage on this floor briefly. |
| G04 | G4 | Switchboard widow · The kitchen phone rings through a cup on a string. Move the cup to the far room to relocate the sound. |
| G05 | G1 | Roof gardener · Tomatoes grow through the broken roof glazing. Roll the tank to water them and open a crawl route. |
| G06 | G4 | Late-shift journalist · A scorched press card is pinned to the window. Use the readable half to identify a voice in the exchange log. |

### F · Civic Steps

**Mission props** · Hotel keys, room ledgers, blank tags, dumbwaiter, 49th hook, chairs, induction loop, memorial and sealed wall, steam controls, council and voter cards.

- [ ] **F1 Shelter hotel** · Number 48 hooks in six groups. Laundry hatch frames a trolley passage. One strip of fresh unpainted wall beyond.

- [ ] **F2 Registry** · Queue rails reverse into a sorting desk. Twin tag trays and chained seal under green lamp. Service hatch at rear.

- [ ] **F3 Public baths** · Steam curtains between waist-high tile dividers. Brass vent rods and a dry chair. Light ceiling exit through haze.

- [ ] **F4 Hearing hall** · Horseshoe stalls around removable lectern. Hinged seat B12. Hang acoustic curtains clear of two aisle exits.

- [ ] **F5** · F2 south 170 m · Copy booth / violet stamp flag / blank tags / laundry court

- [ ] **S13 · Sal · F1–F4** · Trace a charcoal profile on the cloakroom ticket. Nest a hearing aid in the collar fold. Use a careful two-finger lift and show the clerk at her assigned post.

- [ ] **S14 · Pavel · F2–F3** · Under a wash of warm light let the false border dissolve in a shallow dish. Align the chipped outline on a stone tile. Keep the original away from the duplicate.

- [ ] **Secret** · F4 · Balcony B. The usher’s map shows one extra seat. Fold seat B12 and inspect the ticket underneath. Open the projection booth to view the town before the storm.

- [ ] **Optional scene** · F3 · Leave a damp towel on the reserved chair. The baths return it folded into the shape of a boat.

| Home | Anchor | Household props and state |
| --- | --- | --- |
| F01 | F1 | Volunteer teacher · Children’s absent names have been replaced by drawings of their bags. Match an umbrella to a desk for a handwritten shelter route. |
| F02 | F4 | Stage carpenter · The dining table doubles as a tiny model theatre. Test a working miniature stage curtain before the hearing. |
| F03 | F2 | Retired clerk · A date stamp lies in a flattened loaf. Check the impression against an evacuation slip. |
| F04 | F3 | Sauna attendant · A folded uniform covers a ventilation wheel. Turn it to clear the steam between two flats. |
| F05 | F1 | Wedding tailor · A dress form blocks a fire exit in a damaged flat. Roll it aside or move it to the window to cast a misleading shadow. |
| F06 | F2 | Post collector · Pigeonholes have fallen through the ceiling. Sort three cards to find a letter signed before the evacuation. |

### E · Chalk Step

**Mission props** · Survey sight line, mirrors, chalk, cradle weights, pump pulses, return arrows, three bypass snags, quarry crates and lift.

- [ ] **E1 Spoil camp** · Windbreak of old road signs. Blue bowl and rescue lead beside canvas survey table. Keep bypass visible through tent.

- [ ] **E2 Survey rim** · Pivot silver mirror on twin axes. Two sight stakes, split rock and pale crescent. Shield glint from noon washout.

- [ ] **E3 White pit** · Chalk-white chute frames two bins and a sliding grille. Loop whistle cord on dark cleat. Return ladder in shadow.

- [ ] **E4 Sump shaft** · Stripe two handwheels differently. Frog on wet wall. Animate water bands down shaft to reveal yellow footholds.

- [ ] **E5** · E3 north 150 m · Lime weighbridge / yellow scale / chalk / scree

- [ ] **S15 · Kim · E1–E3** · Lay two staggered print trails, one clawed and one square. The harness settles flat when detached. The living dog noses it before Kim carries it away.

- [ ] **S16 · Yun · E2–E4** · Give the sticks yellow and black end caps and a sliding vernier. Show flex with the load, then a matching witness mark on the chosen machine.

- [ ] **R05 · E2 · Survey rim** · One fleck glints off the survey line. Align two marks on the mirror and lift the cracked stone. Return by the lower pine shelf.

- [ ] **Secret** · E2 · Long noon. Two survey stakes have arrows pointing away from the pit. Align their sight line at any hour using the lens projection. Lift a stone under the bent pine for a brass sight finish.

- [ ] **Optional scene** · E4 · Turn both idle handwheels to point at the painted frog. A second painted frog appears on the drain cover.

| Home | Anchor | Household props and state |
| --- | --- | --- |
| E01 | E1 | Quarry medic · Every household jar bears a handwritten injury date. Compare the labels to find a sealed trauma pad behind a cracked jar. |
| E02 | E2 | Survey assistant · Survey lines cross a family map of walking holidays. Stack two transparent pages to mark the shallow scree route. |
| E03 | E4 | Pump crew · A blanket plugged into a cellar seam flutters. Pull it to inspect the tunnel. Replace it to reduce the sound upstairs. |
| E04 | E3 | Stone cutter · A home-made chess set is missing a rook. Return a carved offcut to its base and open a hidden drawer. |
| E05 | E4 | Roof repairer · Rain pours through one half of a shared bed. Stretch a tarp to create a dry resting point. |
| E06 | E2 | Kennel volunteer · The dog flap is jammed with limestone dust. Clear it to see fresh tracks moving uphill. |

### A · Crown Mine

**Mission props** · Extractor fan pairs, grille, token halves, dry line, tool roll, cage, roof ladder, meal tray, fresh-air flaps, winter beds and steward-specific hearth.

- [ ] **A1 Extractor stairs** · Hang three frayed ribbons over fan throat. Pivot grate inward. White dust reveals overhead clinger.

- [ ] **A2 Gallery grille** · Waist-height brass slot through black grille. Finger clearance both sides. Rear mess light frames Ana.

- [ ] **A3 Ridge shelter** · Tier bunks around central lift, stripe freight edge. Clear a 24-bed annex behind flag curtains.

- [ ] **A4 Listening post** · Low roof catches snow. Isolate short caster and chalk scuff from writing desk. Open downhill hatch.

- [ ] **A5** · A1 east 180 m · Fan hut / ribbon windsock / spare filter / fan duct

- [ ] **S17 · Ana · A2–A3** · Arrange twelve left boots around lamp hooks. Pair right boots by stitch color. Leave filled scout boots at the front or folded stretcher cloth at the rear.

- [ ] **S18 · Tavi · A3–A4** · Pin salvage flags across two empty frames. Add sleepy collar movement behind one. Award a red thread to the clinic key or a white duty ribbon to the communal key.

- [ ] **R06 · A4 · Listening post** · The empty chair leaves a fourth scrape. Roll the chair onto chalk and check the short caster. Climb from the service cabin with the chair parked.

- [ ] **Secret** · A2 · Thirteenth locker. Twelve hooks cast thirteen shadows. Swing the loose hook into the beam and open the wall panel. Find a hand-stitched glove finish.

- [ ] **Optional scene** · A3 · Straighten three pairs of muddy boots. Tavi quietly turns one pair backward on the next visit.

| Home | Anchor | Household props and state |
| --- | --- | --- |
| A01 | A3 | Shift seamstress · A dozen shortened sleeves hang by length. The last still has pins. Hang spare flag cloth between bunks and reveal the caretaker’s note about quiet hours. |
| A02 | A1 | Fan keeper · Paper swallows point at a grille. Open a vent for direction. The draft slams an unsecured door. |
| A03 | A2 | Night cook · The last pan fits only half the stove. Slide it aside to find two dry rations for the gallery. |
| A04 | A4 | Rock inspector · A thumb-smoothed notebook holds limestone chips. Tap a hollow wall and uncover a tool niche. |
| A05 | A3 | Sisters in adjoining rooms · A clothesline of messages crosses a collapsed stair. Pull the line to read one last reply and recover cloth. |
| A06 | A1 | Retired blaster · Hearing defenders still warm beside a kettle. Cut the whistling stove before the sleepers turn. |

### B · Pine Line

**Mission props** · Empty chair car, three tape scraps, trash carousel, double studio glass, recorder, splice evidence, three independently aimed horns and empty limestone bowl.

- [ ] **B1 Chair station** · Number paired chairs, suspended boot rack and a brass level. Make chair platform a separate moving deck.

- [ ] **B2 Lookout** · Wrap fire stairs around red beacon. Three vane pivots above a glass map case. Bare pine shelf below.

- [ ] **B3 Radio studio** · Forked pine framed twice in angled glass. Separate reel spindles, splice lever and lamp behind frosted window.

- [ ] **B4 Firebreak** · Three turntable horns above a scorched bowl. Flat rear inspection plates cast long shadows. Peelable bark at ramp.

- [ ] **B5** · B2 south 160 m · Needle hut / broken vane / bolts / pine shelf

- [ ] **S19 · Deni · B2–B1** · Expose the copper line under three stepped snow caps. Rig the tow wheel and slack curve. Show the chosen tower or return lamp from the same viewpoint.

- [ ] **S20 · Sal · B3–B4** · Pin a minute strip under glass. Draw two waveform cards with identical bird marks. Stack the cards for the broadcast or tuck one into a hunter’s map.

- [ ] **R09 · B4 · Firebreak** · A pine casts a broken shadow across the horn plate. Sight along the plate and peel a strip of charred bark. Use the shed ramp after the horns move.

- [ ] **Secret** · B3 · Clean room. A reel label shows a tree with two trunks. Line up the studio mirrors with the forked pine. Slide out the hidden reel for Ana’s first weather report.

- [ ] **Optional scene** · B2 · Aim the survey lens at all three weather vanes in a storm. One points down at a handwritten apology from the roofer.

| Home | Anchor | Household props and state |
| --- | --- | --- |
| B01 | B2 | Fire watcher · A chair has worn a complete circle into the floor. Rotate to a pencilled bearing and mark a clear ridge path. |
| B02 | B3 | Voice actor · A blanket tent encloses a kitchen microphone. Duck inside to take a private radio call. |
| B03 | B1 | Chairlift mechanic · A cracked chair hangs from exposed rafters. Lower it for a step to a high medicine cupboard. |
| B04 | B4 | Wildlife painter · An unfinished canvas places a deer on the fire road. Swing the easel to hide the lit window. |
| B05 | B2 | Twin apprentices · Two camp beds stand over one intact floor joist. Shift a bed to cross the rotten boards safely. |
| B06 | B3 | Overnight producer · A scorched recording slate sits in an ash pan. Wipe the slate to reveal the studio’s alternate entry sign. |

### C · Lake Vela

**Mission props** · Flood gauge marks, hotel plans, draining pool, upright model town, dry upper walkways, guide sheets, kitchen screens, staging counter, cable ballast and brake test.

- [ ] **C1 Resort gate** · Blue flood ticks climb gate pillar. String canceled luggage tags across low entry. Roof flags mark high path.

- [ ] **C2 Lake infirmary** · Divide linen beds from loading edge by a glass wall. Trolley handle flips, loose room digit rotates.

- [ ] **C3 Drowned hotel** · Build pool as empty tiled shell with stepped rim, twin intakes, high kitchen pass and movable water plane.

- [ ] **C4 Cable landing** · Yellow cable stripe crosses passenger rail. Eight footprint pairs, ballast carriage, folding guard and load pointer.

- [ ] **C5** · C1 west 130 m · Lost luggage / red parasol / dry wrap / tram stairs

- [ ] **S21 · Eda · C2–C3** · Hang a guest book by its ribbon over the pool. Hinge the lining separately. Let the wind pull the first luminous strip toward the correct turn.

- [ ] **S22 · Rafi · C1–C4** · Balance scuffed cases on an eight-mark scale. Make roller axles and a swinging test rope separate. Show reduced sway or an easier retrieval at C4.

- [ ] **Secret** · C2 · No room 6. A guest register skips a number. Read the floor relief upside down and pull the room 9 trolley. Enter a dry linen cache with a trauma pad.

- [ ] **Optional scene** · C3 · Return a rubber duck to the marked high-water line. It floats past the same window in the last storm.

| Home | Anchor | Household props and state |
| --- | --- | --- |
| C01 | C2 | Lakeside orderly · Towels line the stairs above each former water level. Unroll a clean strip down the dry stair to guide an injured visitor. |
| C02 | C1 | Boat painter · Sample boards float face down in the kitchen. Flip one for a reflective signal plate. |
| C03 | C3 | Wedding photographer · Prints dry along the bedroom fan cord. Turn off the fan before opening a fragile album for the journal. |
| C04 | C4 | Holiday porter · Luggage tags cover a tea chest used as a seat. Tilt it into position as a step onto the porch roof. |
| C05 | C1 | Retired lifeguard · A split paddle braces a damaged wall. Take the spare line without pulling the brace or use the safer balcony. |
| C06 | C3 | Bath attendant · A tilted bath still holds dry folded towels. Pull its plug to drain the entry and expose a fallen locker key. |

### D · Spill Crown

**Mission props** · Pressure flags, counterweights, wheel and remote gates, inspection basket, isolated lines, certificate board, muster printer, live PA, chain warnings and fallback semaphore.

- [ ] **D1 Crest house** · Frame far ridge in square window. Eight test drums in two fours. Hang separate brass return bell over platform.

- [ ] **D2 Counterweight hall** · Expose weight runway behind mesh, keep inspection flags legible from both levels. Pin housing opens at rest.

- [ ] **D3 Penstock stairs** · One hollow tread above a brass plaque, basket with folding lip. Dry bypass under overhead pressure pipes.

- [ ] **D4 Master relay** · Fan three grated lanes around a relay cabinet. One thick lead reaches a hand-height patch bay. Leave room for Choir.

- [ ] **D5** · D3 west 190 m · Gauge shed / black float / spare battery / trench

- [ ] **S23 · Mira · D1–D3** · Reveal a red stripe in three wipe masks. Each clean pane frames a little more of the far gate. Place lookout silhouettes or reflective tape on the chosen side.

- [ ] **S24 · Inez · D2–D4** · Give the cylinder a deep scratch, the crank a missing wooden grip and the horn a separate shutter. Blank air still turns the reel. Show the warning crew waiting or the interrupt lamp dying.

- [ ] **R07 · D2 · Counterweight hall** · One flag rises against the stroke. Lock the inspection arm at slack and open the flag housing. Use the fixed landing above the bypass.

- [ ] **Secret** · D3 · A dry note. One stair rings hollow underfoot. Read the underside plate from the basket and open its matching inspection door. Unlock the old dam model for the journal.

- [ ] **Optional scene** · D1 · Count eight test drums twice without moving them. Rafi writes “still eight” on the test board.

| Home | Anchor | Household props and state |
| --- | --- | --- |
| D01 | D1 | Pressure reader · A wall of colored string connects the windows to meter sketches. Follow one to a blind corner that overlooks the lower floodgate. |
| D02 | D3 | Basket operator · The coat hook carries a homemade rope seat. Lower supplies through the kitchen floor instead of using the stairs. |
| D03 | D4 | Night announcer · A breakfast plate sits under a stopped clock. Wind it for a ten-second mechanical diversion. |
| D04 | D2 | Gate mechanic · Old valve wheels make a circular table. Unclip a spare handle to open the pantry shutter. |
| D05 | D3 | Window washer · A bent scaffold crosses a broken balcony. Pin it to the sill and use the outside return path. |
| D06 | D1 | Rescue diver · A cracked brass mask reflects the room upside down. Use it to inspect a blind stair without leaning over. |

## Final evacuation and clinic variants

Three hinged leaves above a waist-high card shelf. Stamp round, square, triangle and double-cut resident cards in groups of twelve. Workers carry a brass-edged strip in three groups of eight. Show 48 punched coach holes in six bays. Mount a spring clip above each cable load. The player can expand a group to inspect individuals or confirm a group at once. Replay Bo’s readback before commitment. He counts the seats consecutively from one through forty-eight as cards slide into place. Never add the twelve relay operators or Lev to either manifest.

Reuse G09 ART33 brass receiver plaque and seat-tag bag. Add a 25 cm chalk ellipse on the glass around a visible splice, six card rails and a worn cup hook that lines up with the opening shutter. Only the cable route needs lantern-only exposure. Preserve the selected clinic furniture.

- [ ] **The List** · three beams of eight lamps at A3, 24 paper beds, repaired trolley caster, salt sack, damp letter and signed winter order at I1.
- [ ] **The Swap** · two sets of twelve trunk seals, white kettle, curtained alcove, resident roll, schoolroom partitions, chalkboards and window condensation.
- [ ] **Second Bell** · K2 remote cable desk with C4 feed, three clips, return lamp, arrival bell, blackout windows, insulated medicine box, hearth pad and empty bed.
- [ ] **Shared close** · retain the same shutter and cup hook. Check the living reply, memorial, public and private evidence and final silent doorway. Keep only the selected branch visible.

## Delivery check

1. Return original editable sources, game exports and an itemized change log. Include the source object and exact scene trigger for every reuse decision. Avoid duplicate assets across sections.
2. Test pickup, handoff, use and save restoration. Check motion pivots, interaction reach, collision, material links, reduced effects and low-detail silhouettes. Test each unique home and both entries at every landmark.
3. Test the seven sounds against their actual gameplay triggers, including interruption and muted visual feedback. Keep the M22 splice hidden until the reveal. Separate D4 and arrival bells. Preserve silence at the clinic.
4. Record unresolved items with the blocker and next check. Keep unapproved dialogue, existing performance reviews and engine fixes distinct from file creation.

**Source trail** · Supplied Second-Bell-Campaign.md and Second-Bell-Equipment-Atlas.md, all 12 district plans, and the repository paths below.

- `games/zombie-survival/story-mode/plan/map/Karst-Valley-Map-Plan.md`
- `games/zombie-survival/story-mode/plan/audio/` · takes.tsv, movement.md and README.md
- `games/zombie-survival/story-mode/assets/audio/second-bell/` · missing.tsv, manifest.tsv and README.txt
- `games/zombie-survival/story-mode/` · build.sh, .gitignore, export_valley.py and export_cast.py
- `blender/manifests/` · phase07_66_catalog.json, phase10_discoveries_props.json and phase10_pa_system.json
- `blender/docs/ASSET_AUDIT_LEDGER.md` and `blender/scripts/phase10_props_icons/build_discoveries_props.py`

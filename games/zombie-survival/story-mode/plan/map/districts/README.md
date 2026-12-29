# Second Bell · Karst Valley map plan

[Missing assets and audio checklist](Missing-Assets-and-Audio.md)

Begin in **[West Road](I-West-Road.md)**. Walk from the stranded car to intake, divert the Walkers, bring the case through the shutter and return after the power decision. That street tests the same sound, inventory and crowd rules that decide the evacuation at Spill Crown.

[Asset and audio findings](Audit.md) · [132 addresses](Locations.csv) · [Existing valley overview](https://github.com/rahulxcodex/rg-engine/blob/5d1a2955cae061049e07e20f5b12167c427b8f7a/blender/renders/phase11_map/valley_overview.png)

| West · 0–2 km | 2–4 km | 4–6 km | East · 6–8 km |
| --- | --- | --- | --- |
| [A · Crown Mine](A-Crown-Mine.md) | [B · Pine Line](B-Pine-Line.md) | [C · Lake Vela](C-Lake-Vela.md) | [D · Spill Crown](D-Spill-Crown.md) |
| [E · Chalk Step](E-Chalk-Step.md) | [F · Civic Steps](F-Civic-Steps.md) | [G · Crosswire](G-Crosswire.md) | [H · East Works](H-East-Works.md) |
| [I · West Road](I-West-Road.md) | [J · Ration Row](J-Ration-Row.md) | [K · Rail End](K-Rail-End.md) | [L · Reed Port](L-Reed-Port.md) |

North is up. Each district measures 2 × 2 km. The southwest corner is (0, 0). Use zero-based 250 m cells, 32 across and 24 high. Load a moving 3 × 3 neighborhood and preview two cells ahead. Pin occupied transport, pursuits and moving gates in memory. The district sheets linked in each file show the existing base layout. New encounter lanes and placement corrections are described in the text.

## Build order

| Pass | First visit or return | What must work before expanding |
| --- | --- | --- |
| M01–08 | I → J → K | Preserve one battery owner, the powered street and the first displaced crowd through a rail return. |
| M09–16 | L → H → G → F | Expose the false transfer. Lower the tide, cross the bridge, hear the 24 names and retain the hearing outcome. |
| M17–24 | E → A → B → C | Meet Ana through the grille. Keep the edit inaudible until M22. Drain the pool independently of the lake. |
| M25–32 | D → H → G → F → J → K | Route current back through the works. Carry the brake choice into the empty trial and prove the 48-seat limit. |
| M33–40 | K → J → I → E → A → B → C → D → K → I | Rehearse the carry, open winter shelter, move three groups of eight, silence the loop and restore the same clinic for each ending. |

## Routes

| Unlock | Link | Feature | Check |
| --- | --- | --- | --- |
| M02 | I4-J1 | Clinic fence | Paint the district arrow on the open leaf. Stage a garden lane for stretchers. |
| M05 | J2-K1 | Coal passage | Show the ladder above the flood line if the tunnel fills. |
| M08 | K2-L1 | Freight gate | Open a siding to the landing. Keep L1 beyond the Phase 1 test boundary until Phase 2. |
| M12 | L4-H1 | Raised road bridge | Give the tow a berth and a protected pedestrian edge. |
| M14 | H3-G1 | Rooftop cable walk | Offer the service lift and an accessible landing if the roof is missed. |
| M15 | G2-F1 | Hotel shutters | Open the laundry route for a denied front entrance. |
| M17 | F4-E2 | Survey trail | Stage Kim at E1 on the outward journey. Keep the low path in both directions. |
| M18 | E4-A1 | Dry shaft | Show falling water and paint return arrows below the fan duct. |
| M21 | A4-B1 | High path | Land below the chairs and keep the service cabin foot return. |
| M23 | B4-C1 | Firebreak | Show the hotel above the spill line before removing the mud route. |
| M25 | C4-D1 | Crest bridge | Set a drum layby and a safe turn for the return crew. |
| M26 | D3-H4 | Penstock | Match stairs and basket landings. Preserve a lit service stair. |
| M30 | G3-F3 | Witness route | Rejoin from the G1 detour. Keep a clear path to the delivery hatch. |
| M31 | F3-J4 | Cart approach | Stage the first green flag and a bus bypass. Leave both lanes open. |
| M31 | J4-K3 | Cart overpass | Reserve the second turn and regroup point outside baggage. |
| M32 | G2-K2 | Exchange freight link | Link safe stops when the trial resolves. Resume at the last complete stop. |
| M34 | I2-E1 | Relief bypass | Open the three snags in sequence. Keep a walking path past each. |
| M34 | E1-A3 | Quarry lift | Show dry switchbacks and the shelter heat outlet if the lift fails. |

For each district walk 1–2–3–4–1 and the earned 1–3 cut. Test all 78 links in both directions with markers off and after reload. Crossings on a drawing do not create new junctions. Place a decision every 120–220 m except at deliberate vistas. Start with 2 m footpaths, 3.5 m service lanes, 6 m roads and 1 m shoulders. Check vehicle gradients against 10%. The targets are 42 km² reachable and 6 km² scenic. Survey the actual dry, water and mixed areas in engine.

After M06 run the K2-J1-I2 cart. After M12 extend to L2 and H1. After M32 connect visited refuges by scheduled transfers. M37 adds supervised cable staging. Board visibly, advance daylight by travel time and allow a skip only after boarding, without pursuit or a loaded escort. Keep passengers off the test cable.

## Population and sound

| First appearance | HP · speed · damage | Warning and response |
| --- | --- | --- |
| Walker · M01 | 82 · 1.34 · 12 | Dragging sole. Repeats its last short path until disturbed. A 0.8 s reach exposes the head. Dodge or shove. |
| Runner · M03 | 65 · 3.32 · 16 | Red coat and a broken double step. Plants for 0.55 s before a straight sprint. Missed tackles leave it winded against cover. |
| Breaker · M04 | 115 · 1.6 · 20 | Forearms wrapped in old plaster. Tests a door twice before a third heavy blow. Move out to the hinge side and duck past. |
| Brute · M06 | 220 · 0.99 · 28 | Wide armor and a warning scrape. A 1.5 s shoulder turn precedes its charge. Knees and back remain exposed. |
| Wader · M10 | 90 · 2.0 · 14 | Floating coat hem, ripples and bubbles. A 1 s breach and pull slows the player. Reach shallows or brace to break contact. |
| Listener · M13 | 74 · 1.9 · 18 | Head twisted toward sound, bare feet. Nearly blind. After two dry clicks it runs to the last loud surface. Throw behind it. |
| Sleeper · M17 | 52 · 2.4 · 10 | Lies still except for a breathing collar. Rises in 1.8 s after vibration within 4 m. Quiet steps or light from a distance exposes it. |
| Clinger · M19 | 68 · 2.1 · 17 | Hanging work harness and falling grit. Drops after a 1.2 s shadow spread. Step forward, then aim at the buckle to trip it. |
| Bell carrier · M26 | 126 · 1.8 · 12 | A walking chain of shop chimes. Shakes for 2 s before alerting a 45 m area. Sever the dangling strap or lure it away. |
| Shadow · M26 | 138 · 2.6 · 21 | Reflective eye patch. Hides on lit edges and leaps between bright pools. Side lighting reveals its silhouette for a 1 s windup. |

The numbered P5 exports follow this table from INF01 to INF10. The district counts are proposed playtest groups. Use one point for Walkers and Sleepers, three for Breakers and Shadows, four for Brutes and two for the rest. Teach with 3–5 points, patrol with 6–10 and reserve 11–16 for assaults. Scripted boss support shares the arena budget. At H4 use two successive three-point lessons. At K4 the pair belongs to B01.

Keep at most 18 fully active infected including boss bodies. Allow two nearby attackers and one distant special. Place additional bodies on visible approach paths at least 30 m away and outside view. Hold six calm seconds between threats. Never replace killed or redirected groups on reload. Persist type, count, destination and last crossing. Leave unnamed paths quiet until a visible migration. Keep hearing and sight independent. A horn reaches 80 m, PA 150 m, glass 22 m and crouch 3 m. Halve hearing per solid wall. Reduce it by 25% in heavy rain. Search the last known point after 12 seconds without evidence.

Give a local call a five-second operation, a flat box a ten-second hand crank and each cone a 45-second cooling needle. After M14 a remote call spends one cell within a discovered district pair. Reserve the multi-district diversion for M35 and M39. Show a square pulse for a broadcast and two round marks for a human reply. Persist the crowd at its last crossing.

Use a numbered service point at each anchor, with full routing controls at the refuge. Start with the wired I1/I4 pair. Use I1/I2 for the opening occlusion test. Attach idle, alert, attack, impact and fall variants to the moving body. Match each warning with a visible tell. Pause dialogue during danger. Give the living reply its own channel and a matching visual pulse. Never let Resonance substitute for a signal, certificate or person.

## Departures

Keep D1 provisional through M38. M39 ends by hand at the relay. Escort the roster via D3–H4 and freight to K2 without a skip. Confirm at M40B. Every branch accounts for 72 people once. Ana is W24. Guides travel outside the count.

| Choice | K2 coach | Remaining 24 | M40C errand and I1 return |
| --- | --- | --- | --- |
| The List | Residents 01–48 | A3 houses workers W01–24 | Light three beams of eight. Lay out 24 paper beds at I1 without blocking a door. Show the repaired trolley and letter. |
| The Swap | Residents 01–24 and W01–24 | A3 houses residents 25–48 | Seal two sets of twelve trunks. Carry Lena’s kettle to the last alcove. Turn I1 into a schoolroom. VOICE determines Lev’s place. |
| Second Bell | Residents 01–48 | C4 sends W01–08, 09–16, 17–24 | Operate remotely at K2. Wait for each lamp and the independent arrival bell. Carry medicine from dark I1 to A3 and return to the memorial. |

Cable requires LINE from S09 or S19, BRAKE from S05 or S16 and WITNESS from S08 or S14. Test each missing condition and all three together. At M40D silence the sliver, let Lev tap by hand and wait for a living reply.

## Acceptance walk

Run the opening with and without sound and powers. Check the copy of R01 never grants twice. Complete a zero-side-story route and a full certificate route. Reload each boss phase with its original cache, including S08 and S15 only on acceptance. Revisit each district from a neighbor. Reject any lost body count, replayed choice, duplicate handoff, wet refuge, inaccessible fragment return or dialogue heard before its reveal.

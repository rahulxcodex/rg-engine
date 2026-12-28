# Second Bell · Gemini recording plan

**DONE** · [20 edited cues](../../assets/audio/README.md), [42 voice profiles](cast.md), [take sheet](takes.tsv) and 87 timed prompts. **NOT DONE** · new Gemini renders, performance approval and in-game playback. Exclusive to Story Mode.

## Start with B001

1. Paste just **B001** from [Dialogue](dialogue.md) into Gemini. Use speech generation for voices. Save the original return as B001.wav or B001.mp3. B001 and B002 together cover the booth and clinic. Check Lev and Inez against the first PA and shutter exchange before extending their sessions.
2. Return the audio with its batch number. Use a suffix for revisions, such as B001-t02.wav. Keep raw reels outside the game. Record which Gemini model, voice preset and take were used. Reuse the same voice setting across live, phone and recorded lines where supported.
3. Target roughly two minutes per request. Windows include performance and decay. Remove the three-second gaps before placing takes. If Gemini shortens a reel, ignores silence, sings dialogue or swaps voices, retry affected rows individually with their voice card and the same text. Ask for just that window’s duration starting at zero. Keep its ID as the filename.
4. Core B001–B077 covers 1,308 takes in 2 h 33 min 50 s including separation. B078–B084 are conditional casting options. B085–B087 replace any unsatisfactory uploaded cues at their original design lengths. All 87 together target 2 h 53 min 35 s. Every batch is 1:37–2:25.

| Open prompts | Batches | Count | Takes | Total min:sec |
|---|---|---:|---:|---:|
| [Dialogue](dialogue.md) | B001–B038 | 38 | 618 | 76:27 |
| [Shared](shared.md) | B039–B043 | 5 | 87 | 9:37 |
| [Signals](signals.md) | B044–B046 | 3 | 48 | 5:28 |
| [World beds](world_beds.md) | B047–B049 | 3 | 22 | 7:11 |
| [Encounters](encounters.md) | B050–B052 | 3 | 41 | 4:59 |
| [Infected](infected.md) | B053–B060 | 8 | 150 | 15:06 |
| [Movement](movement.md) | B061–B063 | 3 | 72 | 6:35 |
| [Equipment](equipment.md) | B064–B069 | 6 | 123 | 11:44 |
| [Transport](transport.md) | B070–B072 | 3 | 50 | 6:57 |
| [Interactions](interactions.md) | B073–B077 | 5 | 97 | 9:46 |
| [Follower options](follower_options.md) | B078–B084 | 7 | 133 | 13:41 |
| [Replacement](replacement.md) | B085–B087 | 3 | 20 | 6:04 |

## Recording logic

- [Campaign](../Second-Bell-Campaign.md) supplies spoken words. [Main quests](../main-quests.md), [side jobs](../side-quests.md) and [Story Mode](../story-mode.md) supply triggers. The [equipment atlas](../Second-Bell-Equipment-Atlas.md), [map](../map/Karst-Valley-Map-Plan.md), [sound brief](../master/09-Art-and-production.md), [threats](../master/07-Infected-and-bosses.md) and [Resonance](../master/10-Resonance.md) guide effects. The Gemini master supplies the 20 original cue names and replacement briefs.
- Take IDs are production filename stems. Search takes.tsv by speaker, cue, text, M01A–M40D, S01–S24 or R01–R09. Start and end are seconds from the batch head. Source lines refer to the plans at b6458ef. Reel order groups performances. Assemble dialogue in campaign order. Only text following SAY is spoken.
- Play the offer before acceptance, field exchange at complication and only the chosen A or B closing branch. Use defer and return on postponed jobs. A late giver speaks the shared late line. Bo reads only actual late helpers, once each, followed by his acknowledgement. Companion options cover seven replies each for 19 contacts. Generate only sets needed for active followers.
- Derive phone, radio, PA, pipe and tape from clean performances. Try 300–3400 Hz on phone, 250–4200 Hz with soft saturation on radio, 350–3800 Hz with short metal reflection on PA, a short hollow resonance on pipe, and light treble loss with separate hiss on tape. Check consonants after processing.
- M04 POWER, M16 NAMES, M22 VOICE, M27 CREW, M29 TAG, M30 CHAIR, M34 STEWARD and M36 SCOUT are exclusive choices. Pause dialogue during danger. Resume at a safe beat. Playback never advances simulation.

## Synchronisation sheet

| Scene | Placement and exclusions |
|---|---|
| M01 booth, 68 s | 0–12 s tally, Inez then Lev. Stop clock at 8 s. At 12–24 s the hand hits before the rumble. At 24–38 s drop the call under the roof and cuff break. At 38–53 s jump the jack, repeat the failed handle turn, call to Marek. At 53–68 s overlap three phones, lift one, then Lev. Allow the 65 s visual caption. Cue 02 is an insert. If it duplicates practical clock or phones use clean B044 layers. |
| M01 / M05 | Reuse vo_m01a_lev_205 for M01D and M39A. Three shutter contacts attract attention. Two taps or the optional call bring a reply. Place R01 at the wristband even on the pharmacy route. M05 gutter scrape ends, then reveal Ana’s clean pair. Keep Knock distinct. |
| M14 / M16 | Mill, Exchange and Ridge ring in sequence. Play the birthday check once. S11 cup five cuts short. At M16 give Saye’s challenge and one tray outcome before the roll. Assemble Ana L936–938 from B014–015 around Ivo’s B038 correction. Keep group totals 8, 16, 24. Apply NAMES after the last group. |
| M21 / M22 | Keep the complete order inaudible until M22C. Play the supervisor’s B038 original then Lev’s B008 cut. Preserve the six-second condition. Public B008–009 admission waits for taps. Private delivery goes to the ridge. In M35D take only “Clear the square.” from the PA master. |
| S20 / M35 | Save B049 forest air once. Print the same bird mark at 14 and 44 s on two matching copies. Put the imitation horn at 28 s on the altered copy only. Display aligned evidence marks. Place three rerouted M35 horns separately with a navigable quiet gap. |
| M25–M38 | M27 manual choice keeps motor silent at M32. In M37 choose each present, available or spent hint separately. In M38 play the lamp decision with all three certificates. Confirmation preserves the return point. |
| M39 | Reuse Inez’s S24 field warning from B018, or run the audible three-second blank from B045 to suppress Saye. Without S24, Lev warns. If audible, choose live retained or recorded council objection. Chain warns two seconds before reversal. Cut Lev mid-inhale, kill PA only. Keep wind, speech and movement. Leave four seconds scoreless. Ana taps, then sounds the D4 signal, with semaphore fallback. No fanfare. |
| M40 board | B023 seat readback runs 1–48. Cancel before stamping. List sends residents by rail and workers to the ridge. Swap sends 01–24 plus W01–24 by rail. Play Ana’s two B014 resident rolls at the Swap radio opening, before the registrar answers. Keep all departures exclusive. |
| M40 cable | Require LINE + BRAKE + WITNESS. Yara speaks for S08, including dual qualification. Otherwise Pavel speaks for S14. Three loads of eight, clinic dark on first departure. Ring camp_arrival only after Ana reaches the maintenance camp. Keep it separate from D4. |
| Final minute | 0–15 s replay the public admission or Ana’s private introduction and original directive. At 15–26 s use retained or council ledger lines. At 26–40 s use M40D cup lines in L1894–96 order. At 40–57 s let Lev initiate and Inez answer or let Inez initiate and Lev decide. At 57–60 s hold on the empty door. No final speech, powers or score. Start cue 03 on credits. |

## Mix and acceptance

1. Use 04 I, 05 J/K, 06 L/C, 07 E/A, 08 H/G, 09 B, 10 D and new B047 Civic Steps F. Crossfade beds over 2.5 s. Audition three repeats and match the seam. Keep clues on separate emitters.
2. Use 11 for stealth, 12 for combat, 13 for B01/04/06/07 and 14 for B02/03/05/08/09/10. Duck behind tells. B050–052 supply physical signals, B053–060 cover 10 types × 5 actions × 3 performances. The Choir replays Lev. White Dog is a human rescuer. Keep the real dog separate.
3. Cues 15–18 support Knock, Hush, Recoil and pickup. Trigger Hush and Recoil lines on second and fourth unique finds. Keep the irregular clang at its target. Hush affects walking and crouching only. Preserve glass, alarms, pain and shots. Cue 19 needs two attacks 1.8 s apart. Use the isolated electronic call and separate hand-struck bells for story signals. Suppress 20 over narrative silence.
4. Trigger one attack per simulated shot. Schedule bursts in game. Separate cycle, reload handling, seating and room or outdoor tails. Match surfaces for steps. Trigger exertion on state changes. Loop vehicles at stable RPM. Repeat one tin rattle every two seconds for ten seconds.
5. Inspect actual waveforms against expected windows. Verify words, attacks and tails by ear. Keep unprocessed masters. Export individual Ogg takes to staging. Keep text, channel, duration, approval and mouth timing beside each line. Bind to actual runtime IDs and exact subtitles only after review.
6. Match [Story soundscape](../../soundscape.js) at −18 ±2 LUFS integrated, ceiling −1 dBTP for the game mix. Start speech at 0 dB, action −3, score −9, ambience −12, UI −6. Duck score and ambience another 6.5 dB under speech. Check mono, night range and ten blind indoor/outdoor and left/right trials. Aim for eight correct per ten. Pair signals with count, source, direction and visual or tactile cues. Test muted and interrupted playback.
7. The atlas describes Ana’s weather report, Bo’s practice-card joke and Ota’s rowing joke without exact dialogue. The PA design describes a dispute and radio responses without a script. Hold these lines for approved text. The I2 dispatcher has an explicit line. Interface narration follows localized strings separately.

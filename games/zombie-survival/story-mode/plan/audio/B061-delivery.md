# Second Bell delivery

## Lev

Each row identifies an individual Sound recording by its original name and the matching output pair under `story-mode/assets/audio/second-bell/`. The manifest retains the planned reel windows. The individual sources start at zero. All seven pairs decoded to the exact planned frame count at 48 kHz mono, with PCM24 masters and Vorbis previews. Peaks below are measured true peaks in dBTP.

| Original | Master | Preview | Seconds | WAV / OGG |
| --- | --- | --- | ---: | --- |
| breath_brisk.wav | masters/breath_brisk.wav | staging/breath_brisk.ogg | 5 | −3.40 / −4.27 |
| breath_exhausted.wav | masters/breath_exhausted.wav | staging/breath_exhausted.ogg | 6 | −3.39 / −3.26 |
| pain_breath.wav | masters/pain_breath.wav | staging/pain_breath.ogg | 3 | −3.39 / −3.42 |
| cold.wav | masters/cold.wav | staging/cold.ogg | 4 | −2.95 / −3.24 |
| cough.wav | masters/cough.wav | staging/cough.ogg | 3 | −3.40 / −3.38 |
| dive.wav | masters/dive.wav | staging/dive.ogg | 3 | −3.30 / −3.68 |
| surface.wav | masters/surface.wav | staging/surface.ogg | 4 | −3.37 / −3.37 |

The Git index contains both paths for every one of 1,461 distinct planned IDs. A mock Audio player received the first three cues through updateExertion and the remaining four through direct play calls in table order. Performances remain pending review for Lev continuity, breath counts, unwanted speech and transitions. After approval, test the packaged game for exposure and water triggers and verify Hush preserves breathing and coughing. Existing runtime assets and held dialogue remain unchanged.

## Weapon icons

Under `blender/renders/second_bell_phase1/`, each directory below supplies `icon_512.png` and receives `icon_512_matte.png`. IC62 uses opaque RGBA. The new exports use the original alpha over a background reconstructed by interpolating across the weapon in IC62's overcast matte. Recomposition matched every channel at both sizes.

| Directory | 512 px | 48 px |
| --- | --- | --- |
| ic61_tram_clerk_t6 | Pass | Pass |
| ic63_kiln_bell_k4 | Pass | Pass |
| ic64_snowglass_s3 | Pass | Pass |
| ic65_ferryman_f2 | Pass | Pass |

Reuse the five existing GLBs. Each contains a SupportSocket. Separate animation of the pointer, leaf and catching weight remains unverified. Check rig motion, reload contacts and sleeve clearance in the equipped view before approving those interactions.

## Runtime follow-up against 9115de8

All 1,461 IDs had matching file headers and every staged OGG matched the manifest SHA-256. The web build now stages all seven Lev WAVs. In Chromium, Clinic activated Hush with 299 ticks remaining. All seven cues advanced at nonzero volume with manually supplied player states, footfall radius was zero and sprint cancelled Hush. The opening supplies movement, stamina and damage. The valley now samples the renderer’s rain and shelter model, the four-metre slide smoke volume and the water depth at the camera. The district regression tests cover the event edges. The seven packaged masters measured −24.2 to −17.0 LUFS integrated with peaks at or below −3.0 dBFS. These technical checks leave the performance sign-off open.

Run `node qa/rifle-clips.mjs` after building. The proxy and hero AR30 now play authored fire, empty reload and tactical reload clips. Both passed bolt, trigger and magazine motion checks. The P2 olive sleeve cleared the rifle along the lateral axis by at least 19 mm across all sampled ticks. A visual check of the individual fingers and magazine handoff remains open. IC62 has 13 clips including both reloads. IC61 and IC63–65 each have one fire clip. The IC62 reader contains a copper pointer primitive. The inspection rotates it at the source hinge and adds independent runtime hinges for the IC64 felt leaf and IC63 catching weight. Equipped gameplay integration remains open.

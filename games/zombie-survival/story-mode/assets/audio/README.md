# Second Bell · editorial cuts

**DONE** · 20 stereo Ogg Vorbis files at 44.1 kHz. **PLACEHOLDER** · cue assignments, loops and gameplay sync pending listening review. The [generation guide](../../plan/audio/README.md) includes isolated replacements.

| Cue | File | Source in–out | Length (s) | Gain (dB) | LUFS-I | dBTP |
|---|---|---|---:|---:|---:|---:|
| 01 | [music_main_menu_second_bell.ogg](music_main_menu_second_bell.ogg) | 0:00.000–0:24.000 | 24.000 | -9.2 | -18.1 | -8.5 |
| 02 | [music_prologue_dispatch.ogg](music_prologue_dispatch.ogg) | 0:27.000–0:45.000 | 18.000 | +4.9 | -18.1 | -2.0 |
| 03 | [music_ending_wait_for_answer.ogg](music_ending_wait_for_answer.ogg) | 0:48.000–1:10.000 | 22.000 | -8.2 | -17.9 | -7.7 |
| 04 | [amb_west_road_clinic.ogg](amb_west_road_clinic.ogg) | 0:00.000–0:14.000 | 14.000 | -2.4 | -18.0 | -2.6 |
| 05 | [amb_ration_rail_yard.ogg](amb_ration_rail_yard.ogg) | 0:14.000–0:28.000 | 14.000 | -3.5 | -18.0 | -3.5 |
| 06 | [amb_reed_port_lake.ogg](amb_reed_port_lake.ogg) | 0:28.000–0:42.000 | 14.000 | -5.8 | -18.0 | -5.9 |
| 07 | [amb_chalk_crown_mine.ogg](amb_chalk_crown_mine.ogg) | 0:42.000–0:56.000 | 14.000 | -1.7 | -18.0 | -1.8 |
| 08 | [amb_east_works_crosswire.ogg](amb_east_works_crosswire.ogg) | 0:56.000–1:10.000 | 14.000 | -4.0 | -18.0 | -3.8 |
| 09 | [amb_pine_radio_studio.ogg](amb_pine_radio_studio.ogg) | 1:10.000–1:24.000 | 14.000 | -4.4 | -18.0 | -4.5 |
| 10 | [amb_dam_crest.ogg](amb_dam_crest.ogg) | 1:24.000–1:38.000 | 14.000 | -5.8 | -18.0 | -5.7 |
| 11 | [music_stealth_listening.ogg](music_stealth_listening.ogg) | 1:38.000–1:52.000 | 14.000 | -1.4 | -18.6 | -1.6 |
| 12 | [music_combat_hold_shutter.ogg](music_combat_hold_shutter.ogg) | 1:52.000–2:06.000 | 14.000 | -4.4 | -18.0 | -4.0 |
| 13 | [music_boss_industrial.ogg](music_boss_industrial.ogg) | 2:06.000–2:20.000 | 14.000 | -5.4 | -18.0 | -5.2 |
| 14 | [music_boss_acoustic_choir.ogg](music_boss_acoustic_choir.ogg) | 2:20.000–2:36.000 | 16.000 | -4.5 | -18.0 | -4.6 |
| 15 | [sfx_resonance_knock.ogg](sfx_resonance_knock.ogg) | 2:36.000–2:39.310 | 3.310 | -6.1 | -17.9 | -6.1 |
| 16 | [sfx_resonance_hush.ogg](sfx_resonance_hush.ogg) | 2:39.310–2:42.621 | 3.311 | -5.9 | -18.0 | -6.4 |
| 17 | [sfx_resonance_recoil.ogg](sfx_resonance_recoil.ogg) | 2:42.621–2:45.931 | 3.310 | -1.7 | -18.0 | -5.2 |
| 18 | [sfx_discovery_fragment.ogg](sfx_discovery_fragment.ogg) | 2:45.931–2:50.069 | 4.138 | +1.8 | -17.9 | -1.9 |
| 19 | [sfx_second_bell_double.ogg](sfx_second_bell_double.ogg) | 2:50.069–2:55.034 | 4.965 | +2.0 | -18.0 | -2.6 |
| 20 | [sfx_refuge_objective_done.ogg](sfx_refuge_objective_done.ogg) | 2:55.034–3:00.000 | 4.966 | +17.0 | -18.3 | -1.5 |

## Edit decisions

- 01–03 use clock_stopped_at_eight.mp3. Removed 24–27 and 45–48 s per the supplied map. Both intervals contain recorded material. The decoded file ends at 69.042 s. Cue 03 carries the natural decay plus approximately 0.958 s zero padding to 70 s.
- 04–14 use the supplied approximate starts in waiting_for_the_bell.mp3. Preserve native speed. District beds are 14 s, combat cues are 14–16 s.
- 15–20 share 156–180 s of the long reel. Divide in the planned ratios 4 / 4 / 4 / 5 / 6 / 6, rounding boundaries to the nearest millisecond. Source ends at 179.905 s. Cue 20 includes about 0.095 s padding. The signal drops below −45 dB near 177.576 s. The large gain adjustment reflects an existing fade. Prioritise isolated replacements before using these six as player feedback.
- FFmpeg silence detection at −45 dB found no three-second separators. Repeating transients are about 0.75 s apart in much of the long reel. Titles follow the supplied cue sheet. No instrument identification, beat alignment or separation of mixed sources is implied.
- Trim decoded samples, reset timestamps, pad missing tail only, fade in 9 ms, fade out 450 ms on 01, 160 ms on 02–14 and 80 ms on 15–20. Apply listed constant gains. Encode libvorbis quality 5, then measure decoded files with FFmpeg ebur128 and true peak enabled. Verify the combined mix independently.

## Source SHA-256

- Clock · 243da2d06c78de5f6adac988bb72f3edafc1d2d825a30331f207a867ceee2414
- Waiting · 61b6e5c517a42786007727f7d26d5a1fd236ba2d7c9495dd622739da09af7823

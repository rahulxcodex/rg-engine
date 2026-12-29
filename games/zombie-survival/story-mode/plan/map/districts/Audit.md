# Second Bell · asset and audio audit

[Map plan](README.md) · [File inventory](Assets.csv) · [Cue register](Audio.csv) · [Home corrections](Home-check.csv)

**Planning status.** Start the West Road blockout with the existing exports. Resolve the building catalog, home addresses and dry landings before duplicating the other districts. Seven planned audio IDs lack matching files. No cue has final approval in the manifest.

## Scope

Compared the uploaded Second-Bell-Campaign.md and Second-Bell-Equipment-Atlas.md with [rg-engine at 5d1a295](https://github.com/rahulxcodex/rg-engine/blob/5d1a2955cae061049e07e20f5b12167c427b8f7a/README.md), the [valley plan](https://github.com/rahulxcodex/rg-engine/blob/5d1a2955cae061049e07e20f5b12167c427b8f7a/games/zombie-survival/story-mode/plan/map/Karst-Valley-Map-Plan.md), [map generator](https://github.com/rahulxcodex/rg-engine/blob/5d1a2955cae061049e07e20f5b12167c427b8f7a/blender/scripts/phase11_map/build_karst_valley_map.py), [infected rules](https://github.com/rahulxcodex/rg-engine/blob/5d1a2955cae061049e07e20f5b12167c427b8f7a/games/zombie-survival/story-mode/plan/master/07-Infected-and-bosses.md), [take sheet](https://github.com/rahulxcodex/rg-engine/blob/5d1a2955cae061049e07e20f5b12167c427b8f7a/games/zombie-survival/story-mode/plan/audio/takes.tsv) and [audio manifest](https://github.com/rahulxcodex/rg-engine/blob/5d1a2955cae061049e07e20f5b12167c427b8f7a/games/zombie-survival/story-mode/assets/audio/second-bell/manifest.tsv). The uploaded story determines reveals and the atlas determines addresses. Encounter counts, beat pins, additional stock and conflict resolutions are design proposals.

The inventory covers 5,116 tracked media paths under blender/ and games/zombie-survival/. Each row gives the Git object and a planning role. Git LFS entries can be pointers. Binary integrity, LFS availability, mesh quality, rig compatibility, audio playback, looping and in-engine performance remain unverified.

| Group | Tracked files | Placement rule |
| --- | --- | --- |
| Models and sources | 148 GLB, 62 BLEND | Prefer dedicated story exports. Keep alternate bodies, old Outbreak models and CC0 references separate. |
| Audio | 1,639 WAV, 1,491 OGG | Bind by cue ID. Keep originals, previews, legacy sounds and editorial alternatives outside the active mix. |
| Images and review | 1,514 PNG, 214 JPG, 15 EXR, 12 HDR, 21 MP4 | Bind surface maps to parent materials. Use turntables, 192 map tiles, 12 district sheets and the overview for review. |

## Audio findings

Of 1,461 planned IDs, 1,454 match the manifest and both file paths. All 1,454 are pending, including 838 Piper voice takes. The remaining 616 include movement, equipment, world, music and encounter cues. The 20 editorial cuts are alternate versions. The S20 comparison pair and ten-second tin rattle are separate extras.

**Missing from B061** · breath_brisk, breath_exhausted, pain_breath, cold, cough, dive, surface. Bind the first three to Lev’s exertion and injury, cold to exposure, cough to irritants and dive/surface to water transitions at L and C. Keep visual feedback functional while those slots are empty.

Read Audio.csv relative to games/zombie-survival/story-mode/assets/audio/second-bell/. Footsteps follow the surface, gear follows Lev, transport follows its moving root and speech follows the live speaker or handset. Pins identify scene context. A remote speaker does not require a second body. Review the M22 splice, M35 horn direction and M39 silence before approving timing.

## Placement decisions and gaps

1. All 48 atlas coordinates agree with the map plan. The generator expects games/zombie-survival/story-mode/pkg/catalog.glb, absent from this tree. This is an ignored build output. Run the Story Mode build.sh exporter and check 48 landmark names plus 18 home variants. Treat catalog names as object requests. The script can fall back to other geometry.
2. Prefer dedicated Phase 7 exports for I1, I3, I4, I5, I02–I06 and D4 plus the modular kit. Keep one working meter and kitchen across I4 and I01. The home generator’s repeating anchor pattern disagrees with 51 of 72 atlas addresses. Home-check.csv records all 51. Coordinates use the landmark point as the approximate entrance until surveyed.
3. The lake exclusion function flags C01, C03 and C06 at the proposed atlas centers. Give them raised connections. C3 is intentionally flooded. Use the atlas +152 m lake reference provisionally and reconcile the generator’s +148 m elevation sample before setting door heights.
4. Fit the I1 car to the opening sight line. Use the 21 fleet and seven wildlife entries as seeds. Add search stock without duplicating named vehicles. Keep the wreck immobile. Provide a reachable pullout even in steep districts.
5. P5 has all ten infected and ten boss export paths. Check movement, containment and recovery clips. The Choir is a network encounter. The Bathers need three swimmers and the Coupled need two bodies. P4 has 21 character exports. Allocate the 72 evacuees by roster, with distinct bags and tags. Verify crowd variants and speaking rigs before close-ups.
6. IC01–65 describe inventory subjects. Some use a shared mesh or source collection. The five IC61–65 weapon exports, ceramic reader, C4 basket, R00 shard and P3 supply models are tracked. Check protected tools, sockets and inspect states separately. Use P9 water and VFX at wet sites. Compare P10 PA with the G09 rig before choosing one. Split horn, needle, service door and routing dial.
7. Verify or build the brake-car interior, opposite cable hut, moving controls, broken bridge vista, secret mechanisms and outpost dressing. Test each site from both entrances with an empty inventory and after its story change.

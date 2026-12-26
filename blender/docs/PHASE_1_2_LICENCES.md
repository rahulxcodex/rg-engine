# Phase 1 & Phase 2 (Hands Only) — External CC0 Asset Licences

All HDRIs and PBR texture sets used by Phase 1 (Materials & Lighting) and Phase 2 (FPS Arms, 4 variants — **no weapons**) are strictly **CC0 1.0 Universal (Public Domain)** and stored locally inside `blender/` so every `.blend` master works offline after a fresh clone.

## Reused HDRI Environments (Poly Haven)

| Local File | Asset ID | Author | Source | Licence |
|---|---|---|---|---|
| `blender/hdri/overcast.hdr` | `overcast_soil_puresky` | Poly Haven | https://polyhaven.com/a/overcast_soil_puresky | CC0 1.0 Universal |
| `blender/hdri/cold_dawn.hdr` | `syferfontein_0d_clear_puresky` | Poly Haven | https://polyhaven.com/a/syferfontein_0d_clear_puresky | CC0 1.0 Universal |
| `blender/hdri/sodium_dusk.hdr` | `industrial_sunset_puresky` | Poly Haven | https://polyhaven.com/a/industrial_sunset_puresky | CC0 1.0 Universal |
| `blender/hdri/moonlit_rain.hdr` | `moonlit_golf` | Poly Haven | https://polyhaven.com/a/moonlit_golf | CC0 1.0 Universal |

## Newly Fetched PBR Texture Sets (ambientCG)

| Local Slot | Asset ID | Resolution | Author | Source | Licence |
|---|---|---|---|---|---|
| `blender/textures/cc0/metal_brushed/` | `Metal009` | 1K-JPG | Lennart Demes / ambientCG | https://ambientcg.com/view?id=Metal009 | CC0 1.0 Universal |
| `blender/textures/cc0/leather_dark/` | `Leather026` | 1K-JPG | Lennart Demes / ambientCG | https://ambientcg.com/view?id=Leather026 | CC0 1.0 Universal |
| `blender/textures/cc0/leather_tan/` | `Leather030` | 1K-JPG | Lennart Demes / ambientCG | https://ambientcg.com/view?id=Leather030 | CC0 1.0 Universal |
| `blender/textures/cc0/rubber/` | `Rubber004` | 1K-JPG | Lennart Demes / ambientCG | https://ambientcg.com/view?id=Rubber004 | CC0 1.0 Universal |
| `blender/textures/cc0/plastic/` | `Plastic013A` | 1K-JPG | Lennart Demes / ambientCG | https://ambientcg.com/view?id=Plastic013A | CC0 1.0 Universal |
| `blender/textures/cc0/fabric_olive/` | `Fabric036` | 1K-JPG | Lennart Demes / ambientCG | https://ambientcg.com/view?id=Fabric036 | CC0 1.0 Universal |
| `blender/textures/cc0/fabric_denim/` | `Fabric061` | 1K-JPG | Lennart Demes / ambientCG | https://ambientcg.com/view?id=Fabric061 | CC0 1.0 Universal |
| `blender/textures/cc0/fabric_knit/` | `Fabric024` | 1K-JPG | Lennart Demes / ambientCG | https://ambientcg.com/view?id=Fabric024 | CC0 1.0 Universal |
| `blender/textures/cc0/moss_foliage/` | `Moss002` | 1K-JPG | Lennart Demes / ambientCG | https://ambientcg.com/view?id=Moss002 | CC0 1.0 Universal |
| `blender/textures/cc0/sand_soil/` | `Ground054` | 1K-JPG | Lennart Demes / ambientCG | https://ambientcg.com/view?id=Ground054 | CC0 1.0 Universal |

## Reused CC0 PBR Texture Sets (from Phase 7/8)

Also reused directly from `blender/textures/cc0/` (all documented in `blender/docs/PHASE_7_8_LICENCES.md`): `asphalt`, `concrete`, `concrete_damaged`, `plaster`, `plaster_damaged`, `red_brick`, `corrugated_metal`, `painted_metal`, `rust_metal`, `wood_planks`, `wood_floor`, `fabric_burlap`, `mud_soil`, `forest_floor`, `gravel`, `limestone`, `rock_cliff`, `slate_roof`, `pool_tile`, `ceramic_floor`, `bark_pine`, `bark_birch`.

## Procedurally Synthesized Seamless Maps

Human skin micro-pore / vein albedo+normal+roughness maps, seamless multi-octave water ripple normal+roughness maps, wet-puddle roughness/specular modulation masks, and tactical stitching/knuckle bump maps generated locally under `blender/textures/phase01/` and `blender/textures/phase02/` are original works authored specifically for `rg-engine`.

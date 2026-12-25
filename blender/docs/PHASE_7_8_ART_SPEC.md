# Phase 7 & 8 — Art Specification & Reference Dimensions

> Strictly scoped to **Master Prompt Phase 7 (Buildings & Interactions)** and **Phase 8 (Terrain, Nature & Animals)** for `rg-engine` (DEADZONE / Second Bell). Phases 1–4 are developed separately and untouched.

## 1. Real-World Scale, Naming & Technical Standards

- **Units:** Metric (`1.0 Blender unit = 1.0 meter`), ground level `Z = 0.0`, camera eye height `1.62 m`.
- **Axes:** Blender `Z-up`, glTF 2.0 exported with `export_yup=True` (`+Y up`), applied scale `[1.0, 1.0, 1.0]`.
- **Snap Grid (Modular Architecture):** `0.25 m` increment; clear doorway width `>= 1.0 m` (clinic double doors `2.10 m`), corridor circulation `>= 1.25 m`, door height `2.10–2.40 m`, storey height `2.8–3.4 m`.
- **Texel Density Target:**
  - Exterior masonry/plaster/slate/asphalt/gravel: `0.5–0.65 UV/m` tiling (`~512 px/m` on 1K scan sets, crisp at gameplay distance).
  - Interior floors/woodwork/furniture: `0.65–0.90 UV/m`.
  - Hero signage plaques & posters: full `0..1` UV card dedicated texture (`512–1024 px`).
  - Botanical foliage cards: `1024 × 1024` alpha-cutout RGBA (`MASK`, clip threshold `0.38`).
- **Naming Conventions:**
  - Hero landmark masters: `ART09_I1_WestRoad_Clinic`, `ART11_I4_Deni_Cottage`.
  - Catalog landmarks: `BLDG_<ID>_<Name>` (exact IDs `A1`–`L4` from `docs/second-bell/Locations.csv`).
  - Home archetypes: `HOME_<Family>_<Condition>` (`Authored`, `Adapted`, `Damaged`).
  - Modular kit: `MOD_*`, interactive mechanisms: `INT_*`, props: `PROP_*`.
  - Nature/terrain: `P8_*`, animals: `ANIM_<Species>_*`.
  - Collision proxies: `COL_*` (simplified decimated wireframe mesh, hidden from render).
  - Sockets: `SOCK_*` (empty arrow transform).
  - LOD tiers: `*_LOD1` (~45–48%), `*_LOD2` (~20–22%), `*_LOD3` (~8%).
- **Export Settings:** Isolated `.glb` per hero/rigged asset via `export_isolated_glb(..., export_animation_mode='NLA_TRACKS', export_yup=True, export_materials='EXPORT')` with **zero leaked animations** and **embedded image textures**.

## 2. Documented Real-World Reference Dimensions (No External Photos Attached)

No external reference photos were attached to this task; all dimensions and visual targets follow `docs/second-bell/04-Atlas-and-homes.md`, `09-Art-and-production.md`, `Districts.csv`, `Locations.csv`, `Homes.csv`, and standard architectural/biological proportions:

| Asset | Real-World Dimensions | Key Architectural / Anatomical Notes |
|---|---|---|
| `I1` West Road Clinic | `16.0 × 12.5 × 4.6 m` (+ parapet & HVAC) | Dual North/South `2.10 m` exits, parapet coping, green cross fascia lightbox, rescue-orange dado double stripe stopping cleanly at door jambs |
| `I4` Deni's Line Cottage | `10.0 × 12.0 × 8.4 m` ridge | Exact 2-story floorplan (`04-Atlas-and-homes.md`): mudroom, sitting room w/ radio+copper cup, kitchen w/ 2 bowls+ceramic patch, pantry, bath, stairs w/ dark loose tread #6, bedroom w/ meter+flour sill, sewing room escape onto side shed roof |
| `B2` Lookout Tower | `5.8 × 5.8 × 15.2 m` | Tapered cross-braced timber trestle, catwalk, 360° glazed cab |
| `I2` Sector 07 Helipad | `16.0 × 16.0 m` apron, `12.4 m Ø` pad | Concrete pad w/ painted yellow circle + white `H` + `SEC 07`, perimeter lights, watch booth, windsock |
| `L3` Grounded Boat | `6.6 × 17.0 × 7.7 m` | Lofted steel ferry/tug hull, timber deck, pilothouse, orange smokestack, mast, lifering |
| `P8` Road & Rail Module | `7.6 m` asphalt road, `1.44 m` rail gauge | Beveled concrete curbs w/ expansion joints, puddles, ballast bed, creosoted sleepers, I-profile rails, K-rail Jersey barriers, sandbags, curved sodium lamp |
| Scots Pine / Forked Pine | `10.6–11.4 m` tall, `~6 m` crown spread | Flared roots, gnarled multi-order boughs, ~250+ curved V-bent alpha needle-spray cards |
| Silver Birch | `8.8 m` tall | Chalk-white lenticel bark, arching multi-fork twigs, serrated leaf twig alpha cards |
| Rescue Dog (`E1`) | `0.85 m` shoulder-to-rump, `0.66 m` ear tip | Shepherd proportions, tucked abdomen, hock angle, erect ears, reflective harness + brass tag |
| Valley Stag (`B04`) | `1.15 m` body, `1.62 m` head, `2.38 m` antler tip | Deep chest, slender legs, cloven hooves, 8-point branched antlers (brow, bez, crown) |
| Carrion Crow | `0.50 m` body, `~0.95 m` wingspan | Hooked stout beak, layered primary/secondary flight feather cards, fanned wedge tail |
| River Eel / Trout (`L4`) | `1.10 m` eel / `0.56 m` trout | Wet olive-bronze eel w/ dorsal ribbon fin & yellow-rimmed eye; speckled trout w/ forked tail |

## 3. District Color & Material Palette (CC0-Backed)

- **West Road (`I`):** Wet slate asphalt, cream stucco render, enamel green clinic trim, rescue orange double stripe (`#D95C22`), warm interior lit curtains (`#C8A575`).
- **Crown Mine / Chalk Step (`A`, `E`):** Cold karst limestone, weathered corrugated steel, dark concrete, rust hatches.
- **Pine Line / Reed Port (`B`, `L`):** Oiled timber, weathered plank docks, silver birch bark, Scots pine needles, olive reeds.
- **Lake Vela / Civic Steps (`C`, `F`):** Faded plum plaster (`#8A6670`), cream canvas, turquoise pool tile (`#4FA6AC`).
- **Crosswire / East Works / Ration Row / Rail End (`G`, `H`, `J`, `K`):** Peach stucco (`#CF9E80`), oxide red steel (`#9A3A2E`), red brick, dull orange awnings (`#B86238`), galvanized sheds.

## 4. Look-Dev Lighting (4 CC0 Poly Haven HDRIs)

All renders use real equirectangular HDRIs in `blender/hdri/` — zero rectangular area-light cards:
1. `overcast.hdr` (`overcast_soil_puresky`)
2. `cold_dawn.hdr` (`syferfontein_0d_clear_puresky`)
3. `sodium_dusk.hdr` (`industrial_sunset_puresky`)
4. `moonlit_rain.hdr` (`moonlit_golf`)

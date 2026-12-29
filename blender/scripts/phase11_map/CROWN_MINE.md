# Crown Mine and Pine Line

The packed District A master is in `blender/masters/phase11_map/District_A_CrownMine.blend`. It opens at the A1 extractor camera. The master is a static Blender scene. The separate hind GLB retains its skin and four animation clips.

## Rebuild

Use Blender 4.3 with NumPy and Pillow, and hydrate Git LFS in a full checkout. From the repository root run

```sh
git lfs pull --include='blender/exports/**,blender/textures/**'
blender -b --python-exit-code 1 -P blender/scripts/phase11_map/build_districts_ab_map.py -- --district-a --build-only
blender -b blender/masters/phase11_map/District_A_CrownMine.blend --python-exit-code 1 -P blender/scripts/phase11_map/check_district_map.py
python blender/scripts/phase12_ab_assets/check_district_exports.py
```

Omit `--district-a` to rebuild both districts. Omit `--build-only` for Cycles renders. The close-up preset uses 1920 × 1080 and up to 96 adaptive samples. The optional `--review-seconds 360` limits each review frame. The saved master retains the full preset.

The map reads authored anchors, route widths and vehicle transforms from `districts_ab_layout.json`. Home offsets follow the Phase 11 layout. Story props use local staging coordinates in `buildings()`. The original audit and scorecard describe earlier iterations.

## Surface and asset budgets

Terrain uses fixed spatial levels of detail in 100 m tiles. Edges always sample at one metre. The seven mask attributes control eight scanned surface layers. Local geometry shapes the shoulders, tracks, ruts and drainage. Ambient occlusion or luminance supplies a bump approximation where height scans are unavailable. The native map generator and runtime collision data are unchanged.

Phase 12 uses core glTF JPEG and PNG images with a 1024 px maximum side and shared occlusion and metallic-roughness textures where available. Runtime GPU residency depends on the engine's decode and upload path. The export checker validates embedded image dimensions, ORM reuse, wheel grounding and the hind skin and animation tracks. Set `RG_SKIP_SHEETS=1` when rebuilding assets without rendering their studio sheets.

## Measured GLB budget

The 38 district, home, vehicle and wildlife GLBs occupy 295.85 MiB, down from 917.13 MiB at f05f9f8. At four bytes per texel, summing every embedded image independently gives 2575.46 MiB versus 3981.05 MiB. This estimate excludes mipmaps, streaming, deduplication and driver compression. The calculation is included in the export checker.

The packed Blender masters retain the authoring maps from the 1024 px pass. The final runtime GLBs cap dedicated ORM maps at 512 px, retaining the larger budget when a texture also drives colour or normals. The studio sheets show the geometry from the 1024 px pass.

# DEADZONE / Second Bell — Art Bible (Blender Production Standards)

## 1. Visual Identity & Mood
Grounded, damp, lived-in post-collapse limestone valley. Restrained industrial palette with subtle wear storytelling — never clean plastic, never neon sci-fi, never overly noisy grit.

- **Environment anchors:** Wet limestone (`#B8B1A1`), weathered slate (`#393F44`), damp asphalt (`#2D3032`), oxidized enamel green (`#3E6E5D`), faded plaster (`#D2C7B4`).
- **Safety / Wayfinding accents:** Rescue orange (`#E25B20`) reserved strictly for routes, rescue tags, and critical interaction hardware.
- **Weapons & Gear:** Parkarized gunmetal (`#262A2D`), blued steel (`#212832`), matte FDE polymer (`#6E5D46`), worn walnut (`#4D2F1D`), dark knurled rubber (`#151718`), brushed steel/titanium fasteners (`#7F8589`), brass cartridges (`#C29A48`).
- **Roughness first:** Material readability comes from physically plausible roughness contrast (oiled metal vs chalky dust vs damp sheen vs worn rubber) before adding albedo contrast.

## 2. Four Canonical Lighting Looks
Rendered via real **CC0 2K Poly Haven HDRIs** + **AgX Medium High Contrast** + subtle matched directional accent (no visible rectangular studio light cards):

| Look | HDRI Source | Mood |
| --- | --- | --- |
| `overcast` | `overcast_industrial_courtyard` (2K) | Neutral wet daylight, clear material evaluation |
| `cold_dawn` | `klippad_dawn_1` (2K) | Crisp blue ambient shadows, warm low sunrise rim |
| `sodium_dusk` | `modern_evening_street` (2K) | Amber sodium street glow against cool twilight fill |
| `moonlit_rain` | `courtyard_night` (2K) | High-contrast cool blue moon rim, wet clearcoat pop |
| `studio` | `brown_photostudio_02` (2K) | Neutral calibrated hero look-dev & turntables |

## 3. Scale, Transforms, Naming & Texel Density
- **Units:** Metric (`1.0 unit = 1.0 meter`). All objects have applied scale `(1.0, 1.0, 1.0)`.
- **Axes:** Forward `+Y`, Up `+Z` in Blender; exported to glTF 2.0 with `export_yup=True`.
- **Naming:** `<JOB>_<AssetName>_<Part>_LOD<N>` (e.g., `ART02_AR30_Receiver_LOD0`), sockets `<JOB>_<AssetName>_Socket_<Name>`, collision `UCX_<JOB>_<AssetName>`.
- **Texel Density:**
  - First-person weapons & arms: `10.24 px/cm` (4K/2K master maps)
  - World props / pickups: `5.12 px/cm`
  - Architecture / terrain tiling: `2.56–5.12 px/cm`

## 4. Standard Weapon & Arm Bone Names
- Arms: `CameraRoot`, `WeaponRoot`, `UpperArm_L/R`, `Forearm_L/R`, `Hand_L/R`, `Thumb1-2_L/R`, `Index/Middle/Ring/Pinky1-3_L/R`
- Firearms: `Root`, `Receiver`, `Bolt` (or `Slide`), `ChargingHandle`, `Magazine`, `MagazineSpare`, `Trigger`, `Selector`, `DustCover`, `Pump` (shotgun), `BowString`, `Arrow`, `BarrelBreak` (flare), `EjectPort`
- Sockets: `MuzzleSocket`, `EjectSocket`, `MagWellSocket`, `GripSocket`, `SupportGripSocket`, `OpticSocket`, `MuzzleAttachSocket`, `SlingFrontSocket`, `SlingRearSocket`, `ADSSocket`

## 5. PBR Texture & glTF 2.0 Export Contract
- **No procedural-only materials in final exports.** Every material must carry image textures (Base Color sRGB, Roughness linear, Metallic linear, Normal OpenGL linear, AO linear) embedded/packed so GLBs look correct in any engine.
- **Per-asset GLB isolation:** Export each weapon/rig in isolation with ONLY its own `Action` clips (`<ASSET>_*`). Zero cross-asset action leaks.
- **Runtime LODs:** `LOD0` (AAA desktop master), `LOD1` (~45–50%), `LOD2` (~20%), `LOD3` (~6–10% world proxy).

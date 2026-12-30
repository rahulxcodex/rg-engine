# Karst Valley • Free Roam — Controls, Settings & Save Guide

## Launch & Offline Use
Extract the entire `KarstValley` folder from the ZIP to any path (paths with spaces are supported). Keep all DLLs, `locales/`, and `resources/` beside `KarstValley.exe`, then double-click `KarstValley.exe`. No internet connection, Blender installation, or campaign save is required. The build is unsigned.

## Renderer Information
- **Default executable renderer:** Chromium / Electron v39.2.7 + Three.js 0.180.0 (WebGL2 linear-light PBR with ACES Filmic tone mapping, HDR procedural sky & PMREM environment, 8-layer PBR ground splatting, Phase 08 alpha-cutout wind foliage, animated Fresnel water, texel-snapped PCF soft shadows, and 60 Hz `rg.wasm` survival rules from `rg-modes`).
- **Native Rust/wgpu (`rg-render`):** Verified incrementally on Mesa Lavapipe Vulkan 1.3 with sRGB-correct mipmap generation and 8× anisotropic filtering (`engine/crates/demo` reference room 4/4 tests passing). Full Karst Valley native parity is not yet complete, so the Windows executable ships the verified WebGL2/Electron free-roam path.

## Controls
| Key / Input | Action |
|---|---|
| `WASD` | Move |
| `Mouse` | Look (click scene to capture cursor) |
| `Shift` | Sprint (consumes stamina) |
| `Space` | Jump |
| `F` | Toggle tactical LED flashlight |
| `Left Click` | Fire (when Peaceful mode is unchecked) |
| `R` | Reload |
| `1` / `2` | Switch between Rifle and Sidearm |
| `H` | Use medkit |
| `E` | Request supplies from a nearby survivor (within 4.5 m) |
| `F5` / `F9` | Quicksave / Quickload |
| `F11` | Toggle fullscreen |
| `Esc` | Pause / open settings menu |
| `Alt+F4` | Exit |

## Graphics Presets & Settings
| Preset | Resolution Scale | Shadow Map | Foliage Density | Effects / Weather FX | Anisotropy |
|---|---|---|---|---|---|
| Low | 80% | 1024 | 35% | Off | 2× |
| Medium | 100% | 2048 | 60% | Low | 4× |
| High (default) | 100% | 2048 | 85% | High | 8× |
| Ultra | 100% | 4096 | 100% | Ultra | 16× |

Additional options in **Display, weather & controls**: Time & Weather selector (`Midday Sun`, `Golden Sunset`, `Cold Dawn`, `Overcast`, `Moonlit Night`, `Valley Fog`, `Thunderstorm`), Field of View (`55–105`), Brightness (`70–150%`), Frame Cap (`Uncapped / 60 / 30`), Sun Shadows toggle, **Reduced flash (lightning)** accessibility option, Show FPS overlay, Peaceful mode toggle, Autosave toggle, and **Reset defaults**.

## Save Path & Compatibility
All free-roam saves and display settings use `localStorage` keys prefixed `karst.roam.v1.*` stored inside the Windows user's Electron profile directory:
```text
%APPDATA%\karst-valley-free-roam\
```
Five slots are supported: `Manual 1`, `Manual 2`, `Manual 3`, `Quick` (`F5`/`F9`), and `Auto` (every 60 s of active simulation and on exit when autosave is enabled). Saves are completely isolated from Second Bell story-mode saves. Back up `%APPDATA%\karst-valley-free-roam\` before clearing app data.

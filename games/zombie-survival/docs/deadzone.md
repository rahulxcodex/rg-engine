# Deadzone · Solo zombie survival

## Play

Open the standalone Deadzone.html build in Chrome with WebGL 2 enabled, or serve the contents of web/outbreak/dist on a static web host. The hosted version can load its files in parallel. The standalone file contains the models, textures, fonts, game code, WebAssembly and sound effects.

In **Loadout**, choose one of three road approaches, a rifle or shotgun and a finish. Each run starts with a sidearm and supplies. Look for an olive backpack beside your starting position. Enable Loot markers in Settings for colored rings and beacons. It doubles all supply limits. An orange weapon case gives access to both primaries. The sidearm has unlimited reserve ammunition. Primary weapons share a reserve.

Clear five waves, then follow the green radar marker to the helipad and hold it for five seconds. Alternatively, stay in the valley and fight more waves. The 12-second breaks are a good time to enter a clinic, reload and apply plates. Defeated infected drop supplies. Runners appear in wave two and armored brutes in wave three. The radar points north and shows the bearing of distant enemies at its edge.

| Action | Keyboard and mouse |
| --- | --- |
| Move, sprint, jump | WASD, Shift, Space |
| Look, fire, aim | Move mouse, left button, right button |
| Select rifle, shotgun, sidearm | 1, 2, 3 |
| Collect, reload | E, R |
| Heal, plate, energy boost | H, P, B |
| Frag, smoke, stun | G, Q, F |
| Pause or release mouse | Escape |

If mouse capture is unavailable, drag to look. On touch screens, play in landscape, move with the left stick, swipe to turn, and use the on-screen action and supply buttons. Best kill count and preferences persist in browser storage when available. There is no account, run save or multiplayer server.

## West Road review

Choose **Loadout → West road → AR-30**. Look down to the right and collect the pack. Travel north along the center line to the car on your left. Try a shot at its door and another at the road. Turn southeast to the clinic with the green sign. The north entrance is at (−41, 36), the medkit is at (−41, 41) and the south exit is at (−41, 46). Compare the sound inside and outside. Fire a round, reload and switch to the sidearm mid-reload. Switch back to verify the original ammo count. Use Q to throw smoke.

The lighting defaults to a fixed afternoon. Settings includes an optional daylight cycle, independent volume controls, threat captions, reduced dynamic range, reduced flashes, reduced motion and loot markers. See [the production review](deadzone-review.md) for the test limits and release gates.

## Build

Use the repository Rust toolchain, rustup, Node.js 22 or newer, npm and Python 3. From `games/zombie-survival/` run

```sh
rustup target add wasm32-unknown-unknown
cd web/outbreak
npm install --no-save --ignore-scripts
npm run portable
python3 -m http.server 3000 --directory dist
```

Visit [localhost](http://localhost:3000). The portable command also writes target/Deadzone.html under `games/zombie-survival/`. Use `npm run build` to build just the hosted version. Rebuild after changes. The original reference room at `engine/web/index.html` retains its separate WebGPU build.

## Verify

From `games/zombie-survival/` after building, run

```sh
cargo test --locked -p rg-modes
cargo clippy --locked -p rg-modes --all-targets -- -D warnings
npm test --prefix web/outbreak
python3 scripts/outbreak/smoke.py
```

The last command requires Python Playwright and Chromium on PATH. It starts a temporary local HTTP server and uses SwiftShader with Low graphics to check mouse and touch input, weapon changes, a kill, pickup, reload, smoke consumption, pause, resume and restart. The Rust tests simulate all five waves and evacuation, interrupted reloads, loot limits and death. A browser smoke test does not establish real-device frame rates.

## Implementation and scope

- The survival state machine lives in [rg-modes](../../../engine/crates/modes/src/survival.rs). A small [WebAssembly adapter](../../../engine/crates/modes/examples/outbreak.rs) exposes it to the browser. The 60 Hz loop advances waves, damage, reloads, inventory, stamina and the extraction clock. The client supplies positions, movement, collisions, hit detection, steering, audio and rendering.
- Karst Valley is one continuous 160 × 160 metre play area with enterable ground floors. A shared grid steers enemies around structures. Shots and thrown items use collision boxes. The jump is for vertical movement and aiming. Solid obstacles still block horizontal movement. The world is bounded and has no streaming or drivable vehicles.
- The browser uses Three.js WebGL 2 with ACES tone mapping, physically based materials, roughness variation, normal maps, environment reflections and filtered directional shadow maps. It uses the repository's adaptive resolution controller on Auto. Low sacrifices reflections, shadows, grass density and view distance. Auto chooses this path on detected software renderers. High favors image quality. The result is a stylized prototype with procedural character animation. Reflections come from an HDR environment and do not show moving enemies. There is no hardware ray tracing or native Android build.
- The engine's original reference room and wgpu renderer are unchanged. This mode uses its own browser presentation and a specialized movement and combat implementation. It does not wire every native engine crate into the browser.
- Geometry is concentrated on foreground assets. Each held weapon with hands has about 10,300–13,800 triangles. Each infected has 8,872 triangles plus 820 for brute armor. Up to 18 infected can be active. Static geometry is batched by sector and material. The finer model details, lighting and texture work serve different purposes. Increasing triangle counts alone would leave smooth materials and empty surfaces unchanged.

## Assets and design references

The repository originally provided a reference room, rendering test captures and equipment definitions. This mode adds its own playable scene, models and sounds. No commercial game files are required.

| Reference | Idea used here |
| --- | --- |
| [Valve's CS2 description](https://store.steampowered.com/app/730/CounterStrike_2/) | Smoke affects gameplay, equipment and visual finishes carry an identity. This game's smoke is a timed line-of-sight effect with blended particles. |
| [BGMI update notes](https://www.battlegroundsmobileindia.com/en/news/11408) | Separate wearable equipment, consumables and utility grenades. |
| [Modern Warfare III Zombies overview](https://www.callofduty.com/en/store/games/modernwarfare3) | A continuous PvE area with varied threats and a reason to explore. |
| [Three.js standard materials](https://threejs.org/docs/pages/MeshStandardMaterial.html) and [MDN WebGL performance guidance](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_best_practices) | Environment lighting, metallic and roughness maps, batching and adjustable pixel budgets. |

For the current rigged assets, also run `blender -b -P scripts/outbreak/models.py -- --production` and `blender -b -P scripts/outbreak/clinic.py`. The versioned exports are separate from the prototype models.

The [Blender generator](../scripts/outbreak/models.py) builds the three first-person weapon models, gloves and articulated enemy parts. Run `blender -b --factory-startup -P scripts/outbreak/models.py` from the repository root to regenerate GLBs. The checked-in exports were generated in Blender 4.3.2. Geometry for buildings, vegetation, vehicles, supplies and the rest of the environment is built by [world.js](../web/outbreak/world.js) and [game.js](../web/outbreak/game.js). The cover illustration is generated key art. The four recovered Sound effects and ten additional Sound recordings ship as Ogg Vorbis. The [asset inventory](../art/deadzone/inventory.json) lists their WAV masters and the sources of the shipped models and textures.

[Poly Haven CC0](https://polyhaven.com/license) materials and lighting are bundled locally. The sources are [Aerial Asphalt 01](https://polyhaven.com/a/aerial_asphalt_01), [Rocky Terrain 02](https://polyhaven.com/a/rocky_terrain_02), [Red Brick 03](https://polyhaven.com/a/red_brick_03), [Concrete Wall 007](https://polyhaven.com/a/concrete_wall_007), [Rusty Metal 02](https://polyhaven.com/a/rusty_metal_02), [Plastered Wall 02](https://polyhaven.com/a/plastered_wall_02) and [The Sky Is On Fire](https://polyhaven.com/a/the_sky_is_on_fire).

The build includes notices for Three.js, Lucide, Anton, Barlow Condensed and IBM Plex Mono. They are shipped in dist/licenses and embedded in the portable HTML.

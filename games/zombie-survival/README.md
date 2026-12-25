# Zombie Survival / Deadzone

[Games](../) · [RG Engine](../../engine/) · [Story design book](docs/second-bell/Second-Bell.pdf) · [Editable campaign](docs/second-bell/) · [Power and skill system](../../engine/docs/powers-and-skills.md)

## Play the existing game

Scavenge supplies, survive five waves and hold the helipad or stay for more. The [field manual](docs/deadzone.md) covers controls and tests. Start in **games/zombie-survival/** with Rust 1.100.1, rustup and Node.js 22 or newer.

```sh
rustup target add wasm32-unknown-unknown
npm install --prefix web/outbreak --no-save --ignore-scripts
npm test --prefix web/outbreak
npm run portable --prefix web/outbreak
```

Open `target/Deadzone.html` or serve `web/outbreak/dist/`. These are browser instructions. The existing npm lockfile omits Electron and electron-builder from the package manifest, so clean `npm ci` needs a separate lockfile repair. The browser workaround skips Electron's install scripts and does not prepare Windows packaging.

## How the game uses the engine

The [browser client](web/outbreak/) builds the [outbreak WebAssembly example](../../engine/crates/modes/examples/outbreak.rs) from the workspace. It calls the existing [rg-modes survival rules](../../engine/crates/modes/src/survival.rs) for the 60 Hz run. The client still owns the scene, movement, aiming, hit detection, steering and presentation. The two Rust files stay together as the existing engine example until a dedicated game host is introduced. No proposed campaign service is wired into that example.

## Plan the campaign

[Second Bell](docs/second-bell/) follows Lev Orra after a meteorite strikes Karst Valley. See the [fragment register](docs/second-bell/Fragments.csv), [forty missions](docs/second-bell/Critical-path.csv) and [Resonance chapter](docs/second-bell/10-Resonance.md). Story and survival use different profiles. The existing run remains the regression baseline.

## Continue producing art

Run existing `scripts/outbreak/` and `blender/` instructions from this directory. Older references to the repository root in those files now mean this working directory. The [art catalog](art/deadzone/inventory.json), [Blender studio](blender/) and [runtime exports](web/outbreak/assets/) keep their relative paths. Historical reports describe the revisions they cite. Follow the [asset review plan](../README.md#asset-ownership) when generation is finished.

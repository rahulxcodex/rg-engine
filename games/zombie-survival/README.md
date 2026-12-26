# Zombie Survival / Deadzone

[Games](../) · [RG Engine](../../engine/) · [Story design book](story-mode/plan/master/Second-Bell.pdf) · [Editable campaign](story-mode/plan/master/) · [Power and skill system](../../engine/docs/powers-and-skills.md)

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

## Try Second Bell

Build the [West Road prototype](story-mode/README.md) separately for the Atlas controls, training bench and clinic defense. Its progression and checkpoint stay independent of the survival game.

## Plan the campaign

The [Story Mode planning folder](story-mode/plan/) collects the master book, the map and three five-stage plans covering mode systems, main quests and side quests.

[Second Bell](story-mode/plan/master/) follows Lev Orra after a meteorite strikes Karst Valley. See the [fragment register](story-mode/plan/master/Fragments.csv), [forty missions](story-mode/plan/master/Critical-path.csv) and [Resonance chapter](story-mode/plan/master/10-Resonance.md). Story and survival use different profiles. The existing run remains the regression baseline.

## Continue producing art

Run existing `scripts/outbreak/` and `blender/` instructions from this directory. Older references to the repository root in those files now mean this working directory. The [art catalog](art/deadzone/inventory.json), [Blender studio](blender/) and [runtime exports](web/outbreak/assets/) keep their relative paths. Historical reports describe the revisions they cite. Follow the [asset review plan](../README.md#asset-ownership) when generation is finished.

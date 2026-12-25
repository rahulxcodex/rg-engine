# RG Engine release review

Reviewed from `c015301ccbc382c65a41edfd0a8af363fe8a887d`. The playable deliverable is the reference room. The workspace has substantial tested libraries, but it does not yet meet the production gates in [chapter 18](logic/18-validation.md). A creator cannot yet ship all four launch profiles through one host. Do not distribute it as a complete Android, multiplayer or campaign engine.

## Release risks in priority order

1. **Runtime integration.** `Room::tick` moves fixtures and the actor, updates sensors, dispatches the checkpoint script and records history. It has no general phase scheduler connecting equipment, effects, campaign, scoring and per-recipient replication. A checkpoint flag is insufficient to resume a game. First prove the key expenditure and restore trace in 00.5 with a live host.
2. **Platform delivery.** Desktop and browser input bypass the full command mapper. The demo has no output stream attached to the mixer. ARM64 library compilation leaves the Android entry point, packaging, lifecycle, touch, storage and thermal checks open. The repository has no APK project.
3. **Match integrity.** Transport and durable results remain open. Watchdog uses authored graph metadata. Its reference layouts fail publication after removing one socket. The new 24,300-case rule test injects sight and weapon paths. It cannot establish physical reachability, balance or equivalence across real clients. Require a surviving path after each blocker change and strict per-recipient captures before release.
4. **Creator and performance evidence.** Complete offline authoring and recovery on a phone, target-device frame and audio captures and the independent creator pilot are outstanding. Software rendering is useful for correctness only.

## Changes and evidence

- Desktop and web share a bounded press queue. The replay clock now handles fractional periods at the four-tick catch-up boundary. The bot routes from its nearest waypoint. Web touch ownership clears on cancellation and focus loss. Keyboard shortcuts expose quality, smoke and optics during pointer capture.
- The room caches static scenery and shows moving clearance lights when the door is between stops. Clear frames skip smoke reconstruction. Invalid depth cannot hide geometry, and odd-sized mipmaps include the final row and column. Normal maps still renormalize after filtering.
- Resource retirement now respects the greatest pending GPU fence across claimants. Eviction removes stale entries from the ordering index. A device generation change starts a fresh fence timeline. Frame arenas reject writes while pinned. The audio bridge rejects impossible stereo scratch lengths.
- The animation solver reports full extension within tolerance. Failed role autofill leaves previous choices intact. Wave scheduling avoids overflow. Invalid sight samples cannot grant direct hits. Sequenced private ballots reject stale and late requests.
- Replay comparison rejects pairs of empty or non-increasing traces. Invalid processor timings and unusable cohort samples cannot establish a pass. The existing four cross-crate exercises are supplemented by the [Watchdog rule matrix](../crates/validation/tests/watchdog_matrix.rs).

### Executed checks

On Debian 13 x86-64, Rust 1.100.1, two CPU cores of quota and 8 GiB of RAM, the locked default suite passed 208 tests. The all-feature suite passed 213 tests. Neither reported a failure. Both skip the same illustrative input mapping doctest in rg-input. The totals overlap. The extra all-feature coverage includes four software Vulkan image comparisons at 320 × 180 and a clearance-light regression. Reference images and tolerances are unchanged.

| Platform | Evidence | Scope |
|---|---|---|
| Linux | Both 360-tick replays crossed the checkpoint with identical final results at 30, 60 and 120 fps. The player route also matched at 15, 59 and 144 fps. | Same build and fixed input. |
| Vulkan | Mesa llvmpipe with LLVM 19.1.7 rendered the X11 desktop room under Xvfb and seven offscreen scenarios. | CPU software rendering. Image comparisons use the existing tolerances. |
| Chromium 156 | WebAssembly and SwiftShader. Keyboard controls reached the checkpoint with smoke, low quality and the optic enabled. Emulated touch exercised joystick cancellation and jump. Both checked nonblank pixels before and after resize. | Readback presentation. Physical touch and direct hardware presentation remain open. |
| Android ARM64 | All 18 library targets compiled through cargo check. | No linking, APK, native runtime or mobile performance evidence. |
| Windows x86-64 GNU | Workspace all-feature cargo check passed. | No executable or DX12 runtime test. |

Web consumers must regenerate the bindings and use the matching room.js. WebRoom.take_pixels now receives the expected width and height so a frame from before rotation cannot be read with the wrong stride. Automatic SwiftShader readback adds a CPU copy. Hardware adapters default to direct presentation.

The [timing example](../crates/demo/examples/tick_budget.rs) uses one warm-up route and ten measured routes of 360 ticks each. It times only Room::tick and requires the checkpoint on every run. It excludes startup and rendering and does not establish the eight-seat host budget.

Three optimized runs per condition with optional rigid-body dynamics off gave these wall-clock measurements. Each condition covers 10,800 ticks. The values are ranges of per-run nearest-rank results. Repeating the measurements after the door-stop change supersedes the earlier exploratory run.

| Condition | p95 | p99 | Slowest tick | Ticks above 16.67 ms |
|---|---|---|---|---|
| During concurrent compilation | 0.047–0.092 ms | 0.566–1.055 ms | 37.018 ms | 6 |
| After compilation | 0.029–0.049 ms | 0.147–0.250 ms | 2.975 ms | 0 |

The open-room and device-restore captures matched byte for byte at 960 × 540. None of the seven captures reported dropped lights or cluster overflow. Formatting, JavaScript syntax and strict workspace Clippy passed. Cargo reports an existing unused workspace authors field.

### Delivery gates

None of A through G has its full integrated proof. A requires a native phone editor and relay join. B requires paired live clients. C requires an eight-seat reconnect and saved story. D requires phone export. E requires thermal, hardware and audio captures. F still requires impaired network and physical placement scenarios. G requires an independent creator. Keep these open even when the workspace tests are green.

## Plan checklist

Each numbered item below corresponds to one heading in the [logic plan](logic/README.md). The middle column identifies the implementation found, with paths relative to `crates/`. The last column identifies the limit of that evidence or the next acceptance test. These are source and test findings. No row certifies a complete chapter. The cross-crate fixtures live in [validation/tests](../crates/validation/tests/).

| Plan | Implementation found | Remaining acceptance work |
|---|---|---|
| [00](logic/00-world.md) | **00.1** infra/platform module resolution and core launch kinds. **00.2** core handles, action and event IDs. **00.3** core phase order and demo room tick. **00.4** stream seeds, digests and replays. **00.5** sensor and scripted checkpoint. | Launch all profiles with omitted modules, compare every committed tick and restore the edited doorway including the consumed key. |
| [01](logic/01-rendering.md) | **01.1** render/camera projection and rays. **01.2** scene culling, LOD and conservative depth helpers. **01.3** gpu and lighting passes. **01.4** HUD quads and clipping. **01.5** surface and readback recovery. | Profile hardware, integrate occlusion with camera cuts, check text shaping and UI scale, compare native and browser presentation after device loss. |
| [02](logic/02-physics.md) | **02.1** physics/query_scene filters, sweeps and history. **02.2** character motor and support. **02.3** dynamics, sensors and cloth. **02.4** motion and plan vector tests. | Repeat long contact and moving-platform sequences on ARM and x86. Verify eight actors under load. |
| [03](logic/03-audio.md) | **03.1** audio/occurrence cue identity. **03.2** hearing portal paths and restricted cues. **03.3** mixer, DSP and offline rendering. **03.4** engine generations and pull bridge. | Attach native and browser outputs and measure headset swaps, latency, underruns and subtitle alignment. The bot uses a region-only stimulus. |
| [04](logic/04-input.md) | **04.1** input/adapter, device and touch. **04.2** bindings and mapper. **04.3** wire, receiver and replay. **04.4** acceptance vectors plus demo press bursts. | Route live devices through the mapper. Exercise hardware gyro, remapping, controller removal and context changes during a hold. |
| [05](logic/05-animation.md) | **05.1** animation/rig joints, palettes and sockets. **05.2** pose sampling and blending. **05.3** IK, foot locks and layers. **05.4** markers and root motion. | Display a skinned character and verify observer and local action timing, restored markers and moving supports. |
| [06](logic/06-scenes.md) | **06.1** tools/project prefab upgrade. **06.2** world/scene staging and epoch replacement. **06.3** TransformTree dirty updates. **06.4** retirement and asset claims. | Exercise nested prefab override conflicts and transactional cell transfer with references in flight. |
| [07](logic/07-scripting.md) | **07.1** tools/validators graph checks. **07.2** world/script dispatch. **07.3** Wait and owner validity. **07.4** checkpoint flag request. | The runtime node set is SetFlag, IfEnabled, Wait and End. Add transactional inventory and competing interaction resolution. |
| [08](logic/08-ai.md) | **08.1** world/ai perception memory. **08.2** guard, utility and behavior nodes. **08.3** portal search and funnel. **08.4** velocity solver and demo routing from nearest waypoint. | Verify mesh baking, dynamic route repair and sustained crowds in geometry beyond the two-waypoint demo. |
| [09](logic/09-multiplayer.md) | **09.1** net/session party assignment. **09.2** ticket and baseline assembly. **09.3** input receiver and recipient replication. **09.4** prediction, timing and rewind. **09.5** generation-bound reconnect. | Run authenticated clients through direct and relayed transport, connection replacement, impaired delivery and idempotent durable results. |
| [10](logic/10-assets.md) | **10.1** assets/graph and build keys. **10.2** importers and mip generation. **10.3** loader claims, budget and fencing. **10.4** pack and upgrade staging. | Validate production codecs, signed manifests, actual device uploads and interrupted publishing. Parsing a container does not prove full decoding. |
| [11](logic/11-tools.md) | **11.1** tools/gesture and transaction. **11.2** editor diagnostics. **11.3** preview, journal and recovery tests. **11.4** export and validators. | Complete interactive shells, kill during offline autosave and transfer a real phone project to desktop without ID or hash changes. |
| [12](logic/12-infrastructure.md) | **12.1** infra/platform negotiation and startup guard. **12.2** time and core clocks. **12.3** jobs and fenced memory. **12.4** events, logging and VFS. **12.5** lifecycle and teardown. | Test OS suspension during writes, recovery after device loss and service shutdown under contention. |
| [13](logic/13-story.md) | **13.1** mission prerequisites and availability. **13.2** campaign phase-5 facts and grants. **13.3** dialogue fallback and sequence skip. **13.4** coop votes. **13.5** checkpoint codecs, migration and commit. **13.6** pause and participation logic. | Prove all campaign endings reachable, restore actual world state, rejoin mid-vote and fail a shared save without altering solo slots. |
| [14](logic/14-equipment.md) | **14.1** equipment/catalog and instance state. **14.2** cadence, reload and charge. **14.3** attack sampling and query fixtures. **14.4** melee hit tracking and projectile steps. **14.5** catalog validation. | Integrate attachment transactions, muzzle obstruction, recoil, continuous sweeps and resulting damage for a playable catalog. |
| [15](logic/15-effects.md) | **15.1** effects/batch and assists. **15.2** status stacking and attributes. **15.3** ability helpers. **15.4** shared obscuration. **15.5** roster reservation and atomic autofill. | Drive ability costs, interruptions, cleanup and assists across an entire match. |
| [16](logic/16-modes.md) | **16.1** modes phase types. **16.2** spawn scoring and respawn queue. **16.3** Deathmatch reduction. **16.4** Relay Rack progression. **16.5** local reset helpers. | Connect phase transitions to a host. Run consecutive rounds and check stale work cannot cross a life or round boundary. |
| [17](logic/17-watchdog.md) | **17.1** tools static flow and fixture checks. **17.2** private votes and deadline-aware cast_ballot. **17.3** knowledge tracker and disclosure oracle. **17.4** direct damage predicate and round outcomes. | Use the sequenced API on network ingress. Revalidate both locks together. Run real capsule sweeps, blocked shots and paired observations for all consumers. |
| [18](logic/18-validation.md) | **18.1** validation/harness comparability and impairment profiles. **18.2** gates percentile and memory checks. **18.3** gate records. **18.4** cohort decisions and rollback drill. | Supply measured hardware and transport samples and a complete criterion list. A registry can only evaluate checks entered into it. |

## Free reproduction

Use the pinned Rust toolchain and lockfile. On Linux, install your distribution's Vulkan loader and Mesa Vulkan driver for software image checks. Keep the checked-in image baselines unchanged. Run from the `engine/` directory.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo run --locked -p rg-demo --bin rg-headless
cargo run --locked --release -p rg-demo --example tick_budget
rustup target add wasm32-unknown-unknown aarch64-linux-android x86_64-pc-windows-gnu
cargo check --locked --workspace --lib --target aarch64-linux-android
cargo check --locked --workspace --all-features --target x86_64-pc-windows-gnu
cargo build --locked -p rg-demo --features graphics --lib --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir web/pkg target/wasm32-unknown-unknown/debug/rg_demo.wasm
python3 scripts/browser_smoke.py
```

Use wasm-bindgen-cli 0.2.130 and Python Playwright with Chromium. The script serves only the web directory on loopback. It saves screenshots under target. Use `?readback=1` to force CPU presentation or `?readback=0` to diagnose direct presentation. Both use WebGPU.

### Physical GPU and Android

On an existing Vulkan PC, use the native driver with no software override. Record the adapter reported by the capture command. A CPU adapter such as llvmpipe is a software test. Compare the open and restored captures and run the interactive room. Use free RenderDoc for frame inspection. For timings, measure outside the capture tool.

```sh
cargo run --locked --release -p rg-demo --features graphics --bin rg-capture -- open.ppm open
cargo run --locked --release -p rg-demo --features graphics --bin rg-capture -- restored.ppm restore
cargo run --locked --release -p rg-demo --features desktop,dynamics --bin rg-desktop
```

For Android browser testing, build web/pkg above, enable USB debugging on your own phone, authorize the computer and use free Android SDK Platform Tools. Serve locally and open http://localhost:8080 in WebGPU-capable Chrome on the phone.

```sh
adb reverse tcp:8080 tcp:8080
python3 -m http.server 8080 --bind 127.0.0.1 --directory web
```

Enter the room, move while looking, jump, open the door, cross the checkpoint, switch optics and quality, rotate and background the tab. Check that movement stops on interruption. Repeat after 20 minutes. Use Chrome DevTools and Perfetto to record frame timings and thermal changes. The plan requires two GPU families and separate 4 GB and 8 GB profiles. This tests the web host only. A native Android test requires an application host and package first.

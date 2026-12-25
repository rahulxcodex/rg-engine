# 10 · Resource and asset management

[Systems index](README.md) · [Scenes](06-scenes.md) · [Build tools](11-tools.md) · [Algorithms and checks](../logic/10-assets.md)

An asset is a versioned piece of project content. A resource is a loaded representation such as a GPU texture or a decoded audio buffer. Several objects can share one resource. A renamed file keeps its asset identity. A new revision receives a new content hash.

## Import contracts

| Source | Prepared representation | Validation and recovery |
|---|---|---|
| 3D models | Converted glTF meshes, bounds, detail levels, skin weights, collision and sockets | Check units, coordinate orientation, normals, geometry and required sockets. Missing collision blocks entry. |
| Textures | Mip chains and KTX2 variants selected for supported device formats | Validate color space, dimensions and decoded size. Lower optional mip detail under pressure. |
| Audio files | Short decoded effects, streamed music, localized voice banks and cue metadata | Verify language fallback, loop points, peak level and duration. A missing optional line keeps captions available. |
| Animation | Resampled curves, joint mappings, morph weights and event markers | Check rig compatibility and critical timing. Reject incompatible required clips. |
| Fonts | Licensed typefaces, fallback chains, shaping data and cached glyph atlases | Test missing glyphs, text direction, line breaks and expansion at large UI sizes. |
| Materials | Typed parameters, texture bindings and render state | Apply declared defaults for optional inputs. Flag incompatible shader parameters. |
| Shaders | Validated shader variants and per-profile pipeline descriptions | Check device limits and required features. A failed optional effect can use a tested fallback. |
| Scripts | Versioned graph definitions, capabilities, entry points and dependencies | Reject invalid types, missing nodes and unsupported operations. Pin rule versions for each session. |
| Scenes and stories | Prefabs, links, navigation tiles, dialogue, localization and objective graphs | Resolve persistent IDs and verify reachable exits, checkpoint targets and content permissions. |

## Loading and unloading

1. **Resolve.** A project names an asset by stable ID. The active manifest selects a revision, locale and platform variant. Discover dependencies and reject hard reference cycles. A soft link may resolve later without retaining an entire scene.
2. **Reserve.** Estimate decoded CPU memory, staging space and GPU memory before reading. Share one in-flight request among callers of the same variant. Cancel underlying work only when the last interested caller leaves.
3. **Fetch and prepare.** Prefer verified local or cached content. Check integrity and size limits before use. Decode on a worker or in bounded slices. The render or audio owner performs its device-specific handoff.
4. **Publish.** Replace a temporary handle only when required dependencies are ready. Check the requesting scene's generation before attachment. A canceled room cannot receive a late upload intended for its previous instance.
5. **Release.** Drop ownership when a scene, voice or preview closes. Retire memory after readers, GPU submissions and audio callbacks finish. Keep eligible unused resources in a bounded cache and evict the least recently used unpinned entries first.

## Streaming policy

**Story transition.** Approaching a gate starts loading the next area's collision, navigation, scripts, required sound and low-detail visuals. Defer optional detail and alternate voices. Keep the current area active until the next is safe to enter. If the two areas exceed the budget, checkpoint first and use a loading transition with a recovery route.

**Multiplayer.** Load gameplay and minimum visibility assets before admission. Keep them pinned during the match. A quality upgrade may replace a texture but cannot alter collision. A private objective must never trigger a distinctive on-demand file request that gives away its position. Preload candidate visuals uniformly.

**Offline and browser use.** Mark installed campaign chapters explicitly. Warn before starting content that needs a download. Keep saves separate from replaceable cache entries. Detect quota failures and missing browser data, then request restoration or redownload where available.

## Worked example and checks

Two rooms reference one door model. Loading both should allocate one shared mesh per compatible variant. Leaving the first room releases only its claim. Leaving the second makes the mesh eligible for eviction after the last frame. Refresh an unrelated voice file and confirm the mesh is still cached. Repeat under memory pressure, simulated corruption, lost GPU access and a canceled scene transition. Track peak residency, decode latency, cache hits and leaked references.

# 10 · Import, streaming and content upgrades

[Logic index](README.md) · [System brief](../systems/10-assets.md) · [Build tools](11-tools.md) · [Release checks](18-validation.md)

**Owners** — the importer assigns stable asset IDs and records provenance. The cooker owns derived revisions and pack layout. The runtime manager owns reservations, handles and residency. Only the device owner can publish or retire a device resource.

## 10.1 Discover and rebuild only affected content

Start from the selected profile, entry scenes, dynamic catalogs explicitly allowed by the rules, language fallbacks and minimum quality. Mark reachable required dependencies. A soft reference needs an unavailable path and does not keep an entire area resident. Diagnose hard cycles with the dependency chain. Keep a reverse dependency index for incremental updates.

In stable topological order compute a build key from source bytes, importer and schema versions, normalized settings, dependency revisions and relevant target options. Reuse verified outputs with identical keys. Rename preserves the logical ID. A source edit invalidates dependents only when their relevant input revision changes. Separate gameplay collision, rules, rig proxies and timings from cosmetic revisions. Re-cook an unchanged project twice and compare ordered gameplay hashes across targets.

## 10.2 Convert and validate

| Source | Preparation algorithm | Reject or recover |
|---|---|---|
| glTF 2.0 model | Convert axes and units once, repair winding after reflection, generate tangent basis and bounds. Use quadric-error edge collapse with protected seams and cover silhouettes. Bake independent collision proxies. | Reject degenerate required geometry, missing sockets or changed minimum sightlines. |
| Texture | Generate filtered mip chains in linear light. Renormalize normal maps, preserve cutout coverage and pack typed masks. Produce KTX2 variants for BC, ASTC, ETC2 or supported web transcodes. | Check dimensions, color space and full decoded residency including mips. Choose a tested lower variant or fail. |
| WAV and localized speech | Validate channels and loop range, resample with a band-limited filter, measure peak, partition short effects and seekable streams. | Follow locale fallback. Retain text for optional missing voice. |
| Rig and animation | Apply [rig checks](05-animation.md), sample curves, reduce keys only within position and angular error tolerance, preserve exact gameplay markers. | Fail incompatible required rig, grip or action timing. |
| Fonts | Verify license and fallback coverage. Segment by script and direction, shape glyph clusters, wrap at legal breaks and cache atlas entries by face, size and glyph. | Test combining marks, right-to-left ordering, missing characters and large text. Never split a grapheme to fit. |
| Materials and shaders | Type-check node graphs, resolve neutral defaults, enumerate only reachable feature variants, validate WGSL through Naga and compare bindings with target limits. | Substitute only approved optional passes. Report failed material, variant and target. |
| Scripts, scenes and stories | Resolve IDs, rights, capabilities, graph and save versions, navigation, lighting probes, lightmaps and portal data. | Reject invalid entry, broken migrations, excessive graph work or unreachable required routes. |

Partition by shared gameplay, map, language, audio and quality. Deduplicate identical bytes by content hash. Record sorted pack membership, compressed and decoded bounds, provenance, notices, compatible runtime and verification data in the signed release manifest. A server-only export strips presentation while preserving sensing metadata. Preload private candidates uniformly so a later fetch cannot identify a selection.

## 10.3 Load one resource

1. Resolve the active immutable manifest to asset ID, revision, locale, device variant and device generation. Coalesce equal in-flight keys. Each claimant has a cancelable reference. One canceled room releases its claim only.
2. Walk required dependencies first. Reserve peak overlap of compressed input, decoded CPU data, staging and GPU residency against separate pools. Prefer required collision, scripts, navigation, critical cues and minimum visuals before optional detail. Postpone lower priorities under pressure.
3. Read verified local or cached bytes, otherwise fetch permitted packs. Enforce bounds on paths, depth, count, decoded size and expansion. Validate expected hash and length. Evict a corrupt cache entry and retry from a trusted source within the request budget.
4. Decode on a worker or in bounded slices. The render or audio owner completes upload. Confirm all required dependencies, claimant generation and current manifest before publication. An editor may use marked temporary art. A missing mandatory asset blocks play with its dependency path.
5. Drop claims on scene, voice or preview retirement. Cancel pending work after the last claim. Fence submitted work until readers finish. Evict unpinned, unused resources by least recent access with deterministic ID ties. Never evict required match assets to admit a higher mip.

**Example** — with 20 MiB available, an 8 MiB input, 12 MiB decode and 6 MiB simultaneous upload need 26 MiB. Evict 6 MiB of eligible cache, serialize the stages to reduce overlap, select a smaller approved variant or defer. Two rooms sharing one mesh reserve its shared data once.

## 10.4 Activate an upgrade

Check runtime capabilities, editable schema, network and simulation compatibility, and exact content manifest independently. A new map or definition using known actions can be recooked. A new simulation primitive requires an engine and editor release. Migrate editable projects and saves on copies. Never activate an incompatible remote behavior through a content update.

Stage immutable packs before switching the active manifest. Verify signatures, hashes, target compatibility and available space. Pin current and previous good releases. On Android resume or discard partial staging after restart. On web validate cache presence and keep service worker versions isolated across active sessions. Mark offline chapters installed only when their required closure is available. Preserve saves outside replaceable caches.

Activate between sessions only after [release checks](18-validation.md). If validation or startup fails, restore the compatible manifest and host pool. A failed fallback must name the missing version. Test interrupted unpacking, quota exhaustion, optional voice changes, device loss, last-claim cancellation and two rooms unloading in opposite orders.

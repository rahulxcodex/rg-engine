# 18 · Integration checks, budgets and delivery

[Logic index](README.md) · [Blueprint §§9 and 19–24](../RG-Engine.md) · [Expanded gates](../systems/README.md)

**Status** — future acceptance criteria. This document reports no measurements. Keep one small, repeatable example per capability and require both the expected outcome and a deliberate failure. Test a system in isolation first and then repeat at its handoff to the next owner.

## 18.1 Record comparable runs

Freeze the build ID, target, driver, tool versions, module list, manifest, settings, scenario, input recording and random seeds. Start from a named checkpoint. Record accepted commands, corrections, simulation and presentation IDs, owner digests and final facts. Reuse the same inputs at 30, 60 and 120 render fps and headlessly. Compare discrete events first, then continuous errors using the profile's tolerances. Persist the first mismatched tick, inputs, relevant phase outputs and revision. Scrub private facts from client-facing reports.

| Exercise | Change one condition | Required observation |
|---|---|---|
| [Doorway](00-world.md) | Add a moving lift, a blocked stair or a low ceiling | Correct capsule travel, no passive step, one unlock, deterministic replay on the same build |
| [Presentation](01-rendering.md) | Change resolution, GPU, audio route or language during aim and dialogue | Same center ray, first visible frame, minimum smoke, current voice and subtitle. No repeated cue. |
| [Offline story](13-story.md) | Remove network, role and FPS packages, branch twice, skip, save and restore | Reach the intended merge and ending, one grant per slot, no login |
| [Online only](09-multiplayer.md) | Disable campaign, join eight clients, disconnect one and retry a result | No campaign dependency, one authoritative result and no duplicate action |
| [Shared story](13-story.md) | Rejoin during a tied vote, add an observer, fail a write, retry under a new epoch | One branch, one current lease, recoverable confirmed save, untouched solo slots |
| [FPS catalog](14-equipment.md) | Exercise 24 records, melee and throws, then add record 25 and load 100 | Distinct actions, conserved inventory, stable timing and no fixed catalog ceiling |
| [Effects and modes](15-effects.md) | Reverse lethal fact arrival, overlap channels and replace inventory on death | Identical scoring, progression, cooldowns, ownership and cleanup |
| [Secret objective](17-watchdog.md) | Move a hidden socket between paired runs and compare recipient outputs | Zero unauthorized differences. For three six-by-six layouts, 24,300 placement and lineup cases before additional blocker tests. |
| [Phone authoring](11-tools.md) | Disable networking, kill during autosave, undo, export and open on desktop | Stable object IDs and rules, identical gameplay hash and working local preview |
| [Packages](10-assets.md) | Corrupt a pack, fill storage, evict browser data, interrupt activation or mix protocol versions | Block unsafe admission. Restore the last compatible release or explain what is missing. |

For transport trials use 20, 80 and 150 ms round trips. At each point run clean, then inject 2% loss, 20 ms jitter, reordering, duplicates and a disconnect. Exercise direct and relayed paths, Android network handoff, a sleeping browser tab, missing baseline and expired seat. Measure correction distance, queue age, acknowledged bytes, stale holds, resynchronization time and relay share. Never accept an old connection after replacement. A recoverable failure must explain how to rejoin.

## 18.2 Decide whether a profile fits

Repeat a cold load and a recorded route with a doorway, outdoor lane, eight actors, effects, zoom and simultaneous objective attacks. Separate loading from active frame statistics. Run the phone sequence again after 20 minutes. Report the fastest and slowest supported hardware separately. For nearest-rank percentiles sort samples, multiply sample count by the requested fraction, round up and select that one-based rank.

| Provisional profile | Cadence and internal resolution | Working set | Texture pool |
|---|---|---|---|
| Android baseline, 4 GB | 30 fps at 720p | 650 MiB | 200 MiB |
| Android performance, 8 GB | 60 fps at dynamic 900p | 1,000 MiB | 360 MiB |
| Integrated desktop web | 60 fps at 720p, tested 30 fallback | 512 MiB | 160 MiB |
| PC high, 6 GB GPU | 60 fps at 1080p, 120 stretch | 2.5 GiB | 1.25 GiB |
| Linux host, eight seats | 60 ticks per second | 256 MiB per match | None |

Require p95 frame duration within one target interval and p99 within 1.5 intervals. At 60 fps that is about 16.67 and 25 ms. Start with overlapping CPU and GPU targets of 6 and 13 ms. Measure stalls, allocations, upload peaks, audio underruns and temperature. Report browser overhead separately from tracked engine and estimated GPU residency. Start with an 8 MiB compressed web entry and 25 MiB total first room. At 20 Mbit/s the latter takes about 10.5 seconds in transfer alone.

Under sustained overload reduce optional effects, shadow range, rendering scale and optional texture residency in that order. Retest after each change and restore quality gradually with hysteresis. Never change hit geometry, disclosure or simulation rate. If minimum settings miss budget, flag the profile. On the host target p99 simulation under 8 ms and record every missed 16.67 ms deadline. Stop new allocation before sacrificing match integrity.

## 18.3 Gate the work

| Gate | Smallest integrated proof | Hold expansion when |
|---|---|---|
| A · Platform | Edit a wall offline on Android, restart and cook one room. Join from phone, web and PC directly and by relay. Test sound, input, cover and an exposed single shot. | A target cannot restore, colliders differ, a shot crosses cover or the low tier misses its budget. |
| B · Foundation | Replay [the same door](00-world.md) with two clients, one local world and a display-free host. | Commands, grants or authoritative motion diverge. |
| C · First loops | Complete eight-seat Deathmatch with three weapon behaviors and reconnect. Separately finish a bot encounter and save a story choice. | One profile silently relies on features of the other. |
| D · Authoring | Export the phone project, test both story branches, all modes, role picks and private placement. | The project needs manual file repair or discloses private information. |
| E · Quality | Measure a lit room with layered animation, sound, captions and thermal load. | Quality changes gameplay or a required budget fails. |
| F · Resilience | Exercise the full catalog and map matrix, impaired networking, co-op recovery, save migrations and rollback. | Any double grant, incompatible admission or loss of a confirmed slot occurs. |
| G · Pilot | An independent creator exports story and multiplayer projects from one release, updates compatible content and restores the previous version. | The creator must change the engine or cannot recover safely. |

On each future change run affected builds, schema checks, movement, combat where enabled, replay and headless rules. Nightly add browser sessions, packet impairment and bot matches. For release use physical Android devices across two GPU families, target browsers, Windows and Linux, human playtests and rollback drills. Archive evidence by gate and distinguish unrun, failed and passed checks.

## 18.4 Operate and roll back

Estimate active matches by region from occupied sessions and measured seat utilization. Divide by measured sustainable matches per host, round up and reserve spare capacity. Budget compute, relay traffic, storage and content egress separately. Eight clients at 25 KiB/s down each use about 703 MiB of server payload per match-hour before transport overhead. Measure actual overhead and relayed share.

Publish verified immutable packs before routing new sessions. Admit a small cohort, comparing join failure, disconnects, crashes, frame time, tick deadlines, corrections, completion rate and unacknowledged results against the previous release on matched devices. Set sample size and acceptable regression bounds before rollout. Stop immediately on a secrecy, integrity or save failure. Pause expansion on an inconclusive comparison.

On rollback stop new admissions to the affected version, restore the compatible manifest and host pool, retain prior packs, drain pinned sessions safely and reconcile durable results. Keep a fallback playlist for slow store rollbacks. Verify a fresh join, an old save and the previous project revision before resuming rollout.

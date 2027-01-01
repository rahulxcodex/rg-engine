# Second Bell • Story Mode production plans

Lev Orra recorded the false all-clear. Now he must trace how 24 workers disappeared from a passenger list and decide who can leave Karst Valley. The campaign targets 40 hours on Standard. The 24 optional jobs add 14 hours, including both optional hunts.

These are design and production documents. They contain spoilers through the three departures. The [playable game](../../README.md) currently supports Survival and Endless.

Read the [campaign audit and completion brief](Second-Bell-Completion.md) and [field inventory](Second-Bell-Field-Inventory.md) for implementation status, remaining work and acceptance tests.

## Choose a plan

| Plan | Editable edition | PDF | Use it for |
|---|---|---|---|
| Master story | [Chapters and registers](master/README.md) | [80 pages](master/Second-Bell.pdf) | Story truth, characters, world rules, tuning and endings |
| Story Mode | [Five stages](story-mode.md) | [9 pages](story-mode.pdf) | Profiles, modes, world state, progression, save recovery and release criteria |
| Main quests | [Five stages](main-quests.md) | [26 pages](main-quests.pdf) | M01–M40, all 160 timed beats, scene setup, decisions, recoveries and replay tests |
| Side quests | [Five stages](side-quests.md) | [19 pages](side-quests.pdf) | S01–S24, both choices, effects if skipped, late jobs, hunts and certificates |
| Karst Valley | [Five phases](map/Karst-Valley-Map-Plan.md) | [30 pages](map/Karst-Valley-Map-Plan.pdf) | District maps, buildings, streaming, art gaps and route timing |

Use the [production tracker](map/Karst-Valley-Tracker.xlsx) for assigned work, asset gaps, mission visits, route checks, homes and test evidence. Its Work tab counts packages by first delivery. A package can continue into later stages.

## Story audio

Use the [Gemini recording plan](audio/README.md) for timed prompts, voice direction, branch placement and the take sheet. Review the [20 edited cues and source boundaries](../assets/audio/README.md) before approving playback.

## Build the five stages together

Each row pairs one eight-hour act with its map delivery. The side column lists first availability. A job may pay off several stages after it opens.

| Stage | Story Mode | Main route | New optional jobs | Map and handoff |
|---|---|---|---|---|
| 1 | [Profiles, input and persistence](story-mode.md#stage-1) | [M01–08](main-quests.md#stage-1) | [S01–06](side-quests.md#stage-1) · 210 min | I, J, K. Establish the two taps, follow the PA and open freight travel. |
| 2 | [Water, calls and witnesses](story-mode.md#stage-2) | [M09–16](main-quests.md#stage-2) | [S07–14](side-quests.md#stage-2) · 280 min | L, H, G, F. Prove the transfer was false. Save the hearing outcome. |
| 3 | [Workers, skills and spill](story-mode.md#stage-3) | [M17–24](main-quests.md#stage-3) | [S15–22](side-quests.md#stage-3) · 280 min | E, A, B, C. Move the workers to shelter. Recover Lev’s complete recording. |
| 4 | [Escorts and trial train](story-mode.md#stage-4) | [M25–32](main-quests.md#stage-4) | [S23–24](side-quests.md#stage-4) · 70 min | D and the city return. Check both lists and show the physical limit of 48 seats. |
| 5 | [Commitment and replay](story-mode.md#stage-5) | [M33–40](main-quests.md#stage-5) | [Settle all outstanding work](side-quests.md#stage-5) | Revisit the valley. Protect the M38 return, resolve the Choir and play the chosen outcome. |

## First build and handoff

1. Start with the [control cases](master/Priority-tests.csv) and page 4 of the map plan. Use a separate Story profile. Keep a baseline Survival save.
2. Play M01 from the front door and pharmacy. Confirm one R01 intake grant. Complete M02, then run S01 and S02 with different outcomes. Restore the clinic and check the evidence before expanding the world.
3. At every act boundary, hand off one save with all offers skipped, one with the available jobs settled and one interrupted during a state change. Include the exact build, branch decisions, measured time, stock, roster and expected next objective.
4. Exercise a late consequence across acts. Complete S09 after the manual coupling move in M28. The return winding can still qualify for LINE. The completed crane scene stays closed. Confirm the kit at M38 and Bela’s acknowledgement at M40.

## Maintaining the plans

The master [critical path](master/Critical-path.csv), [side stories](master/Side-stories.csv), [fragment sites](master/Fragments.csv) and [choices](master/05-People-and-choices.md) define the story. The five-stage plans add implementation and test proposals. Update affected Markdown, PDF and tracker entries together if a story fact changes.

The master folder replaces the game’s former `docs/second-bell/` directory. Blender uses [Locations.csv](master/Locations.csv) and [Render-icons.csv](master/Render-icons.csv) here. The map workbook records the original source snapshot. Its pinned links refer to that revision.

Related technical references stay with their owners. See [engine powers and skills](../../../../engine/docs/powers-and-skills.md), [Blender production](../../blender/docs/MASTER_PLAN_10_PHASES.md) and the [West Road realism study](../../docs/Deadzone-Realism-Plan.md).

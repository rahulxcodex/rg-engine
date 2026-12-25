# DEADZONE / Second Bell

[All Story Mode plans](../) · [Map](../map/) · [Mode](../story-mode.md) · [Main quests](../main-quests.md) · [Side quests](../side-quests.md)

A preproduction design for a solo first-person campaign in the existing Deadzone setting. The book contains spoilers. No gameplay implementation, new Blender models, new icon renders or new sound assets are included.

[Open the 80-page design book](Second-Bell.pdf). Its index, chapter bookmarks, atlas markers and left footers are interactive. The 8 × 6 km boundary, 42 km² traversal goal and five eight-hour acts are planning targets. Actual timings, reachable area and hardware performance need a build and playtests.

## The meteorite revision

Start with the [story truth](01-Field-guide.md#what-really-happened), then [the eight-page Resonance chapter](10-Resonance.md) and [the proposed engine system](../../../../../engine/docs/powers-and-skills.md). The strike gives Lev a personal reason to search the valley. Nine unique pieces unlock three powers. The twelve existing skill marks and all three departures keep their original conditions.

## Reading order

| Focus | Book | Editable planning source |
|---|---|---|
| Premise, opening and three departures | 3–6 | [Field guide](01-Field-guide.md) |
| Reported combat and icon problems | 7–14 | [Controls and HUD](03-Controls-and-HUD.md) · [49 test cases](Priority-tests.csv) |
| Forty main missions | 15–24 | [Campaign](02-Campaign.md) · [160 timed sequences](Critical-path.csv) |
| Speaking cast and branching rules | 25–28 | [People and choices](05-People-and-choices.md) |
| Travel, furnished rooms, cars and driving | 29–35 | [World rules](04-Atlas-and-homes.md) · [72 households](Homes.csv) |
| Map, jobs, secrets and jokes | 36–48 | [Districts](Districts.csv) · [Locations](Locations.csv) · [Side stories](Side-stories.csv) · [Discoveries](Discoveries.csv) |
| Survival, weapons, gear, noise and world state | 49–56 | [Survival and combat](06-Survival-and-combat.md) · [Tuning](Tuning.csv) |
| Infected, boss arenas and modes | 57–62 | [Infected and bosses](07-Infected-and-bosses.md) |
| Secrets, games and player ingenuity | 63–64 | [Exploration](08-Exploration.md) |
| Repository, graphics pipeline and production sequence | 65–72 | [Art and production](09-Art-and-production.md) · [Existing files](Asset-audit.csv) · [34 Blender jobs](Blender-worklist.csv) · [60 icon subjects and equipment limits](Render-icons.csv) |
| Meteorite, powers, training, fragment hunts and production | 73–80 | [Resonance](10-Resonance.md) · [Nine sites](Fragments.csv) · [Starting values](Tuning.csv) |

## Start with one street

Read pages 7–12 before creating new districts. Reproduce the mouse-button issue, test deliberate and quick throws, and connect the reload state, audio and hand motion to one clock. Then build the I1 clinic, its parked car, I4 cottage and two connected speakers. Use the same saves and stock counts across actions. The older five-wave mode remains a separate regression target.

## Register conventions

M is a main mission, S is a side story, B is a boss encounter, IC is an equipment icon and ART is a production job. A1 through L4 are landmarks. Three-character household codes such as A01 describe homes near those landmarks. Home offsets are blockout starting points subject to terrain and road fit. CSV files use UTF-8 with header rows. Import ID and route fields as text. Render-icons counts base stack capacity before pack or skill bonuses. Protected gear is weightless. The planned values remain open for tuning.

The map and HUD in the book are design diagrams. The cover is the existing menu image and page 71 uses the production branch’s four existing evidence captures. The game’s owners should confirm redistribution rights before public release. The original art audit covers two Git snapshots. Later Blender work lives [in the game folder](../../../blender/). Local artist libraries and unrelated branches are outside this inventory.

## Source snapshots and map benchmark

- [Production snapshot b5649598e832a2cf03f8e55a0324032af21daa45](https://github.com/rahulxcodex/rg-engine/tree/b5649598e832a2cf03f8e55a0324032af21daa45)
- [Main snapshot f8abb93a3eb195d68ee516932cac27a9dcb46322](https://github.com/rahulxcodex/rg-engine/tree/f8abb93a3eb195d68ee516932cac27a9dcb46322)
- [SocialCompare dimensions for Kyrat](https://socialcompare.com/en/comparison/video-game-maps) and [GamingBolt comparison](https://gamingbolt.com/the-50-biggest-maps-in-video-games-of-all-time/22) give an approximate 46 km² benchmark. No claim of official playable area is intended.
- [MDN pointer event behavior](https://developer.mozilla.org/en-US/docs/Web/API/Element/pointerdown_event) explains the desktop input test described on page 8. Its result was observed in a separate headless browser check. No in-game bug was fixed or confirmed by a gameplay run.


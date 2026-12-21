# RG Engine

A proposed first-person game engine for Android, browsers and PC, with game creation tools for phones and desktops.

**Current scope is engine design only.** This repository contains planning documents. No runtime, editor implementation, playable game or game assets have been built.

## Start here

- **[Logic and algorithms for future implementation](docs/logic/README.md)** maps each system to numbered tasks, inputs, decision rules and expected results. Start with the [world tick and worked doorway example](docs/logic/00-world.md). The [optional FPS mechanics](docs/logic/14-equipment.md) cover the original test catalog.
- **[Engine systems and how they work together](docs/systems/README.md)** covers the runtime, creator tools, platform services and acceptance criteria. Start with the [movement diagram](docs/systems/movement.png) to follow one command through the engine.
- **[Architecture blueprint](docs/RG-Engine.md)** covers the proposed technology stack, performance targets and development milestones.
- **[Original 26-page PDF](docs/RG-Engine.pdf)** preserves the initial proposal. The expanded systems design lives in the Markdown chapters above.

## What developers can choose

| Capability | Design documents |
|---|---|
| Build worlds and define gameplay | [Scenes, entities and prefabs](docs/systems/06-scenes.md) · [Scripting](docs/systems/07-scripting.md) · [Creator tools](docs/systems/11-tools.md) |
| Present and control a world | [Rendering](docs/systems/01-rendering.md) · [Physics](docs/systems/02-physics.md) · [Audio](docs/systems/03-audio.md) · [Input](docs/systems/04-input.md) · [Animation](docs/systems/05-animation.md) |
| Add autonomous characters | [AI, perception, navigation and crowds](docs/systems/08-ai.md) |
| Support online sessions | [Networking, replication and matchmaking](docs/systems/09-multiplayer.md) |
| Support offline stories or shared campaigns | [Narrative graphs, checkpoints and co-op](docs/systems/13-story.md) |
| Package and run a project | [Assets and streaming](docs/systems/10-assets.md) · [Core infrastructure](docs/systems/12-infrastructure.md) |

A developer supplies the content, characters, rules and story. The examples in the original blueprint are test cases for flexibility. They impose no fixed team size, arsenal, character roster or story on projects built with RG Engine.

# RG Engine

RG Engine is a first-person game engine for desktop, browser and mobile projects. Its first game is **Deadzone**, a zombie survival game set in Karst Valley.

| Start here | What lives here |
|---|---|
| [Engine](engine/) | Eighteen Rust crates, the reference room, engine tools, tests and design notes. Start with the [power and skill system plan](engine/docs/powers-and-skills.md). |
| [Games](games/) | [Zombie Survival](games/zombie-survival/) includes the playable five-wave Deadzone game and the playable solo campaign, [Second Bell](games/zombie-survival/story-mode/plan/master/Second-Bell.pdf). |

**Story mode.** [Second Bell](games/zombie-survival/story-mode/) includes Knock, Hush, Recoil and a skill bench. See the [Resonance design](games/zombie-survival/story-mode/plan/master/10-Resonance.md) for the wider plan. The [asset policy](games/README.md#asset-ownership) reserves global and game-only scopes for a later inventory review. Existing art moved with its original working folders.

## Working from this checkout

- Run workspace commands such as `cargo test --locked --workspace` here. The workspace manifest, lockfile, pinned toolchain and CI stay at the repository root.
- Use [engine/](engine/README.md) as the working directory for reference-room instructions, including its browser smoke test. Use [games/zombie-survival/](games/zombie-survival/README.md) for game, packaging and Blender instructions. Each uses its own local `target/` for relative build paths. Avoid mixing outputs across working directories.
- For projects and branches made before the move, see the [path map and migration notes](games/README.md#path-map). Historical audits and commit links continue to describe their original snapshots.

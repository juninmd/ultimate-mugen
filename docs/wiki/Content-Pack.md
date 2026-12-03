# Built-in content pack

**English** · Short map in [AGENTS.md](../../AGENTS.md).

`crates/content` (`ume-content`) embeds the built-in fighters and stage data into the game. The engine and the game code do not read `assets/chars` or `assets/stages/data` directly; they use the tables exported by the crate.

| Export | Source folder | Used by |
|---|---|---|
| `BUILTIN` | `assets/chars/*.json` (and `assets/chars3d` with feature `model3d`) | `src/data/registry.rs` |
| `STAGE_DATA` | `assets/stages/data/<id>/` | `src/stage/stage_data.rs` |
| `STAGE_LOOP_*` | `assets/stages/animation/<id>/` | `src/stage/stages/looping.rs` |
| `art::<NAME>` | `assets/stages/*.png`, `thumbs/*.png`, `story/*.png` (`art::THUMBS_DOJO`, `art::STORY_NEON`) | `src/stage/stages/`, `src/stage/power_arena*.rs` |

## Build without bundled content

- `cargo build --no-default-features` (root feature `builtin-content` off): the tables are empty, fighters and stages come only from folders, zips and the marketplace at runtime. The web build accepts the same flag through `UME_CARGO_FLAGS="--no-default-features" scripts/build-web.sh`.
- `UME_CONTENT_ROOT=<dir>` points the crate at another folder that holds `assets/chars` and `assets/stages`, so the content can live in a separate checkout.

## What stays in the game

With the feature off the `art::*` constants are empty and stage illustrations fall back to a flat colour. Native sprite packs are embedded only when `UME_SPRITE_PACKS` is set, so they are already optional. Small effect art (`assets/props`, `stagelook.toml`, `stageprops.toml`) stays in the game: it belongs to the engine, not to a stage.

`cargo test` needs the built-in content: run it with default features.

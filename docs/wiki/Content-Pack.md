# Built-in content pack

**English** · Short map in [AGENTS.md](../../AGENTS.md).

`crates/content` (`ume-content`) embeds the built-in fighters and stage data into the game. The engine and the game code do not read `assets/chars` or `assets/stages/data` directly; they use the tables exported by the crate.

| Export | Source folder | Used by |
|---|---|---|
| `BUILTIN` | `assets/chars/*.json` (and `assets/chars3d` with feature `model3d`) | `src/data/registry.rs` |
| `STAGE_DATA` | `assets/stages/data/<id>/` | `src/stage/stage_data.rs` |
| `STAGE_LOOP_*` | `assets/stages/animation/<id>/` | `src/stage/stages/looping.rs` |

## Build without bundled content

- `cargo build --no-default-features` (root feature `builtin-content` off): the tables are empty, fighters and stages come only from folders, zips and the marketplace at runtime. The web build accepts the same flag through `UME_CARGO_FLAGS="--no-default-features" scripts/build-web.sh`.
- `UME_CONTENT_ROOT=<dir>` points the crate at another folder that holds `assets/chars` and `assets/stages`, so the content can live in a separate checkout.

## Not yet separated

Stage artwork embedded by `src/stage/stages/` (illustrations, thumbnails, story strips) and the native sprite packs embedded by `crates/native` still ship with the game binary.

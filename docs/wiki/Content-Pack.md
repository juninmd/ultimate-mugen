# Built-in content pack

**English** · [Português](pt-BR/Pacote-de-Conteudo.md) · Short map in [AGENTS.md](../../AGENTS.md).

The game has three independent parts: the engine, the stages, and the original Ultimate MUGEN (UME) fighters. The fighters live in a private repository as `umf/<Name>_UMF.zip`; this one only pins their hashes. The only fighter versioned here is Kung Fu Man, and he is the only one inside the published site and releases: every other fighter is added by the player, from a zip or from a GitHub repository in the [marketplace](Marketplace.md#private-repositories).

## Play with M.U.G.E.N characters only

| You have | Do this |
|---|---|
| The published site or a release | Nothing: they ship with Kung Fu Man only |
| A build that has the UME fighters | **Settings › Gameplay › M.U.G.E.N fighters only**. Every screen and mode stops showing the UME fighters; turn it off to get them back. The filter row keeps only All, Favorites and Recent, and a squad may repeat a fighter once everyone was picked |
| The source code, desktop | `cargo build --release --no-default-features --features builtin-stages`, or just build without running the fetch script |
| The source code, web | `UME_FIGHTERS=off scripts/build-web.sh` |

Your characters come from the `mugen/` folder, a zip or the marketplace, as always. Without any UME fighter, roles that name one (Story rivals and street enemies, Boss Mode, Arcade boss) go to one of your characters, always the same one for the same role. The original fighters can also be added one at a time: import a `umf/*_UMF.zip` like any other pack.

The roster is never empty: Kung Fu Man (`assets/mugen`) ships with every build.

## Fetch the original fighters

`node scripts/fetch-fighters.mjs` downloads the zips at the commit written in `fighters.lock.json`, checks each sha256, and unpacks them into `assets/chars` (ignored by git). The fighter JSON is written in the canonical layout of `scripts/umf2-migrate.mjs`, whatever the layout in the zip, since the web binary embeds it as it is. The script does nothing when they are already there. No workflow calls it: it is for whoever builds the game with those fighters inside or runs the tests that need them.

The fighter repository is private, so its address is not written here. The script reads both from the environment:

| Variable | Value |
|---|---|
| `UME_FIGHTERS_REPO` | `owner/name` of the fighter repository |
| `UME_FIGHTERS_TOKEN` | Fine-grained token limited to that repository, permission **Contents: read-only**. Not needed while the repository is public |

The token goes only to `api.github.com`, a redirect is never followed, and an error says what to fix without showing either value. GitHub Actions has no secret for it: CI, the site and the releases build without these fighters.

No access to the fighters? Everything still builds: `scripts/build-web.sh` and `scripts/install-local.ps1` go on with M.U.G.E.N characters only.

| Command | Result |
|---|---|
| `node scripts/fetch-fighters.mjs` | Pinned fighters, hashes checked |
| `... --optional` | Same, but a missing `UME_FIGHTERS_REPO` is a notice and not an error |
| `... --from <dir>` | Unpacks a local checkout of the fighter repository to try a change, hashes not checked |
| `... --pin <commit>` | Moves the pin to another commit of the fighter repository and rewrites the hashes |
| `... --clean` | Removes the fighters; the next build has M.U.G.E.N characters only |

Behind a proxy, Node needs `NODE_USE_ENV_PROXY=1`.

**Everything a fighter needs is in its zip**: the JSON with its profile and rivalries, the sprites, the voice (`voice.json`, `voice.ogg`) and the 3D model (`model*`). Engine code never names a fighter; `node scripts/native-lockin.mjs` fails CI when it does, or when a fighter file is committed here. Only the campaign files listed in that script (story cast, boss rotation, cutscenes, opening pair of the 3D arena) may name them, and each one falls back when the fighter is not in the roster.

The lock also pins, under `scripts`, the CNS files of converted fighters that the engine tests play; they land in `assets/chars/scripts` and are not part of any build.

**Change a fighter.** Edit the zip in the fighter repository, test it here with `--from`, open the pull request there, then `--pin` its commit and commit `fighters.lock.json`. **Roll back** by reverting that lock change.

## What the crate embeds

`crates/content` (`ume-content`) embeds the fighters and stage data into the game. The engine and the game code do not read `assets/chars` or `assets/stages/data` directly; they use the tables exported by the crate.

| Export | Source folder | Feature | Used by |
|---|---|---|---|
| `BUILTIN` | `assets/chars/*.json` (3D fighters only with feature `model3d`) | `fighters` | `src/data/registry.rs` |
| `MODELS` | `assets/chars/sprites/<id>/model*` of the 3D fighters | `fighters` + `model3d` | `src/model3d/specs.rs` |
| `STAGE_DATA` | `assets/stages/data/<id>/` | `stages` | `src/stage/stage_data.rs` |
| `STAGE_LOOP_*` | `assets/stages/animation/<id>/` | `stages` | `src/stage/stages/looping.rs` |
| `art::<NAME>` | `assets/stages/*.png`, `thumbs/*.png`, `story/*.png`, `eclipse/*.png`, `void/*.png` (`art::THUMBS_DOJO`, `art::STORY_NEON`) | `stages` | `src/stage/stages/`, `src/stage/power_arena*.rs`, `src/stage/boss_arena/`, `src/stage/void_arena/` |

- The game features are `builtin-fighters` and `builtin-stages`; `builtin-content` turns both on and is the default. `cargo build --no-default-features` turns both off: the tables are empty and stage illustrations fall back to a flat colour.
- An empty `assets/chars` builds with a warning and no fighter, 2D or 3D.
- `UME_CONTENT_ROOT=<dir>` points the crate at another folder that holds `assets/chars` and `assets/stages`.
- Native sprite packs are embedded only when `UME_SPRITE_PACKS` is set. Small effect art (`assets/props`, `stagelook.toml`, `stageprops.toml`) belongs to the engine and always stays.

`cargo test` runs without the fighters. The tests that need one are marked `#[cfg(fighters)]`, which the build scripts turn on when `assets/chars` was fetched: run the fetch script first when a change touches a native fighter, because CI does not run those.

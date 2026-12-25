# Agents Guide - Ultimate MUGEN

Rust 2D fighting engine, M.U.G.E.N compatible (`.def/.sff/.air/.cmd/.cns/.snd`) plus native UMF (`assets/chars/*.json`, fetched). Targets: Windows, Linux, macOS, `wasm32` (WebGL2), Android. Own `wgpu` 30 renderer and `winit` 0.30 shell; no game framework.

Look up a task in the context table, open only that path, and read the wiki page on demand. Details live in `docs/wiki/`: [Agent-Reference](docs/wiki/Agent-Reference.md) (GPU, concurrency, native data, module map), [Dev-Commands](docs/wiki/Dev-Commands.md) (audits, benchmarks, tours), [File-Layout](docs/wiki/File-Layout.md), [Sprite-Art-Standard](docs/wiki/Sprite-Art-Standard.md).

## Context map
| Context | Path | Responsibility |
|---|---|---|
| Formats | `crates/formats` | INI, SFF, AIR, SND, ACT, PCX, PNG, FNT, stages, VFS. No platform deps, builds for `wasm32` |
| Simulation | `crates/engine` | Fighter VM, triggers, controllers, HitDef, match rules, passives. Deterministic, no alloc in tick, no GPU |
| Native fighters | `crates/native` | UMF JSON to `CharDef`, kits, abilities, elements, effects. Depends on `ume-engine` only |
| Render | `crates/render` | Atlas, sprite batch, PalFx, post-processing (wgpu). No winit, no app state |
| Shell | `crates/shell` | Window, surface, input, `quad` draw API, audio out, pacer. No game rules |
| Netplay | `crates/netplay` | ggrs rollback, checksum, replay format |
| Content pack | `crates/content` | Embeds built-in fighters and stage data (`BUILTIN`, `STAGE_DATA`, `STAGE_LOOP_*`); features `builtin-fighters` and `builtin-stages` (default on). Fighters are not versioned here: `node scripts/fetch-fighters.mjs` unpacks them from a private repository at the commit in `fighters.lock.json` (needs `UME_FIGHTERS_REPO` and `UME_FIGHTERS_TOKEN`, or `--from <local checkout>`); `UME_CONTENT_ROOT` relocates assets. See Content-Pack wiki page |
| Market | `crates/market` | GitHub marketplace listing, bundles, safety limits. No UI |
| Tools | `crates/devtools`, `crates/charforge`, `crates/model3d` | `ume-tools` CLI, character forge, 3D fighters (feature `model3d`) |
| 3D arena | `crates/engine/src/ring3d.rs` (rules inside `Match`), `src/render/ring.rs`, `src/ring3d/`, `crates/arena3d-view` (cameras, models), `crates/render/src/scene3d` (GPU pass) | Menu mode for the whole roster, feature `model3d`; see Arena-3D wiki page |
| Screens | `src/app.rs`, `src/app/` | `App` state, frame dispatcher, one file per screen |
| Fight runtime | `src/session.rs`, `src/render.rs`, `src/fight/` (`hud`, `vfx`, `voice`, `postfx`, `photo`, `match_stats`, `passive_fx`, `fx_cache`) | 60 Hz session, `Gfx`, HUD, VFX; `crate::hud` etc. re-exported in `main.rs` |
| Stages | `src/stage/` (`stages`, `stagefx`, `stage_data`, `stagelook`, `stageprops`, `texgen`, `power_arena*`, `boss_arena`) | Stage adapter, layers, props, Power Arena, Boss Mode map. Reachable as `crate::stages` etc. via re-export in `main.rs` |
| Modes | `src/modes/` (`story`, `tower`, `tournament`, `trials`, `route`, `boss`), `src/netlink.rs` | Story, tower, tournament bracket, trials, arcade route, bosses; netplay link. `crate::story` etc. re-exported in `main.rs` |
| UI toolkit | `src/toolkit/` (`ui`, `ui_adapted*`, `ui_tokens`, `ui_progress`, `spring`, `glow`, `poly`, `title_crt`, `menu_art`, `holo`) | 1280x720 immediate-mode widgets over `ume_shell::quad`; `crate::ui` etc. re-exported in `main.rs` |
| Input | `src/input/` (`controls`, `gamepad`, `keybinds`, `import_button`), `src/web_input.rs` | Controls, gamepad, key bindings; `crate::controls` etc. re-exported in `main.rs` |
| Data | `src/data/` (`registry`, `settings`, `settings_labels`, `storage`, `player_card`, `profile`, `profile_tags`, `char_tuning`, `tweaks`, `replays`) | Roster, settings, persistence; `crate::registry` etc. re-exported in `main.rs` |
| Audio | `src/sound/` (`audio`, `sound_mix`) | symphonia decode, `quad-snd` playback; `crate::audio` re-exported in `main.rs` |
| i18n | `src/i18n.rs`, `src/i18n/`, `assets/i18n/` | EN/PT/ES catalogs |
| QA tours | `src/qa/` (`shots`, `smoke`, `e2e`, `moves_tour`, `mugen_tour`, `perf_tour`, `pixel_tour`, `stage_tour`), `src/scan_report.rs` | Screenshot tours, in-engine smoke, web test hooks; `crate::shots` etc. re-exported in `main.rs` |
| Web | `web/`, `scripts/build-web.sh`, `scripts/web/smoke-web.js` | wasm shell, JS glue |
| Online rooms | `server/signaling/` (Cloudflare Worker), `web/online.js`, `src/web_online.rs`, `src/app/online_*.rs` | Room pairing, WebRTC transport for GGRS, lobby; see Netplay-and-Replays |
| Docs | `docs/wiki/` (+ `pt-BR/`), `docs/schema/` | Wiki (mdBook, `scripts/wiki-book.mjs`), UMF schema |
| Skills | `.agents/skills/` | Character/stage creators, MUGEN dissector. One copy only |

Quick lookups (full table in Agent-Reference): trigger `crates/engine/src/triggers.rs`; controller `controllers.rs` then `sctrl/`; HitDef `hitdef.rs`; round loop `matchs.rs`; atlas `crates/render/src/atlas.rs`; UMF compile `crates/native/src/compile*.rs`. UI string: `rg -n "<text>" src --glob '!src/i18n/**'`, then search the key.

## Hard rules
- No comments in code: names explain intent; explanations go to `docs/wiki/`. Code, commits, issues, docs in English; Portuguese in `*.pt-BR.md` and `docs/wiki/pt-BR/`. Update the wiki when a format, controller, trigger, flag or layout changes.
- Never break `wasm32`: it is fragile. Every change touching gameplay, rendering, loading, input or the web build gets a headless Chromium (Playwright) smoke test: `scripts/build-web.sh`, serve `web/dist`, hold keys 100 ms or more, inspect screenshots. In-engine: `--smoke <dir>`, `node scripts/web/smoke-web.js`.
- Performance: no allocation in `Match::tick` (`cargo test -p ume-engine --release --test it tick_alloc::`); no clocks, threads or `rand` in `crates/engine`; never parallelize `Match::tick`; new draw paths go through the atlas budget; keep the 8-worker cap and the `wasm32` single-thread path. Measure with `tick_bench`, `mugen_load_bench`, F3 overlay, `UME_TRACE=1`, `?perf=1`.
- Files: hard ceiling 250 lines (`node scripts/file-size.mjs`). Grandfathered files in `scripts/file-size-baseline.json` may not grow: put new logic in a new file and wire it with one line. Remove a baseline entry by hand when a file drops under 250; never `--update` blindly, never raise a number. One responsibility per file; `mod.rs` is a facade; no `utils.rs`, `helpers.rs`, `misc.rs`, `common.rs`, `manager.rs`.
- Moves and splits change no behavior: keep the old path working with a re-export, one concern per PR. After a move run `cargo check --workspace --examples` and the whole `cargo test --release` (CI skips examples and release tests; tests and examples read `src/` paths), then the browser smoke.
- Content is separable: fighters and stages live behind `crates/content` (see Content pack row). Tests that need a fighter carry `#[cfg(fighters)]` and only run after a fetch (CI has none: fetch and run them yourself); an empty `assets/chars` must still build and play. M.U.G.E.N only: `cargo build --no-default-features --features builtin-stages` (web: `UME_FIGHTERS=off scripts/build-web.sh`). Build the engine alone with `cargo build --no-default-features` (web: `UME_CARGO_FLAGS="--no-default-features" scripts/build-web.sh`); never `include_bytes!` stage or fighter assets outside `ume-content`. To move assets to another checkout set `UME_CONTENT_ROOT`.
- Art: fighters are PNG pixel-art sprites only; procedural or code-generated fighter art is FORBIDDEN (see Sprite-Art-Standard). Do not touch native character sprites or stages unless asked.
- Imports go through `Registry::import_zip` or `add_vfs_lazy`; never push registry entries directly.
- Every UI string needs `en`, `pt`, `es` (`tr3(pt, en, es)`).
- Never write that the engine will "beat" or "surpass" Ikemen GO; only credit it (and Elecbyte) as inspiration. Never bypass logins or Cloudflare challenges.
- Never run `cargo fmt --all` (master is not rustfmt-clean); format only new files with `rustfmt --edition 2021 <file>`.
- Only run `cargo` or build commands (`cargo check`, `cargo test`, `cargo build`, `scripts/build-web.sh`) when preparing to open a PR, not during intermediate edits; iterate with fast JSON/schema/lint checks first and run compilation and tests once before opening the PR.
- Kung Fu Man is the only fighter versioned here. Every other one lives in a private repository: never name it, link to it or show it in code, docs, images, commits or pull requests. Say "the fighter repository". The published site and releases ship with him alone: no workflow may fetch the others or ask for a secret.
- To change a fighter, change its zip there, then `node scripts/fetch-fighters.mjs --pin <commit>`; edits in `assets/chars` are local only.
- Cloud build deps: `libudev-dev libasound2-dev libx11-dev libxi-dev libgl1-mesa-dev pkg-config`.

## CI and release
- PR title `type(scope)?(!)?: description`, type in `feat|fix|perf|refactor|docs|test|build|ci|chore|style|revert` (`commit-lint`).
- CI `check`: `cargo check --workspace --locked`, `node --test scripts/*.test.mjs`, `node scripts/file-size.mjs`; also `node scripts/crate-boundaries.mjs` and `node scripts/native-lockin.mjs` (engine code must not name an original fighter). CI `test`: `cargo test --workspace --locked` (debug, no `--ignored`); release-only and browser suites are not in CI: run scoped ones yourself (`cargo test -p ume-engine --release --test it <mod>::`). A new `tests/foo.rs` needs `mod foo;` in `it.rs`.
- Every PR carries visual evidence (screenshots, GIFs when possible; before/after as `antes-depois`), saved in `/mnt/project-files/<topic>/`.
- Merge once CI is green; base `master`. Releases are automatic from conventional types; web deploys to https://juninmd.github.io/ultimate-mugen/ on every `master` merge.

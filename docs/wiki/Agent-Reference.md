# Agent reference

**English** · Short map in [AGENTS.md](../../AGENTS.md). Details moved here so agents load them on demand.

## Rendering and GPU
- One command encoder and one submit per frame. Sprites are batched into a single vertex/index buffer (grown by `next_power_of_two`) and drawn in one render pass.
- Two atlases (8-bit index and RGBA) plus a palette texture (`256 x rows`), each with independent reset, so filling one never forces the other to re-upload.
- Indexed sprites upload 1 byte per pixel; `PalFx` (mul/add/color/invert/hue) and palette swaps happen per vertex/in the shader, so `RemapPal` never bakes a new RGBA image.
- Vertices are 40 bytes (positions and UVs as `f32`, PalFx multipliers packed as `unorm16`); indices switch to 16-bit while the frame stays under 65536 vertices, so a sprite quad costs 172 bytes instead of 248.
- Atlas side is 4096 on desktop and 2048 on Android/iOS (80 MB versus 20 MB of VRAM); `UME_ATLAS=<side>` overrides it and the device limit always wins.
- RGBA fighter frames are trimmed to their opaque bounds (`native/pixel_crop.rs`) and live in a transient atlas zone (bottom 70%, `Atlas::alloc_transient`) that clears alone, so a full zone never re-uploads UI/HUD art; shelves use bucketed heights so varied sprite sizes share rows. Measure with `scripts/web/atlas-probe.js`.
- Draw calls are split by blend state (alpha, add, sub) and scissor; pipeline switches are the main CPU cost of the batch loop.
- Vector shapes (`draw_convex`, circles, rings, ellipses, diagonal lines) carry a one-pixel alpha fringe built in `crates/render/src/canvas/shape.rs`; axis-aligned edges, `draw_triangle` and `draw_mesh` stay hard so mesh pieces never show seams. Draw a whole convex outline with `draw_convex` instead of two triangles.
- Post-processing (bright, separable blur, copy, composite) runs only when effects are enabled and reuses its targets; HUD glass reuses a quarter-resolution blurred copy.
- Adapter selection prefers the high-performance GPU and honours `WGPU_POWER_PREF`; vsync and frame cap are runtime toggles (`PresentMode::AutoVsync`/`AutoNoVsync`).


## Concurrency
- The simulation is single-threaded on purpose: `Match` stays `Clone` with a stable checksum so ggrs rollback and replays keep working. Never parallelize `Match::tick`.
- Loading and decoding fan out through `ume_formats::par::map` (`std::thread::scope`, work-stealing chunks, `min(cores, 8)` workers); UMF frame raster uses the same rule in `native/frame_raster.rs`, which renders each frame and its form/awakening recolors in the same worker.
- Long jobs run on named threads: `char-load`, `char-preview`, `char-portrait`, `sfx-decode`, `music-synth`, `zip-import`, marketplace fetch.
- The render batch is built on the main thread; GPU uploads are budgeted by `Gfx::prefetch_step` (4 MiB per frame, up to 50% atlas).
- Audio: `symphonia` decodes, `quad-snd` plays; decode runs off the main thread.


## Performance rules
- No allocation inside `Match::tick`; `cargo test -p ume-engine --release --test it tick_alloc::` must stay green.
- No clocks, threads or `rand` in `crates/engine` outside `Match::random`.
- New draw paths must go through the atlas budget and must not upload the same pixels every frame (`Gfx` caches by key and palette).
- Thread helpers keep the 8-worker cap and the `wasm32` single-thread path.
- Prefer measuring over guessing: a change that cannot be shown in `tick_bench`, `mugen_load_bench`, the watchdog summary or the F3 overlay is not an optimization.
- Enable probes with `UME_TRACE=1` (desktop), `?perf=1` (web), `UME_WATCHDOG=1` and `UME_HITCH_MS=<ms>` (frame hitch log).


## Localization
- `src/i18n.rs` plus `src/i18n/`: keyed catalogs `catalog.rs` (`EN`, `PT`) and `es_catalog.rs`/`es_phrases.rs` (`ES`), `Lang::{Pt,En,Es}`. Lookup is current locale, then English, then the key (a missing key is logged once). The system language is detected in `i18n/system.rs`. Every new UI string needs en, pt and es entries; `src/i18n/tests.rs` guards the catalogs.


## Native Fighter Data
- Passives are data in `passives` of a UMF fighter: `PassiveSpec` and its parts in `crates/native/src/passive_spec.rs`, runtime rules in `crates/engine/src/passives.rs` and `passive_time.rs`. Fields: `meterRegen`, `lifeRegen` (compiled to `[Statedef -2]` by `compile_extras.rs::passives_cns`), `rage` (`maxMultiplier`, `exponent`, `startRatio`, `fullRatio`), `stacks` (`damageGain`, `defenceGain`, `speedGain`, `maxStacks`, `decayTicks`, `resetOnRound`, `specials`, `supers`) and `enrageTime` (`maxMultiplier`, `startSeconds`, `rampSeconds`, `exponent`; damage grows with fight time).
- Hard ceilings in `passives.rs`: `TOTAL_ATTACK_CAP` 8x total damage, `RAGE_MULTIPLIER_CAP` 6x per rule, `STACK_DEFENCE_CAP` 3x, `STACK_SPEED_CAP` 1.5x, `STACK_LIMIT` 30 stacks. Data cannot exceed them; tests are `tests/passives.rs` and `tests/passive_time.rs`.
- Reusable ability blocks live in `crates/native/src/blocks.rs` (`blink`, `vfx`, `quake`, `projectile.repeat`, compiled by `compile.rs`) and the library kit `crates/native/src/kits/abilities.json` (`"library": true`: only listed moves enter a fighter). Docs: `docs/wiki/Ability-Library.md`. A pattern repeated in two fighters or conversions becomes a block (field or kit move) with an expansion unit test and a run in `crates/engine/tests/native_ability_blocks.rs`; never copy controllers into a fighter. The converter (`mugen_fx.py` beside `mugen_moves.py`) maps `Explod`/`EnvShake` to `vfx`/`quake`; match MUGEN `command` names case-insensitively.
- Web MUGEN import is sliced: `ume_formats::vfs::zip_job::ZipJob::step(budget)` checks a bounded amount per frame, and the files stay zipped outside the wasm heap, so the browser paints real progress and the user can cancel (`src/app/web_import.rs`, `src/webimport.rs`). Keep any new import work incremental on `wasm32`.
- Atlas side is 4096 on desktop/web and 2048 on Android/iOS, clamped by the device limit (`crates/shell/src/platform.rs`).


## Evidence Conventions
- **Mandatory PR Visual Evidence**: Every pull request MUST include visual evidence — screenshots (prints) and animated GIFs whenever possible — documenting features, bug fixes, UI/rendering changes, before/after states (`antes-depois`), or test execution runs. Attach them directly to the PR description and the thread reply.
- Screenshots and reports for a PR go to `/mnt/project-files/<topic>/` (for example `hud-glass/`, `menu/`, `mobile/`, `import-fix/`, `mugen-gogeta/`, `mugen-goku/`), with before/after images named `antes-depois`, and are attached to the thread reply and the PR.
- MUGEN compatibility QA uses real characters: frames per command in `frames/`, a `commands.md` and a `REPORT.md`/`engine/*.txt` audit per character.


## Character Directories
- Built-in UMF: `assets/chars/` (embedded at compile time via `build.rs` and `index.json`).
- MUGEN Chars: `mugen/chars/<char_name>/` (auto-scanned by `scan_folders()` at startup, git-ignored).
- Bundled MUGEN packs: `assets/mugen/elecbyte.zip`.
- GitHub marketplace: logic in `crates/market` (listing, safety limits, bundles, downloads), app glue in `src/market.rs`, screen in `src/app/market.rs`, web storage in `web/market.js`. Docs: `docs/wiki/Marketplace.md`.


## Module Map (where to look)
Verified by grep; line numbers drift, search the symbol.

### Screens (`src/app/`)
- `Screen` enum: `src/app/screen.rs`. Frame dispatcher: `App::frame` in `src/app.rs` (`match &mut self.screen`). Mode labels and keys: `src/app/mode.rs`. i18n helpers: `tr`, `tr3` in `src/i18n.rs`.
- Variant to handler: Title `title()`, Menu `menu()`, Select `select()` (inline in `app.rs`), Stages `stages()`, Vs `vs()`, Settings `settings_screen()`, Fight `fight()`, Results `results()`, Controls `controls_screen()`, CharTuning `char_tuning_screen()`, Mugen `mugen_screen()` then `mugen_catalog()`, Market `market_screen()`, Story `story_screen()`, Tower `tower_screen()`, SurvivalOver `survival_over_screen()`, Replays `replays_screen()`, PlayerCard `player_card_screen()`, Cutscene `cutscene()`.

| Area | Files in `src/app/` |
|---|---|
| Menu | `title_screen`, `menu_screen`, `menu_view`, `menu_focus`, `menu_fighters`, `menu_icons`, `menu_bgm`, `update_banner` |
| Select | `select_*` (chips, search, grid, marks, palette, profile, roster, stats, tags, view), `stage_select` |
| Fight glue | `fight_screen`, `fighter_draw`, `load_plan`, `loading`, `holo_loading`, `vs_*`, `versus*`, `pause` and `pause/`, `trials_hud`, `netplay_session`, `photo_mode`, `photo_overlay`, `results_screen`, `results_comic`, `results_stats` |
| Story / arcade | `story`, `story_screen`, `story/` (advance, bonus, epilogue, hud, comic `pages/`), `comic_cast` (actors inside a panel), `journey` (knockouts of the run), `arcade`, `arcade/`, `cutscene` and `cutscene/` (story, climax, endings, battle, skip, transition, weather, lights, impact, eyes, bust, memories), `survival`, `tower`, `tower_screen` |
| Settings | `settings_screen` and `settings_screen/`, `controls_screen`, `keyedit`, `keyedit_note`, `char_tuning_screen` |
| Market / import | `market`, `market_text` (`mt()`), `market_holo`, `market_links`, `empty_art`, `web_import`, `mugen_catalog` and `mugen_catalog/tabs.rs`, `mugen_gallery` |
| Player card / replays | `player_card_screen`, `player_card_card`, `player_card_daily`, `player_card_progress`, `player_card_edit`, `player_card_lists`, `replay_browser` |

### Cross-cutting (`src/`)
- HUD: `hud.rs` and `hud/` (`side_panel.rs` lays out one side: `face.rs` portrait, life bar, energy, `round_pips.rs`, form chip `form_status.rs`, passive meter; every plate is a leaning quad from `slant.rs`). Fight VFX, banners, impact: `vfx.rs` and `vfx/` (`banner_stack.rs` keeps ribbons under banners, `comic/` letters the hits in the comic modes). Easter eggs and achievement ribbons: `easter/`.
- Text and i18n: `i18n/` (`catalog.rs`, `es_*`, `fighter_lines.rs`, `cutscene_lines.rs` with `assets/i18n/*.json`). Keyboard bindings: `keybinds.rs` and `keybinds/names.rs`. Gamepad: `gamepad.rs`. Replays: `replays.rs`. Marketplace glue: `market.rs`.
- Screenshot and QA tours: `shots.rs` and `shots/`, `e2e.rs` (web test hooks), `smoke.rs`.

### Top-level modules (`src/*.rs`)
| Concern | Modules |
|---|---|
| Fight runtime | `session.rs` (60 Hz sim, inputs, events), `render.rs` (`Gfx`, `MatchRenderer`), `hud/`, `vfx/`, `voice.rs`, `match_stats.rs`, `passive_fx.rs`, `postfx.rs`, `photo.rs` |
| Stages | `stages.rs` (`Stage`, MUGEN adapter), `stage_data.rs`, `stagefx.rs`, `stagelook.rs`, `stageprops.rs`, `texgen.rs`, `power_arena.rs` |
| Modes | `story.rs`, `tower.rs`, `trials.rs`, `route/mod.rs` (arcade route), `boss.rs`, `netlink.rs` (ggrs link) |
| UI toolkit | `ui.rs` (1280x720 layout, `Ui`), `ui_adapted.rs` and `ui_adapted_panels.rs` (Adaptado widgets), `ui_progress.rs`, `ui_tokens.rs`, `spring.rs`, `glow.rs`, `poly.rs`, `title_crt.rs`, `menu_art.rs`, `screen_art.rs`, `comic/` (panels, halftone, lettering, balloons, bursts, ink frames) |
| Input | `controls.rs`, `gamepad.rs`, `keybinds.rs`, `web_input.rs`, `import_button.rs` |
| Data and persistence | `registry.rs` (chars and stages), `registry_sprite_cache.rs`, `settings.rs`, `settings_labels.rs`, `storage.rs` (file or localStorage), `player_card.rs`, `profile.rs`, `char_tuning.rs`, `tweaks.rs`, `update.rs` |
| Web | `web_sprites.rs`, `webimport.rs`, `panic_report.rs`, `e2e.rs`, `screen_art_fetch.rs` |
| Audio | `audio.rs`, `sound_mix.rs` |
| QA tours (`--shots`) | `shots.rs` and `shots/`, `moves_tour.rs`, `mugen_tour.rs`, `pixel_tour.rs`, `perf_tour.rs`, `stage_tour.rs`, `smoke.rs`, `scan_report.rs` |

### Engine and crates
| Task | Where |
|---|---|
| Add a trigger | `crates/engine/src/triggers.rs` (`trigger0` / `trigger1`), accessors in `triggers/vars.rs`, `triggers/hitvars.rs` |
| Add a controller | `crates/engine/src/controllers.rs` `run()`, then `sctrl/mod.rs`, parsing in `cns.rs` |
| HitDef | `crates/engine/src/hitdef.rs` `build()`; guard, priority and armor in `matchs/` |
| Round state machine | `crates/engine/src/matchs.rs` `start_round`, `round_logic` |
| Input buffer and commands | `crates/engine/src/input.rs` (`InputHistory`), `commands.rs` (`match_command`) |
| Fighter state | `crates/engine/src/fighter.rs` and `fighter/` |
| Passives | `crates/engine/src/passives.rs`, `passive_time.rs` |
| Atlas | `crates/render/src/atlas.rs`, `crates/shell/src/quad/zone.rs`, `crates/shell/src/sprites.rs` |
| Sprite batch, PalFx | `crates/render/src/batch.rs`, `palette.rs`, `sprite.wgsl` |
| Window, input, quad API | `crates/shell/src/lib.rs`, `platform.rs`, `quad.rs`, `quad/` |
| UMF compile | `crates/native/src/` (`compile*.rs`, `kits/`, `blocks.rs`) |
| Rollback, replay file | `crates/netplay/src/` (`rollback`, `checksum`, `replay`) |
| File decoders | `crates/formats/src/` (`sff/`, `air/`, `snd`, `stage/`, `vfs/`) |
| CLI tools | `crates/devtools` (`ume-tools`), `crates/charforge` |

### Search recipes
- Find where a string is shown: `rg -n "<text>" src --glob '!src/i18n/**'`; if it is in a catalog, search the key.
- Find a screen's draw code: start at its handler in the table above, then `rg -n "fn <handler>" src/app`.
- Before adding a UI string: use `tr3(pt, en, es)`; fighter and cutscene lines go in `assets/i18n/*.json` (guarded by tests in `src/i18n/`).



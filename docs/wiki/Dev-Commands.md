# Developer commands

**English** · Agents: short map in [AGENTS.md](../../AGENTS.md).

Audit, benchmark, tour and test commands. Moved out of `AGENTS.md` so agents load them on demand.

- **Regra de ouro**: Baixar e descompactar todos os personagens primeiro; executar suites de teste (`cargo test`, `mugen_check`) **apenas uma vez ao final** da instalação completa.
- **Browser smoke test (always)**: every change that can affect gameplay, rendering, loading, input or the web build must be checked in a real browser before the PR is opened, not only with `cargo test`. Build the wasm bundle and drive it in headless Chromium: `rustup target add wasm32-unknown-unknown`, `cargo install wasm-bindgen-cli --locked --version <version in Cargo.lock>`, `./scripts/build-web.sh`, then `NODE_PATH=$(npm root -g) WEB_SMOKE_SHOTS=<dir> node scripts/web/smoke.js web/dist` (title, menu, select, stage and fight must finish with `WEB SMOKE OK`; look at the screenshots, a black or frozen frame is a failure). For a M.U.G.E.N. character, also import its zip through `#ume-file`, pick it on the select screen, fight and attach the screenshots to the PR. The browser suites are not part of the default CI gate; run them locally before opening the PR. A new web smoke script must be added to `scripts/web/qa.json` (or excluded there with a reason), or `scripts/web/qa.test.mjs` fails; to run scenarios locally use `node scripts/web/qa.js --dist web/dist --out <dir> [--shard ui|mobile|engine|loading|match-1|match-2] [--jobs N]`.
- Capture README media with `CAPTURE_OUT=<dir> node scripts/web/capture.js <plan.json>` (see `docs/wiki/Media-Capture.md`).
- Crate boundary gate: `node scripts/crate-boundaries.mjs` (forbidden runtime dependencies per crate).
- Native lock-in gate: `node scripts/native-lockin.mjs` (engine code that names an original fighter, or a fighter file committed here).
- Wiki book: `./scripts/build-wiki.sh` (needs `mdbook` 0.4.52), output in `web/dist/wiki`.
- File size gate: `node scripts/file-size.mjs` (add `--update` only when a split removed a baseline entry).
- Engine compatibility: `cargo test --workspace --release`
- Fast tests: a test that needs a UMF fighter takes it from `crates/engine/tests/support/fighters.rs` (`fighter`, `compiled`, `native`, `roster`), which parses and compiles each fighter once per test binary. Before adding a test, check that no existing one already covers the rule; a test that repeats a constant, a catalog entry or a determinism check of the shared RNG is not worth its time.
- CI cache: only `master` saves the Rust cache (on dependency changes and weekly), so every PR starts from compiled dependencies.
- Headless match check: `cargo run --release -p ume-engine --example mugen_check -- [--lint] <char_dir>...`
- Hover scan (fighters stuck off the floor): `cargo run --release -p ume-engine --example hover_check -- <char_dir>` (`TRACE=1` for transitions)
- Missing/blank sprite audit: `cargo run --release -p ume-engine --example sprite_audit -- <char_dir>`
- Strict native sprite coverage: `cargo run --release -p ume-engine --example native_sprite_audit -- <out.json> [--require-complete]`
- Native PNG inventory (dimensions, alpha edges, geometry metadata): `cargo run --release -p ume-devtools --bin ume-tools -- audit-sprites --out <report.json>`
- Sprite payload per fighter (sizes the atlas warm-up budget): `cargo run --release -p ume-engine --example sprite_mem -- <char_dir>...`
- Native roster lab (every attack state of every UMF fighter must connect; prints damage and reach, `UME_LAB_ONLY=id,id`, `UME_CHARS_DIR=<dir>`): `cargo test --release -p ume-engine --test it native_roster_lab:: -- --nocapture`
- Declared cancel routes chain end to end: `cargo test --release -p ume-engine --test it native_combo_routes:: -- --nocapture`; throws and armor: `--test it native_throw_and_armor::`
- Static roster audit (inputs, cancels, throws, hit boxes): `cargo run --release -p ume-devtools --bin ume-tools -- audit-moves [dir] [--json]`
- Sprite axis audit (grounded walk/run/turn/land/hit frames must have their lowest opaque pixel on `axisY`, needs Pillow): `python3 scripts/audit-sprite-axis.py`
- CPU-vs-CPU balance duel (round-robin of every UMF fighter, win rate, damage, hits, knockout rate; `UME_DUEL_SKIP=oboro` leaves the boss out, `UME_DUEL_LEVEL`, `UME_DUEL_SEED_OFFSET`): `cargo run --release -p ume-engine --example native_duel -- assets/chars`
- Native fighter boxes rule: hit boxes and hurt boxes only exist where the rendered sprite has opaque pixels. Every box edge must touch visible pixels, and each strike or body pose must be split into at least 3 smaller boxes that follow the limb or body shape (`crates/native/src/pixel_fit.rs` derives them from the sprite alpha, offset, axis and scale). Never hand-widen a box into empty space and never edit sprite images to fix a box; enforced by `cargo test --release -p ume-engine --test it native_box_sprite_fit:: -- --nocapture`. Review with `UME_BOXES=1` or `cargo run --release -p ume-engine --example box_overlay -- <fighter> <out.png>`.
- Hit box audit (every strike frame of every UMF fighter: height, reach, start, width against the M.U.G.E.N-measured proportions): `cargo test --release -p ume-engine --test it native_hitbox_audit:: -- --nocapture`; per-fighter normal reach and damage: `--test it native_normal_reach::`
- Whole-roster match invariants (every ordered pairing, two seeds: no fighter off camera, below the floor, hovering, out of control, in an endless attack, non-finite or out of life/power range): `cargo test --release -p ume-engine --test it native_match_invariants:: -- --nocapture`
- Real-input move audit (every button command of every fighter is driven as joystick and button presses, standing, crouching and airborne, in every form; every ability state must be reachable): `cargo test --release -p ume-engine --test it native_input_moves:: -- --nocapture`
- Air abilities (every special and super has an air version that must connect, land and give control back; the real-input audit reaches them too; air clips: `UME_CLIP_AIR=1` with `UME_TOUR=clips`): `cargo test --release -p ume-engine --test it native_air_abilities:: -- --nocapture`
- Energy charge (every fighter gains meter while `R` is held, stops on release or a full meter, a hit breaks it, forms still transform): `cargo test --release -p ume-engine --test it native_energy_charge::`
- Ability reels (a GIF per fighter: every special, super, throw, movement ability, the energy charge and the transformation, plus damage and power printed per clip; `UME_STAGE=plains UME_AMBIENCE=0` keeps the GIFs small): `UME_TOUR=clips UME_CHARS=akio,jin ultimate-mugen --shots <dir> --res 1280x720 --mute` then `ume-tools ability-reel <dir> <out> 336 36 12 --no-normals`
- Story mode run (plays all 5 stages with a CPU-driven hero, saves every intro, wave, boss and result screen; thugs are `assets/chars/npc_*.json`, regenerate with `ume-tools gen-story-npcs`): `UME_TOUR=storymode UME_AMBIENCE=0 ultimate-mugen --shots <dir> --res 1280x720 --mute`; thug traits and palettes: `cargo test --release -p ume-engine --test it story_npcs::`
- Web story playthrough (real keys in headless Chromium; `?e2e=1` publishes `window.__ume_state`, `?e2e=god` refills the hero life, `?e2e_stage=<0-4>` starts at a stage; test hooks only): `NODE_PATH=$(npm root -g) STORY_OUT=<dir> [STORY_GOD=0] [STORY_STAGE=4] node scripts/web/story-playthrough.js web/dist`
- Stuck-state audit (no UMF fighter may idle 150 ticks inside one hit state across every CPU-vs-CPU pairing): `cargo test --release -p ume-engine --test it native_no_stuck_states::`
- Draw hit and hurt boxes on the move showcase: `UME_BOXES=1 UME_AFTER_HIT=0` with `UME_TOUR=moves`
- Move showcase screenshots (every special, super and throw against a dummy): `UME_TOUR=moves UME_CHARS=akio,bruno UME_RIVAL=kaito ultimate-mugen --shots <dir> --res 1280x720 --mute`
- Play a written script of buttons in the real game (one step per line: `y+z 40` holds buttons for 40 ticks, `- 30` waits, `shot name`, `power 3000`, `life 4000`, `foe 200 -90` moves the rival; `UME_ROSTER_ZIPS=a.zip:b.zip` imports packs first and `UME_ARENA_SLOTS=20` plays it in the Power Arena; prints the state, the form, the power and the slowest tick of each step): `UME_TOUR=script UME_SCRIPT=<file> UME_CHARS=goku_ssj4_umf,kaito ultimate-mugen --shots <dir> --res 1280x720 --mute`
- Live CPU-vs-CPU fight capture in the real game (frames every `UME_DUEL_STRIDE` ticks, `UME_BOXES=1` draws hit/hurt boxes, `UME_DUEL_SKIP`, `UME_DUEL_FRAMES`, `UME_STAGE`): `UME_TOUR=duel UME_CHARS=akio,jin ultimate-mugen --shots <dir> --res 1280x720 --mute`
- Living stage layers on/off for A/B captures: `UME_AMBIENCE=0` disables them (`UME_SHOTS_ONLY=stages` captures all 21 stages)
- Zero-allocation tick gate: `cargo test -p ume-engine --release --test it tick_alloc::`
- M.U.G.E.N character load benchmark: `cargo run --release -p ume-engine --example mugen_load_bench [zip] [runs]`
- UMF compile benchmark: `cargo run --release -p ume-engine --example load_bench`
- Native roster tick benchmark (every UMF pair, only `Match::tick` timed): `cargo run --release -p ume-engine --example native_tick_bench -- assets/chars`
- Simulation tick benchmark: `cargo run --release -p ume-engine --example tick_bench -- [zip_or_char_dir] [seconds] [fighters_per_side]`
- Format fuzz & engine stress resilience: `cargo test --release -p ume-formats --test it fuzz_resilience:: && cargo test --release -p ume-engine --test it stress_resilience::`
- MUGEN visual probe: `UME_TOUR=mugen UME_CHARS=<id-suffix>,<id-suffix> ultimate-mugen --shots <dir> --res 1280x720 --mute`
- Pixel-art state probe (idle, transformation, hit, knockout, defeat of a native fighter that has `assets/chars/sprites/<id>/`): `UME_TOUR=pixel UME_CHARS=<fighter>,<opponent> ultimate-mugen --shots <dir> --res 1280x720 --mute`

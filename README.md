<div align="center">

<img src="web/icon.svg" alt="Ultimate MUGEN" width="96" height="96">

# Ultimate MUGEN

An open-source 2D fighting game engine written in Rust.<br>Play with the original pixel-art roster, import M.U.G.E.N fighters and stages, or create your own in UMF.

<br>

<a href="https://juninmd.github.io/ultimate-mugen/"><img src="https://img.shields.io/badge/%E2%96%B6%20PLAY%20ONLINE-E63946?style=for-the-badge&labelColor=1D1D2B" alt="Play online" height="64"></a>

<sub>No install. Runs in your browser, on desktop and on mobile.</sub>

<br>

[![CI](https://github.com/juninmd/ultimate-mugen/actions/workflows/ci.yml/badge.svg)](https://github.com/juninmd/ultimate-mugen/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/juninmd/ultimate-mugen?display_name=tag)](https://github.com/juninmd/ultimate-mugen/releases/latest)
[![License: MIT](https://img.shields.io/github/license/juninmd/ultimate-mugen)](LICENSE)
![Rust](https://img.shields.io/badge/Rust-wgpu-orange?logo=rust)
![Platforms](https://img.shields.io/badge/Web%20%C2%B7%20Windows%20%C2%B7%20Linux%20%C2%B7%20macOS%20%C2%B7%20Android%20%C2%B7%20iOS-444)

[**Play online**](https://juninmd.github.io/ultimate-mugen/) · [**Download**](https://github.com/juninmd/ultimate-mugen/releases/latest) · [Wiki](https://juninmd.github.io/ultimate-mugen/wiki/) · <a href="README.pt-BR.md">Português (BR)</a>

</div>

<p align="center">
  <img src="docs/assets/readme/kfm-fight.webp" alt="Kung Fu Man vs Kung Fu Man HD in a neon city: a knee combo, a super art, both fighters awakening and the final palm into a K.O." width="860">
  <br>
  <sub><b>Kung Fu Man vs Kung Fu Man HD</b> · Elecbyte’s classic M.U.G.E.N fighter running in the engine, fighting live on the Neo-Metropolis 2099 stage</sub>
</p>

## M.U.G.E.N fighters in action

Drop in any M.U.G.E.N fighter and it keeps its original moves, effects and supers, while the engine adds its own HUD, combo counter, super-art banners and awakening.

| Pick your fighter | Combo |
| --- | --- |
| ![Versus CPU select screen with Kung Fu Man highlighted and his M.U.G.E.N profile](docs/assets/readme/kfm-select.webp) | ![Kung Fu Man knees his rival into the air as the combo counter shows 2 hits for 113 damage](docs/assets/readme/kfm-combo.webp) |
| **Kung Fu Upper** | **Super art** |
| ![Kung Fu Man HD answers with a rising uppercut and a burst of hit sparks](docs/assets/readme/kfm-uppercut.webp) | ![Kung Fu Man’s super-art banner slides in as lightning cracks around his palm strike](docs/assets/readme/kfm-super.webp) |
| **Awakening** | **K.O.** |
| ![Kung Fu Man HD powers up in a column of light and lightning while his awakened rival waits](docs/assets/readme/kfm-awakening.webp) | ![A counter palm strike ends the round with a K.O. in a cloud of smoke](docs/assets/readme/kfm-ko.webp) |

<sub>Kung Fu Man and Kung Fu Man HD by Elecbyte, included under its [non-commercial license](assets/mugen/LICENSE-ELECBYTE.txt). Other third-party characters are not bundled with the engine; you import them yourself.</sub>

## How to play

- **Browser.** Open the web build and choose a mode from the main menu. To add a character, drop a `.zip` onto the window or use **Import M.U.G.E.N**.
- **Desktop.** Download the release for Windows, Linux or macOS. Add characters to `mugen/chars/` and stages to `mugen/stages/`, or point `UME_MUGEN_DIR` to an existing installation. [Installation guide](docs/wiki/Installation.md)
- **Controls.** Play with a keyboard, gamepad or touch. On keyboard, player 1 moves with the arrow keys, punches with `Q` and `W`, and kicks with `A` and `S`. [Controls table](#controls)

## In-game screenshots

These screenshots come from the desktop and browser builds.

| Fighter select | Stage select |
| --- | --- |
| ![Fighter roster with the highlighted character’s portrait and profile](docs/assets/readme/fighter-select.webp) | ![Stage selection screen with an arena preview](docs/assets/readme/arena-select.webp) |

![Bruno’s final-form aura lights up the dojo as Kaito blocks a strike](docs/assets/readme/gameplay.webp)

![Story Mode fight with the stage and combat HUD visible](docs/assets/readme/story-mode.webp)

## Arena modes and daily progress

| Power Arena: up to 100 enemies at once | Power Arena: 3 rival teams |
| --- | --- |
| ![Kaito alone against a crowd on the Realm of the Void map while the kill feed lists who is out](docs/assets/readme/power-arena.webp) | ![Two rival enemy teams, red and green, fight each other next to the player's squad](docs/assets/readme/power-arena-teams.webp) |
| **Boss Mode: a squad of 20 against one boss** | **Daily challenges and fighter levels** |
| ![A squad of fighters surrounds the enraged boss on the Eclipse Sanctum map](docs/assets/readme/boss-mode.webp) | ![The player card's Daily tab with today's three challenges and their XP rewards](docs/assets/readme/daily-challenges.webp) |

## Game modes and creation tools

- **Matches and training.** Arcade, Versus CPU, 2 Players, Training, CPU vs CPU, Survival, Tower, Power Arena (up to 100 enemies at once, 2 to 4 rival teams, a ring-out rule), Boss Mode (up to 20 vs 1), and Sequence, Parallel and Tag teams. The game also includes online rollback, replays, Combo Trials and Photo Mode. [Game modes](docs/wiki/Game-Modes.md) · [Netplay and replays](docs/wiki/Netplay-and-Replays.md)
- **Progress.** The player card keeps your record and achievements, three daily challenges and a level from 1 to 30 for each fighter. [Player card](docs/wiki/Configuration.md#player-card-player-cardjson)
- **Story Mode.** Progress through five side-scrolling stages with enemy waves, bosses, breakable objects and bonus rounds. Each native fighter has a dedicated epilogue. [Story Mode](docs/wiki/Story-Mode.md)
- **Community content.** Import M.U.G.E.N fighters and stages and use the GitHub Marketplace to install characters, stages and music from public repositories. [M.U.G.E.N content](docs/wiki/MUGEN-Content.md) · [Marketplace](docs/wiki/Marketplace.md)
- **Fighter creation.** UMF defines moves, animations, passives and transformations in JSON and uses PNG sprites. The `mugen2umf` converter provides a CLI, an MCP server and parity checks against the source character. [UMF guide](docs/wiki/UMF-Character.md)

## Build from source

Install the [stable Rust toolchain](https://rustup.rs/) to build from source. On Debian or Ubuntu, install the system dependencies first.

```bash
sudo apt-get install -y pkg-config libudev-dev libasound2-dev libx11-dev libxi-dev libgl1-mesa-dev
```

```bash
git clone https://github.com/juninmd/ultimate-mugen
cd ultimate-mugen
cargo run --release
```

This builds the game with Kung Fu Man and the M.U.G.E.N characters you add. The original fighters come ready in the [releases](https://github.com/juninmd/ultimate-mugen/releases/latest) and in the web version; to play there with only your own characters, turn on **Settings › Gameplay › M.U.G.E.N fighters only**. See [Content Pack](docs/wiki/Content-Pack.md).

<details>
<summary><b>More build targets and flags</b></summary>

```bash
cargo run --release -- --4k             # 3840×2160 window (or --res 2560x1440, --fullscreen)
cargo run --release -- --touch          # on-screen touch controls
cargo run --release -- --mute           # start without audio
cargo run --release -- --shots out/     # automated tour that saves screenshots
cargo test --workspace --release
```

**Web / PWA**

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --locked --version "$(awk '/^name = "wasm-bindgen"$/{getline; gsub(/"/,"",$3); print $3}' Cargo.lock)"
./scripts/build-web.sh
python3 -m http.server -d web/dist 8080
```

**Android**

```bash
cargo install cargo-apk --version 0.9.6 --locked
cargo apk build -p ultimate-mugen --lib --release --target aarch64-linux-android
```

**iOS.** `cargo install cargo-bundle`, then `cargo bundle --release --target aarch64-apple-ios` on macOS with Xcode.

</details>

---

## Controls

Keyboard, multiple gamepads and touch work at the same time. Move lists show the real key or button of the device in use.

<details>
<summary><b>Full controls table</b></summary>

| Action | Keyboard (P1) | Keyboard (P2) | DualShock 4 / DualSense / XInput | Touch |
|---|---|---|---|---|
| **Move / Jump / Crouch** | Arrow keys | `I` `K` `J` `L` | D-Pad or left stick | Virtual stick |
| **Light Punch** | `Q` | Numpad `4` | `□` / `X` | **LP** |
| **Heavy Punch** | `W` | Numpad `5` | `△` / `Y` | **HP** |
| **Extra Punch (Z)** | `E` | Numpad `6` | — | — |
| **Light Kick** | `A` | Numpad `1` | `✕` / `A` | **LK** |
| **Heavy Kick** | `S` | Numpad `2` | `○` / `B` | **HK** |
| **Extra Kick (C)** | `D` | Numpad `3` | — | — |
| **Quick specials** | `V`, `B`, `N` | Numpad `7`, `8`, `9` | — | **ESPECIAL**, **SUPER** |
| **Move shortcuts** (bind in the pause menu) | `1`, `2`, `3`, `4` | — | `L1`, `L2`, `R1`, `R2` | — |
| **Transformation** | `T` | Numpad `0` | `L3` + `R3` / `SELECT` | — |
| **Charge ki** | `R` | Numpad `.` | `R3` (alone) | — |
| **Pause / Hitboxes** | `Esc` / `Enter` / `F2` | `Esc` / `Enter` / `F2` | `OPTIONS` / `START` | `❚❚` |
| **Fullscreen / FPS** | `F11` / `F3` | — | — | — |
| **Switch fighter (parallel team)** | `Tab` | — | — | — |

DualShock 4 and DualSense get native USB and Bluetooth HID reports: proportional rumble for hits, blocks, supers and KOs, and a lightbar that is blue for P1, red for P2 and flashes white during a super.

</details>

---

## Architecture

The deterministic simulation runs at 60 Hz and powers replays and rollback. The Rust workspace keeps each responsibility in its own crate:

| Path | Responsibility |
| --- | --- |
| `crates/formats` | M.U.G.E.N parsers (INI, SFF, AIR, SND, ACT, PCX, PNG, stages) and the VFS |
| `crates/engine` | Fighter VM, triggers, controllers, HitDef, match rules and passives |
| `crates/native` | UMF JSON compiler, kits, abilities, elements and effects |
| `crates/content` | Built-in roster and stage data, embedded or relocated with `UME_CONTENT_ROOT` |
| `crates/netplay` | GGRS rollback, state checksums and replay format |
| `crates/render` | wgpu sprite/palette atlases, palette FX and post-processing |
| `crates/shell` | Window, surface, input, audio output, frame pacing and `quad` draw API |
| `crates/market` | GitHub marketplace listing, bundles and safety limits |
| `crates/charforge`, `crates/devtools`, `crates/model3d` | Character forge, `ume-tools` CLI and 3D fighters |
| `src/` | App screens, HUD, stages, VFX, audio mixing, settings and registry |
| `web/`, `server/signaling/` | PWA shell, virtual pad, service worker and WebRTC signaling worker |
| `tools/mugen2umf/` | M.U.G.E.N to UMF converter CLI and MCP server |

The same combat engine runs M.U.G.E.N and UMF fighters in a single match. The renderer looks up palettes on the GPU when drawing indexed sprites. [Engine architecture](docs/wiki/Engine.md) · [Architecture overview](docs/wiki/Architecture.md) · [Compatibility decisions](docs/wiki/Compatibility-Decisions.md)

## Performance

Sprite decoding runs in parallel on desktop. In the browser, ZIP import spreads work across frames to keep progress visible and allow cancellation. Engine tests check that the simulation runs without allocations per tick. [Performance guide](docs/wiki/Performance.md)

```bash
cargo run --release -p ume-engine --example mugen_load_bench
cargo test -p ume-engine --release --test it tick_alloc::
```

## 📚 Documentation

- **[Wiki site](https://juninmd.github.io/ultimate-mugen/wiki/)** ([sources](docs/wiki/Home.md)): installation, configuration, UMF characters, CNS scripts, stages, screenpacks, netplay and performance.
- [Contributing guide](CONTRIBUTING.md) · [Architecture](docs/wiki/Architecture.md) · [ADRs](docs/wiki/adr/README.md)
- [Roadmap](docs/ROADMAP.md) · [AAA features](docs/AAA_FEATURES.md) · [Roster](docs/ROSTER.md) · [Format research](docs/research-mugen-en.md)

---

## 🤝 Contributing

Contributions are welcome. Read the [contributing guide](CONTRIBUTING.md) first. Before opening a PR:

```bash
cargo check --workspace --locked
cargo test --workspace --release
node --test scripts/*.test.mjs scripts/web/*.test.mjs
node scripts/file-size.mjs
node scripts/crate-boundaries.mjs
```

Use [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`, `perf:` …), since they drive automatic releases. Code, commits and docs are in English; Portuguese lives in `*.pt-BR.md` and `docs/wiki/pt-BR/`.

<details>
<summary><b>Releases and automatic updates</b></summary>

The git tag is the source of truth for the version. When the `Release` workflow is dispatched, it plans the bump from commits (`feat` → minor, `fix`/`perf` → patch), builds Linux, Windows and macOS, uploads the packages, a raw executable per platform plus `latest.json` and `SHA256SUMS.txt`, verifies the draft and publishes it.

The installed desktop build checks `latest.json` at boot (HTTPS only) and shows an update panel with the installed and the available versions; downloading the raw executable for its platform starts only after the player accepts. Accepting verifies the manifest `sha256` and the downloaded binary's `--version`, then replaces the executable and restarts on the title/menu screen. Progress and failures show on the title screen; offline, a failed check or an unwritable install directory leave the running build untouched. Hide the prompt with `--no-auto-update` / `UME_NO_AUTO_UPDATE=1`, or skip the check itself with `--no-update-check` / `UME_NO_UPDATE_CHECK=1`. `--check-update` only prints the available version and `--update` downloads and installs from a terminal.

</details>

---

## 🙏 Acknowledgments

Thanks to the [Ikemen GO](https://github.com/ikemen-engine/Ikemen-GO) team and to Elecbyte, creator of M.U.G.E.N, for the inspiration.

## 📄 License

Ultimate MUGEN is released under the [MIT License](LICENSE). Bundled fonts (*Russo One*, *Rajdhani*) are under the SIL Open Font License.

Copyrighted third-party characters are **not included or distributed** with the engine. Ultimate MUGEN loads M.U.G.E.N content that users import themselves.

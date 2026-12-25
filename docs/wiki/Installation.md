# Installation

## Download a ready build

Download the file for your platform from [Releases](https://github.com/juninmd/ultimate-mugen/releases), extract it and run `ultimate-mugen` (Windows: `ultimate-mugen.exe` or `run.bat`). The desktop build checks the newest GitHub release over HTTPS and asks before downloading and installing it; see [Automatic updates](Auto-Update.md). Hide the prompt with `--no-auto-update` / `UME_NO_AUTO_UPDATE=1` or skip the check with `--no-update-check` / `UME_NO_UPDATE_CHECK=1`.

## Build from source

Requires stable Rust ([rustup.rs](https://rustup.rs)).

Linux (Debian/Ubuntu):

```bash
sudo apt-get install -y pkg-config libudev-dev libasound2-dev libx11-dev libxi-dev libgl1-mesa-dev
```

| Target | Command |
|---|---|
| Original fighters | `node scripts/fetch-fighters.mjs` (Node 20+; needs access to the private fighter repository, a build without them is M.U.G.E.N only, see [Content Pack](Content-Pack.md)) |
| Desktop | `cargo run --release` |
| Tests | `cargo test --workspace --release` |
| Web (PWA) | `rustup target add wasm32-unknown-unknown`, then `./scripts/build-web.sh` and `python3 -m http.server -d web/dist 8080` |
| Android | `cargo install cargo-apk --version 0.9.6 --locked`, then `cargo apk build -p ultimate-mugen --lib --release --target aarch64-linux-android` |
| iOS | `cargo install cargo-bundle`, then `cargo bundle --release --target aarch64-apple-ios` (macOS + Xcode) |

## Folder layout next to the executable

```
ultimate-mugen(.exe)
ultimate-mugen.cfg        settings saved by the menu
mugen/
  chars/<name>/<name>.def M.U.G.E.N characters
  stages/<name>.def       M.U.G.E.N stages
  <anything>.zip          zipped packs (characters or stages)
```

The `mugen/` folder is searched in this order: `UME_MUGEN_DIR`, the current directory, next to the executable, and two levels above it.

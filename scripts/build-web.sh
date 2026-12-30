#!/usr/bin/env bash
# Build the browser/PWA version into web/dist (serve it with any static HTTP server).
set -e
cd "$(dirname "$0")/.."
FIGHTERS="${UME_FIGHTERS:-on}"
if [ "$FIGHTERS" = off ]; then UME_CARGO_FLAGS="--no-default-features --features builtin-stages ${UME_CARGO_FLAGS:-}"; else node scripts/fetch-fighters.mjs --optional; fi
cargo build --profile web --target wasm32-unknown-unknown ${UME_CARGO_FLAGS:-}
mkdir -p web/dist
wasm-bindgen --target web --no-typescript --remove-name-section --out-dir web/dist target/wasm32-unknown-unknown/web/ultimate-mugen.wasm
cp web/ui.css web/motion.css web/preflight.js web/gamepad.js web/vpad.js web/market.js web/market-ask.js web/manifest.webmanifest web/icon.svg web/sw.js web/offline-data.js web/install.js web/icon-192.png web/icon-512.png web/assets.js web/image-decode.js web/online.js web/dist/
# the JS glue and the wasm are a matched pair: both are fetched as ?v=<build>, so a cache can never mix two builds
BUILD="${UME_BUILD_ID:-$(git rev-parse --short HEAD 2>/dev/null || echo dev)-$(date +%s)}"
SIGNAL="${UME_SIGNAL_URL:-}"
if [ -n "$SIGNAL" ] && ! printf '%s' "$SIGNAL" | grep -Eq '^wss://[A-Za-z0-9.-]+$'; then echo "UME_SIGNAL_URL must look like wss://host" >&2; exit 1; fi
sed -e "s/__BUILD__/$BUILD/g" -e "s#__SIGNAL__#$SIGNAL#g" web/index.html > web/dist/index.html
mkdir -p web/dist/assets/ui
cp assets/ui/arcade-*.png web/dist/assets/ui/
mkdir -p web/dist/assets/stages
cp assets/stages/*.png web/dist/assets/stages/
cp -R assets/stages/animation web/dist/assets/stages/
mkdir -p web/dist/assets/stages/thumbs
cp assets/stages/thumbs/*.png web/dist/assets/stages/thumbs/
mkdir -p web/dist/assets/stages/story
cp assets/stages/story/*.png web/dist/assets/stages/story/
for map in eclipse finale void storm caldera ghost_deck skyfall whiteout moonless mirage toll bloom court; do
  mkdir -p "web/dist/assets/stages/$map"
  cp "assets/stages/$map"/*.png "web/dist/assets/stages/$map/"
done
mkdir -p web/dist/assets/arena3d
cp assets/arena3d/*.glb web/dist/assets/arena3d/
rm -rf web/dist/assets/chars
if [ "$FIGHTERS" != off ] && [ -d assets/chars/sprites ]; then cargo run --release -p ume-devtools --bin ume-tools -- pack-sprites web/dist; fi
echo "OK: web/dist  (ex.: python3 -m http.server -d web/dist 8080)"

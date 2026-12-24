#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
bodies="$1"
library="$2"
out=assets/fighters3d
for id in alvor vespera; do
  mkdir -p "$out/sprites/$id"
  python3 tools/roster3d/kit.py "tools/arena3d/kits/$id.json" "${library%.glb}.motion.json" "$out" "$out/sprites/$id"
  python3 tools/arena3d/clips/borrow.py "$bodies/$id.glb" "$library" "$out/sprites/$id/model.json" "$out/sprites/$id/model.glb"
done

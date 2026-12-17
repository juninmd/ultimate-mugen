---
name: ume-sprite-animation-craft
description: >-
  Upgrade and author fighting-game pixel-art sprites and multi-frame animations for Ultimate MUGEN
  fighters using empirical principles dissected from BlackWidow_UMF (juninmd/mugen-assets): frame
  budgets, startup/active/recovery curves, silhouette economy, axis/floor anchoring, VFX layer
  separation, and per-character PR verification. Use when adding new combat sprites or polishing
  animations on existing native umf/2 fighters.
---

# Sprite & Animation Craft (BlackWidow_UMF Standard)

Turn existing `umf/2` fighters into responsive, readable 2D fighting-game characters with distinct move silhouettes and arcade-grade animation pacing. Derived directly from dissecting `juninmd/mugen-assets/umf/BlackWidow_UMF` (978 sprites, 256 animations, 221 states, 43/43 moves identical to M.U.G.E.N, plus native UMF extensions).

| Need | Use instead |
|---|---|
| Create a brand-new original fighter from scratch | `ume-fighter-forge` |
| Port a M.U.G.E.N zip 1:1 (`tools/mugen2umf`) | `mugen-to-ume-migrator` |
| Dissect a third-party M.U.G.E.N character | `mugen-dissector` |
| Capture screenshots/GIFs for PR evidence | `ume-media-capture` |

## 1. Empirical Principles from BlackWidow_UMF

### Frame Budgets & Timing Curves (60 Hz ticks)

| State / Move Class | BlackWidow Action(s) | Frames | Startup | Active | Recovery | Native UMF Target |
|---|---|---:|---:|---:|---:|---|
| Idle | `0` | 21 (7t) | — | — | — | 3–4 breathing frames (`idle0..3`) |
| Walk Fwd / Back | `20`, `21` | 10–12 (5t) | — | — | — | 6 stride frames (`walk0..5`) |
| Run / Backdash | `100`, `105` | 6 (5t) / 9 (4t) | — | — | — | 4 distinct frames (`run0..3`) |
| Light Normals (`jab`, `lkick`, `cjab`, `clk`, `ajab`) | `200`, `230`, `400`, `430`, `600`, `630` | 3–7 | 3–4t | 3–5t | 5–15t | Anticipation (2–3t) -> Active (3–4t) -> Follow-through (4–6t) -> Idle |
| Medium / Command Normals (`strong`, `lunge`, `launcher`) | `210`, `240`, `410`, `440`, `610`, `640` | 5–9 | 6–8t | 6–8t | 10–15t | Crouch/Windup (2–3t) -> Prep (3t) -> Active (5–6t) -> Hold (4–5t) -> Recovery |
| Heavy / Sweep / Overhead / Dive (`hkick`, `sweep`, `slide`, `overhead`, `divekick`) | `220`, `250`, `420`, `450`, `620`, `650` | 5–9 | 9–11t | 3–10t | 9–15t | Clear telegraph (3–6t) -> Peak impact (4–12t) -> Recovery/Land (3–6t) |
| Specials & Supers | `1000`–`3100` | 6–12 | 6–20t | 4–12t | 8–18t | Distinct activation -> Release hold (8–14t) -> Recovery |

### Five Structural Rules Observed in BlackWidow_UMF

1. **Four-phase combat arc:** Never jump straight from idle to an active hit frame. Every attack reads as **Anticipation -> Peak Extension (Hit) -> Follow-Through -> Recovery**. Hitboxes (`hit` / `clsn1`) never sit on frame 0.
2. **Silhouette economy:** Transitions (`crouchStart`/`crouchEnd`, `guardStart`/`guard`), EX variants, and projectile speed variants smartly reuse frames, while every distinct combat role (`slide`, `launcher`, `overhead`, `divekick`, `lunge`, `sweep`, `kido`/`special`, `ultimate`, `taunt`) owns its own unmistakable silhouette sprite.
3. **Strict floor-line & axis anchoring:** Every sprite in `meta.json` anchors `[axisX, axisY]` at the ground contact point between the feet (`axisX: 200.0`, `axisY` matching `01_idle`, constant `refHeight`). Low moves (`slide`, `sweep`) shrink target body height (~245–275 px on a 400x400 canvas) rather than floating or stretching.
4. **VFX separation:** BlackWidow separates energy bursts, sparks, and projectiles into dedicated sprite groups (`6000+`, `8000+`, `10000+`) with additive blending (`"blend": "A"`). Keep painted character-attached arcs tight to the limb/weapon so hurtboxes stay faithful to the body, and drive large projectiles/auras through UMF `fx` / `projectile` definitions.
5. **No inline fallback traps:** Never leave inline pose objects `{ "pose": { ... } }` without a `"sprite"` key, and never leave a PNG out of `meta.json`.

## 2. Per-Character Upgrade Workflow (One PR per Character)

1. **Audit move reuse:** List `moves[].anim` in `assets/chars/<id>.json` and identify moves sharing `strong`, `hkick`, `sweep`, `akick`, or generic `02_attack1`/`03_attack2`/`04_special`. High-value targets:
   - `slide0.png` (low sliding kick — separates `slide` from `sweep`)
   - `launch0.png` (upward launcher — separates `launcher` from `strong`)
   - `overhead0.png` (downward overhead chop/slam — separates `overhead` from `hkick`)
   - `dive0.png` (diagonal air dive — separates `divekick`/`falcondive` from `akick`)
   - `lunge0.png` (stepping lunge/shoulder — separates `lunge` from `strong`)
   - `ult0.png` (signature Ultimate climax pose — separates `ult_*` from recycled supers)
2. **Generate sprites anchored to `01_idle.png`:** Pass `assets/chars/sprites/<id>/01_idle.png` as reference image to `generate_image` (`1:1`, pure `#FFFFFF` background, facing right, full body visible, crisp pixel-art outlines, no UI/text/floor shadow).
3. **Normalize to 400x400 RGBA:** Flood-fill near-white background (`rgb >= 235`) from canvas edges to transparent (preserving white clothing/highlights inside outlines), crop to opaque bbox, rescale with `Image.Resampling.NEAREST` to the pose's target height (`~358` standing, `~250-275` slide/sweep, `~300-315` dive), paste horizontally centered (`200 - nw // 2`) with feet pinned to `01_idle`'s `axisY`.
4. **Register in `meta.json` & wire multi-frame `anims`:** Add each new stem to `assets/chars/sprites/<id>/meta.json` with `01_idle`'s `axisX`, `axisY`, and `refHeight`. Create dedicated animations in `assets/chars/<id>.json` following the 4-phase arc and point the corresponding `moves[].anim` entries to them.
5. **Canonicalize & verify every gate:**

```bash
node scripts/umf2-migrate.mjs assets/chars
node --test scripts/umf-schema.test.mjs scripts/umf2-migrate.test.mjs
cargo test -p ume-native --release
cargo test -p ume-engine --release --test it native_quality_bar::
node scripts/file-size.mjs && node scripts/crate-boundaries.mjs
./scripts/build-web.sh
WEB_SMOKE_SHOTS=docs/evidence/<branch>/shots NODE_PATH=./node_modules node scripts/web/smoke.js web/dist
```

6. **Inspect & open PR:** Visually inspect the processed PNGs and the web smoke screenshots, commit to `feat/<id>-new-sprites`, push, and open one PR per character referencing the visual evidence directory.

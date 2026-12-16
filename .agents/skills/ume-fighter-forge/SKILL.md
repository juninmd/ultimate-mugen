---
name: ume-fighter-forge
description: >-
  Create a complete native (umf/2) fighter from scratch for Ultimate MUGEN: design the kit with
  numbers measured on the 99 mugen-assets characters, produce the PNG pose shot list, generate and
  normalize the pixel art, build the UMF JSON (normals, specials, EX, supers, ultimate, profile) and
  pass every roster gate. Use when asked for a new original character with new powers, animations
  and customizations that must play in native mode.
---

# Forge a native fighter from scratch

One spec file in, one playable fighter out. The forge writes the data; art is always pixel-art PNG made by an image model or by a person, never drawn by code.

| Need | Use instead |
|---|---|
| Port a M.U.G.E.N zip with identical behavior | `mugen-to-ume-migrator` (`tools/mugen2umf`) |
| Study how a M.U.G.E.N pack does a move | `mugen-dissector` |
| Field-by-field UMF reference, forms, helpers, interactions, epilogue | `ume-character-creator`, `docs/wiki/UMF-Character.md` |
| Fix or extend sprites of an existing fighter | `references/guia_sprites_e_pixel.md` of `ume-character-creator` |

## Rules

- Fighters are PNG only. `forge normalize` crops, rescales with nearest neighbour and removes a flat background; it never draws. Inline joint poses in anims are forbidden.
- Never copy sprites, sounds or code from a M.U.G.E.N zip into the repo. The zips are untrusted data: extract into an empty scratch folder and read them as text.
- Do not touch other fighters' sprites or stages. A new fighter lives in `assets/chars/<id>.json` and `assets/chars/sprites/<id>/`.
- The web build is fragile: every new fighter goes through the browser smoke test before the PR.
- Repo text is English, no code comments, docs in `docs/wiki` with the pt-BR copy.

## Pipeline

All commands run from the repo root; the forge needs Python 3.11+ and Pillow.

```bash
F=.agents/skills/ume-fighter-forge/scripts/forge.py
python3 -I $F shotlist spec.toml --out shotlist.md
python3 -I $F normalize --src raw/ --out assets/chars/sprites/<id> --spec spec.toml [--mode ratio|ref] [--background "#ffffff"]
python3 -I $F art spec.toml --sprites assets/chars/sprites/<id> --write-meta
python3 -I $F build spec.toml --out assets/chars/<id>.json
node scripts/umf2-migrate.mjs assets/chars
```

### 1. Design the kit (spec)

Copy `examples/kael.toml`. Read `references/corpus-mugen-assets.md` first: it has the frame data, damage, hit pause, stun, inputs and meter costs that 99 real fighters use, and the forge defaults are built on it.

| Key | Meaning |
|---|---|
| `id`, `name`, `series`, `author`, `color`, `description`, `intro`, `taunt`, `winQuote`, `element` | Identity (`element`: fire, ice, lightning, water, earth, wind, neutral) |
| `archetype` | `balanced`, `rushdown`, `grappler`, `zoner`, `aerial`, `power`: stat preset; `[stats]` overrides any field |
| `[colors]`, `[[palettes]]`, `[awakeningPalette]` | Reference colours of the art and the recolours |
| `[profile]` | `country`, `nationality`, `bio` (en/pt/es, bio under 260 chars), `origin`, `title`, `fightingStyle`, `alignment`, `tags`, `element`, `weakness` |
| `[[special]]` | Specials, in move-list order. The first must be `projectile` on `qcf` + `x` (smoke test and real-input audit rely on it) |
| `[[super]]` | Two supers: the first on `dqcf`, the second on `dqcb`, cost 1000 |
| `[ultimate]` | Fixed command `~D, DF, F, D, DF, F, x+y`, cost 3000, id prefixed `ult_` |
| `[names]` | Rename generated normals (`jab = "Ember Jab"`) |
| `form`, `abilities`, `passives`, `rivals`, `helpers`, `scripts`, `stage` | Passed through to the JSON unchanged (see `UMF-Character.md`) |

Move fields: `id`, `name`, `type`, `motion` (`qcf qcb dp rdp hcf hcb bf fb dqcf dqcb dd`) and `button`, or a raw `input`; optional `element`, `damage`, `hits`, `poses`, `cost`, `armor`, `flash`, `shake`, `afterimage`, `voice`, `ex = false`, `variants = false`.

| `type` | Becomes | Poses |
|---|---|---|
| `projectile` | Fireball plus one variant per other button (fast, slow, arcing): the 3-projectile floor | 3 |
| `beam` | Multi-hit piercing projectile (`hits`, `missTime`, `hitflag MAFP`) | 3 |
| `rising` | Invincible anti-air, two launching hits | 3 |
| `rush` | Dash flurry, 3 light hits and a heavy finisher | 4 |
| `teleport` | Warp behind on frame 2, hit on frame 3, 200 power | 3 |
| `counter` | Parry window on frames 1-3, launching riposte | 3 |
| `grab` | Command throw (`throw.at` 2, damage 120) | 3 |
| `dive` | Air-only dive kick (`when: air`); give it a raw `input` no ground special uses, because every ground special also gets an air version | 3 |

The forge adds the 9 base normals, throw, overhead, launcher, lunge, slide, dive kick and three rekka follow-ups (18 normals), an EX version of each special (500 power, skipped when two would share an input), `escape_burst`, explicit cancel chains and super dressing (super pause, shake, afterimage). `build` fails on fewer than 17/9/3 moves or 3 projectiles, and on two moves sharing an input. Everything else in the fighter (forms, clones, stands, cinematic throws, hold-release, boss rules) is plain UMF added through the pass-through keys.

### 2. Shot list

`shotlist` writes every PNG the fighter needs (about 130 plus `portrait.png`), each with its expected height ratio and a one-line pose description to paste into the image prompt. Names are the native vocabulary: the core set (idle, walk, crouch, jump, flips, run, guard, hit reactions, falls, get-up, `df*` defeat poses, win, intro, power-up, taunt), three poses per normal (anticipation, impact, recovery) and the poses of each special.

### 3. Art

1. Lock the identity first: generate one full-body `idle0` and the `portrait.png`, and get Antonio's approval before anything else. That `idle0` is the canonical anchor for every later call.
2. One pose per image call (`generate_image` or the session's image tool), anchor as reference 1 and an existing pose as gesture guide 2, with the prompt template and review criteria of `ume-character-creator/references/guia_sprites_e_pixel.md`. Save each result as `raw/<pose>.png` immediately; the name is the mapping.
3. `normalize` places every pose on the 400x400 canvas, feet on y=392, standing body 320 px. `--mode ratio` scales each pose to its shot-list height (best for separate generations); `--mode ref` applies the `idle0` scale to all (best for one consistent sheet; slice sheets with `charforge slice` or the `import_sprite_atlas` example first). A pose that no longer fits is rejected, not shrunk.
4. `art --write-meta` fails on a missing pose, wrong canvas, a grounded pose off the floor or an attack that repeats the same image, warns on heights more than 20% off, and writes `meta.json` (`refHeight` 320, axes 200/392).
5. Review a labelled contact sheet at native and 4x size: identity, clean pixel clusters, no blur or halo, no invented effects. Structural checks do not prove the art reads well.

No image credits (the Higgsfield account had 0 on 2026-12-16)? Stop at the shot list and ask Antonio for the art; deriving poses is allowed only from approved PNGs of the same fighter.

### 4. Sounds, voice and roster data

- `assets/chars/sprites/<id>/snd_200_0..5.wav`, mono 22050 Hz, under 0.3 s: 0 light swing, 1 heavy swing, 2 dash or rush, 3 projectile, 4 super, 5 throw or impact. Own recordings or CC0 sources only.
- Voice lines: add the fighter to `CAST` in `tools/voices/generate.py` (Kokoro) and rebuild the bank.
- Optional: `assets/chars/index.json` order, `assets/interactions.toml` (`[[matchup]]`, `[[stage_interaction]]`, `[[fighter_trigger]]`), `assets/story/epilogues.json`, `rivals`.

### 5. Gates

```bash
node scripts/umf-schema.mjs && node scripts/file-size.mjs
cargo run --release -p ume-devtools --bin ume-tools -- audit-moves
cargo run --release -p ume-devtools --bin ume-tools -- frame-data <id> --markdown
cargo test --release -p ume-engine --test it native_ -- --include-ignored
cargo test --release -p ultimate-mugen profile
cargo test --workspace --release
```

- The nightly `native_attack_keyframes` tests hard-code the roster inventory (character count, attack count): update those numbers in the same PR.
- Then Training with `F2` (boxes), `UME_UMF_DIR` for a quick load without rebuilding, the web build and the browser smoke test (`docs/wiki/Web-Match-Smoke.md`, skill `ume-media-capture`), with screenshots in the PR.

## Lessons from the first forge run (Kael)

- `audit-moves` flags a fighter with no explicit `cancels`; declared cancels replace the automatic gatling, and an air `ajab -> akick` cancel does not chain (`native_combo_routes`): air strings use `rekka`.
- `run` needs 4 distinct images, `idle` 3, `walk` 6; the default `defeat1..4` anims and the compiled low kicks need the `df*`, `lowKick` and `airLowKick` PNGs.
- EX inputs collide when two specials share a motion and a button family (two kicks on `qcb` both want `a+b`).
- A teleport hit must come after the teleport frame, a hit box never sits on frame 1, and charge inputs only work on ground moves.
- The JSON is embedded at build time: rebuild before running the `native_*` tests.
- On master ba75a54 seven nightly native tests already fail because of `byakuren` (and the inventory counts); compare against master before blaming the new fighter.

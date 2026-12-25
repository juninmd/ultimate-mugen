# 3D fighters

Status: shipped behind the Cargo feature `model3d`, on by default. Rollback: remove `model3d` from `default` in the root `Cargo.toml`; the game then draws the 2D donor sprites and hides the 3D category.

## Principle

The simulation stays 2D. Hitboxes, physics, state machine and rollback never read the model. A 3D fighter is a complete UMF fighter, with its own moves, boxes, sounds and voice, whose drawing is replaced by a GLB model, so a 3D fighter fights a 2D one with the same rules. Light mode (`lite::scale() < 1`) draws the model with one sample per pixel.

## Pipeline

1. `Model::from_glb` parses a `.glb` (own parser over `serde_json`, PNG textures through `png`): nodes, skins, meshes, materials, animations.
2. `StateMap` (JSON) maps native anim names (`anims`) or MUGEN state ranges (`states`) to a clip, loop flag, speed and `start` (seconds into the clip where the move begins, default 0). A looping clip with a negative speed plays backwards.
3. The pose is a pure function of `anim_no`/`anim_elapsed` (or `stateno`/`statetime`), skinned on the CPU, so it is rollback safe. The fight draws the pose of the end of the tick (`end_of_tick` in `src/model3d/pose_pick.rs`), so the hit stop freezes on the strike: time a clip so the weapon is in front `n + 1` ticks after the start when the hit frame opens at tick `n`.
   - In the fight, `src/model3d/fade.rs` blends the last pose of the previous clip into the new one over 4 ticks (`Model::pose_blend`), so an interrupted move, a chained hit or a hit reaction no longer snaps in one frame. It only remembers the previous clip per fighter slot to draw; the simulation never reads it, so rollback stays safe.
4. `Model::project` uses an orthographic camera on the fight plane, flat Lambert shading and back-to-front triangles, drawn through `ume_shell::quad::draw_mesh` batched by texture. No GPU pipeline change.

## In the game

- `src/model3d.rs` is the facade (`draw`, `draw_fit`, `is_3d`, `portrait`); `src/model3d/specs.rs` finds the models, embedded or imported.
- Fight: one line in `render.rs`. Select, versus and results panels: `draw_fit` inside `draw_char_fit`. Tiles and loading use `portrait`.
- The select screen has a `3D` category.
- The awakened form swaps to the second model (Ichigo: Hollow Total).
- `src/model3d/aura.rs` draws the 3D-only effects: the `AfterImage` trail as additive tinted copies of the current frame (crimson Shunpo, gold Sonido in Hollow form) and a reiatsu barrier in front of the fighter in guard states (120-155) that flashes on guard hit (150-155).

## Cloth

`springs` in `model.json` lists bone chains by node name (`chains`, root first) with `stiffness`, `damping`, `gravity` and `inertia`. `ume_model3d::Springs` keeps each chain point as a Verlet particle pulled toward the animated pose, keeps bone lengths, and turns each bone toward its particle; `inertia` scales how much the fighter's own movement on the stage drags the chain behind. `src/model3d/cloth.rs` runs it once per game tick per fighter slot, restarts it after a time jump (round start, rollback), and never feeds the simulation. A model with no `springs`, or whose names do not match (the Hollow form), draws as before. Ichigo uses it for the five coat panels.

## Sword trail

`blade` in `model.json` describes the edge of the weapon: `node` (the bone or mesh node that holds it), `from` and `to` (two points of the edge in the space of that node, `to` is the tip) and `color`. During an attack `src/model3d/trail.rs` samples the same clip up to 6 ticks back and fills the area that the edge crossed, light and fading with age; a slow blade leaves nothing. It is a pure function of the clip and the tick, so it needs no memory and stops with the hit stop. The low quality mode that turns off afterimages also turns it off. A model without the node (another form, with no sword) has no trail.

## Files

The zip of a 3D fighter adds these files to `sprites/`. Any fighter that has them is drawn in 3D, imported ones included; no Rust change is needed.

| File | Content |
|---|---|
| `model.json` | `height` and `awakenedHeight` in stage pixels, plus the clip map (`fallback`, `anims`, `states`) and optional `springs` (see Cloth) and `blade` (see Sword trail) |
| `model.glb` | The model |
| `model_awakened.glb` | Optional second model for the awakened form |
| `model_portrait.png` | Portrait for tiles and loading |

In the [3D Arena](Arena-3D.md) the same model is drawn at full resolution. `model.json` may carry `look` with the colors `glow`, `rim`, `outline`, `cloth` and `clothEdge` (hex) for it.

The 3D fighters are zips in the fighter repository. Each one needs no other fighter: the zip carries everything it uses.

## Asset tools

`tools/retarget` (Python, stdlib only):
- `retarget.py <clips dir> <source.glb> <out.glb> <rig>` bakes the clips listed in `clips.json` onto a rig from `rigs.json`.
- `autorig.py <mesh.glb> <clips dir> <out.glb>` fits a skeleton and skin weights to an unrigged mesh.
- `keyposes.py <in.glb> <out.glb> <rig>` bakes the hand-keyed clips of `keyposes.json` (Bankai stance, three-hit sword string, Getsuga wind-up, charge and release, Juujishou cross, Shunpo, Cero, guard, pointing win pose). A pose sets hips offset, torso/chest/head yaw-pitch-roll and limb directions as `[azimuth, elevation]` in character space (0 = toward the rival, +90 = his left); `bladeR` is solved by `blade_solve.py` into the wrist rotation that aims Zangetsu, and `keys_<rig>` overrides a clip for one rig (the Hollow fires Cero from the horns). Feet stay on the floor automatically. `cloth` (0 to 1) in a pose makes loose cloth turn with the body part that leads it: leave it out for a standing pose, where cloth hangs, and use 1 for a lying one. Clips are baked at 60 fps (`FPS` in `retarget.py`), so short keys such as a 0.04 s wind-up are not skipped. Re-run on both GLBs after editing; the script is idempotent.
- `motion.py` is the motion layer that `keyposes.py` runs on every hand-keyed clip, so poses don't all land on the same frame: the chest trails the hips by 2 frames, the head by 4, the left arm by 3 and the sword arm by 1; a damped spring (`OMEGA` per body part, `ZETA` 0.5) adds a small overshoot and settle; clips whose first and last key are the same pose loop seamlessly and get a slow breath on the chest, head and free arm. Hips and legs are left alone so the feet don't slide. `keyposes.py ... --stiff` bakes without it (the old output, byte for byte).
- `grip.py <in.glb> <out.glb> <rig>` closes the hands of a rig that has a `grip` entry in `rigs.json`: each right-hand finger chain turns about the sword handle axis by the angle that keeps it on the handle surface (radius read from the sword mesh plus `pad`), and the left hand gets `relax` of that curl. It writes the finger rest rotations, which no clip animates, so it costs no animation data and is idempotent. Run it after `keyposes.py` on `model.glb` (`ichigo3d`); the Hollow rig has no `grip`.
- Contact sheet of clips: `cargo run --release -p ume-model3d --example clip_sheet -- <model.glb> <out.png> Clip1,Clip2 <frames>`.
- Portrait: `cargo run -p ume-model3d --example portrait -- <model.glb> <states.json> <out.png>`.
- Voices: `tools/voices/generate.py <id>` writes the voice files of that fighter.

## Fighters built on ready-made clips

`tools/retarget/library_rig.py` and `tools/roster3d` build a fighter whose skeleton and clips come from the same library, so nothing is retargeted and no pose is keyed by hand. The library is Quaternius' Universal Animation Library 1 and 2 (CC0); both have the same rest pose. Unzip the two packs into one folder, and `npm i --no-save three@0.188 meshoptimizer@1.3` before step 2.

1. `python3 tools/retarget/library_rig.py <packs> <bare.glb> --bare` merges the clips listed in `library.json` into one GLB. It also writes `<bare>.motion.json`: the travel of each clip, taken out of the root bone.
2. `node tools/roster3d/build.mjs <bare.glb> <out dir>` simplifies the body, colours it by bone region and adds mask, gear, cloth and blade. It writes the base and the awakened model. `python3 tools/roster3d/pack.py <glb>...` then compacts them.
3. `python3 tools/roster3d/kit.py <kit.json> <bare.motion.json> <out dir>` writes the UMF file and `model.json`. The kit is laid over `base.json`, the neutral frame data, body boxes and move timings that every 3D fighter starts from, so the UMF file it writes depends on no other fighter. The result still lacks the sounds and the voice: list `snd_200_*` and `snd_210_*` in `meta.json`, and run `VOICE_CAST=<voices.json> tools/voices/generate.py <id>`. `timing.json` marks where each strike starts, lands and ends inside its clip. From those marks come the frame data, the `start` of the clip and the velocity of the move, which follows the travel curve so the feet do not slide.

Three fighters are made this way, and one of them uses the `owl` shape of [Effects](Effects.md). Their kits live in the fighter repository, next to the zips.

## 3D stage: Airport

`airport3d` ("3D Airport — Sunset") is a live 3D backdrop behind the same `model3d` feature, so dropping the feature removes the stage with no other change.
- `assets/model3d/airport.glb` (128 KB) is generated by `python3 tools/airport/build.py <out.glb>` (stdlib only): airliners, terminal with jet bridges, control tower, runway, hills, clouds and sun. No third party art; vertex colors per material, `emissiveFactor` marks unlit lights and the sun.
- Clip `ambient` (40 s loop): one jet lands on the far runway, one taxis across the apron, a baggage tug crosses the stand.
- `Model::project_scene` (`crates/model3d/src/perspective.rs`) is the perspective projector: near-plane clip, flat Lambert, per-vertex distance fog, gradient sky. It feeds the same z-buffer `Raster` used by the fighters.
- `src/model3d/airport.rs` renders 480x270 (320x180 in lite mode) at 30 Hz into one texture that fills the stage rect; the 2D parallax scroll of illustrated stages still applies. Lite "backdrop off" shows a still of the same scene.
- Measure: `cargo run --release -p ume-model3d --example airport -- assets/model3d/airport.glb out.png 480 270 1`.

## Ichigo moves

Jumps: `D, U` or `U, U` super jump (also in the air), two air jumps, three air dashes. Specials: Getsuga Tenshou (`~D, DF, F, x`), charged Getsuga (`~D, DB, B, y`, hold `y`; 45 ticks for the max wave), Shunpo (`~D, DB, B, b`, Sonido trail in Hollow form), Shunpo Rush, Hollow Cero (`~D, DB, B, a`, hold `a`; 40 ticks for the big beam), Getsuga Juujishou, Kuro Getsuga, Hollow Rampage; Hollow Total adds Cero Oscuras. Charges use the `holdRelease` move field (see [UMF character](UMF-Character.md)).

## Credits

The fighter's credits are in `ATTRIBUTION.md` inside its zip; the airport's are in `assets/model3d/ATTRIBUTION.md`.

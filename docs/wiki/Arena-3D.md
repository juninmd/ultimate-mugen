# 3D Arena

**English** · [Português (BR)](pt-BR/Arena-3D.md)

`3D Arena` in the main menu is a mode of its own: two 3D fighters in a round ring, moving freely in depth, seen by a 3D camera. It has its own rules and does not use the 2D fight plane, so nothing here changes the other modes.

- **Ring:** *Eye of the Tide*, a disc over the sea with six pillars. A pillar falls after two waves, one special, or a fighter thrown against it, who takes extra damage.
- **Fighters:** **Alvor**, automaton of the first tide (special *Breaking Tide*), and **Véspera**, automaton of the last sun (special *Last Ember*). They live only in this mode and are not in the 2D roster.
- **Match:** first to two rounds of 90 seconds. The rival can be Training (never runs out of time or life), Easy, Normal or Hard.

## Controls

Directions follow the camera: up walks toward the rival, left and right circle around it.

| Action | Keyboard (default) | Gamepad | Touch |
|---|---|---|---|
| Strike, up to three in a row | `Q` | X | GOLPE / HIT |
| Heavy, breaks guard | `W` | Y | FORTE / HEAVY |
| Wave (energy) | `S` | B | ONDA / WAVE |
| Jump | `A` | A | PULO / JUMP |
| Dodge, hold to run | `E` | RB | ESQ. / DODGE |
| Guard, a late press is a perfect guard | `D` | LB | DEF. / GUARD |
| Special (full energy) | `V` | RT | ESP. / SPEC. |
| Switch camera | `T` | Select | CÂM. / CAM. |

The keys are the ones of player 1 in *Controls*, so a rebind also applies here. `Esc`, `P`, `Enter` or Start pauses.

**Two cameras.** *Behind the fighter* and *Side*. The starting one is picked before the fight and the camera button switches it at any moment.

## Code

| Path | Responsibility |
|---|---|
| `crates/arena3d` | Rules, moves, CPU and match flow (`World`, `Bout`). Pure Rust, seeded, no GPU |
| `crates/arena3d-view` | Animation, cape cloth, blade trail, sparks, cameras, reactions. Turns a `Bout` into a `Scene` |
| `crates/render/src/scene3d` | The GPU pass: depth buffer, one shadow map, cel shading, water, glow. Runs before the 2D batch (`ume_shell::quad::set_backdrop`) |
| `src/app/arena3d/` | Setup screen, HUD, pause, result, sounds |
| `assets/arena3d/` | Three GLB files and two portraits, 1.6 MB. Embedded on desktop, fetched when the mode opens on the web |
| `tools/arena3d/` | Builds the GLB files |

- The mode sits behind the feature `model3d`, on by default. Without it the menu entry says the build comes without the arena.
- Link straight to it on the web with `?tela=arena3d`.
- Low graphics (*Lite*) turns off shadows and edge smoothing here too, and *Reduce motion* drops the camera shakes and the special close-up.
- Art rule: fighters of the 2D roster stay PNG only. These two are 3D models because the mode was asked for in 3D.

## Add a fighter

1. Export a GLB with the skeleton of the Quaternius Universal Animation Library. Clips are shared: only `alvor.glb` carries them.
2. Add a `Hero` in `crates/arena3d-view/src/looks.rs` (colours, glow, name) and its file in `Kit::read`, `crates/content/build.rs` and `src/app/arena3d/assets.rs`.
3. Give it a special name and a title in `src/app/arena3d/calls.rs`.

Rebuild the current files: unpack both library packs as `a1.glb`, `a2.glb` and the second body as `f.glb`, then run `python3 tools/arena3d/clips/build_glb.py <packs> <work>`, `npm i three`, `node tools/arena3d/fighters.mjs <work> assets/arena3d` and `node tools/arena3d/arena.mjs assets/arena3d`. The output is byte for byte the same.

## Tests

- `cargo test -p ume-arena3d` for the rules and `cargo test -p ume-arena3d-view` for the view.
- `cargo run --release -p ume-arena3d-view --example snapshot -- <dir>` renders stills without a window.
- `UME_SHOTS_ONLY=arena3d ultimate-mugen --shots <dir> --mute` captures the menu, the setup and a match, and prints the frame cost.
- `node scripts/web/arena3d-smoke.js web/dist` plays a whole match in Chromium.

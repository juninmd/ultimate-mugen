# 3D Arena

**English** · [Português (BR)](pt-BR/Arena-3D.md)

`3D Arena` in the main menu is a normal fight on a round ring seen by a 3D camera. The whole roster can enter: 3D fighters, the original fighters and any imported M.U.G.E.N one, on either side. The match runs on the same engine as the other modes, so commands, cancels, projectiles, helpers, supers and awakenings are the fighter's own.

- **Ring:** *Eye of the Tide*, a disc over the sea with six pillars. Pillars only decorate: one sinks when a fighter comes close.
- **3D fighters:** the menu opens on **Alvor** (water) and **Véspera** (fire). Ichigo and every other fighter with a [3D model](Model3D.md) also move as models. They are in the normal roster and fight in the 2D modes too.
- **Sprite fighters:** drawn as cards that stand on the floor and always face the camera, with their shots and effects at the right depth. A small M.U.G.E.N fighter grows to stand beside a 3D one, up to 2.2 times: sprite, hit boxes, speed and effects grow together, so his moves keep their proportions.
- **Circling:** both fighters always face each other. Moving sideways turns the line between them, a projectile keeps the line it was thrown on, and a side dodge gets out of it.

## Controls

Directions follow the camera.

| Action | Keyboard (default) | Gamepad | Touch |
|---|---|---|---|
| Close in, step back and circle | Arrows | Stick | Stick |
| Jump | `Z` | R2 | PULO / JUMP |
| Side dodge | `X` | R1 | ESQ. / DODGE |
| Guard | `C` | L1 | DEF. / GUARD |
| Switch camera | `F` | L2 | CÂM. / CAM. |

Attacks, specials, awakening and the shortcuts on `1` to `4` are the same as in every other mode. Keys can be changed in *Controls*: jump and dodge are the two *Walk (Story)* actions and the camera is *Tag*.

**Two cameras**, switched at any moment of the fight:

- *Behind the fighter*: up walks to the rival, left and right circle.
- *Side*: left and right walk along the line, up and down circle. Down and up still count for motions such as `↓ ↘ →`.

## Code

| Path | Responsibility |
|---|---|
| `crates/engine/src/ring3d.rs` | The ring inside `Match` (`Match::enable_ring3d`): the fight axis turns on the disc, sideways steps, dodge, ring edge, CPU footwork, sizes |
| `src/session/ring_input.rs` | Turns what the player sees into engine input |
| `src/render/ring.rs`, `src/render/projector.rs` | Sorts and draws sprites, shots and effects on cards |
| `src/ring3d/` | Camera choice, model fighters and the bridge to the view crate |
| `crates/arena3d-view` | Cameras, model poses to GPU joints, cape cloth, blade trail, pillars |
| `crates/render/src/scene3d`, `crates/render/src/card.rs` | The GPU pass (depth, one shadow map, cel shading, water) and projected cards |
| `src/app/arena3d.rs` | Menu entry, session set-up and hint |
| `assets/arena3d/arena.glb` | The ring. Embedded on desktop, fetched when the mode opens on the web |

- The mode sits behind the feature `model3d`, on by default. Without it the menu entry says the build comes without the arena.
- Web links: `?tela=arena3d` opens the fighter select, `?p1=alvor&p2=kaito&modo=arena3d` starts a fight.
- Low graphics (*Lite*) turns off shadows and edge smoothing here too, and *Reduce motion* drops the camera shakes and close-ups.

## Rebuild the models

Unpack both Universal Animation Library packs as `a1.glb`, `a2.glb` and the second body as `f.glb`, then:

1. `python3 tools/arena3d/clips/build_glb.py <packs> <work>`, `npm i three` and `node tools/arena3d/fighters.mjs <work> <bodies>` write the two bodies.
2. `python3 tools/retarget/library_rig.py <packs> <bare.glb> --bare` writes the clip library.
3. `tools/arena3d/roster.sh <bodies> <bare.glb> <kits> <out>` writes Alvor and Véspera from their kits. Kits and finished zips live in the fighter repository ([Content Pack](Content-Pack.md)).
4. `node tools/arena3d/arena.mjs assets/arena3d` writes the ring.

## Tests

- `cargo test -p ume-engine --test it ring3d` for the rules and `cargo test -p ume-arena3d-view` for the view.
- `UME_SHOTS_ONLY=arena3d ultimate-mugen --shots <dir> --mute` captures the menu, the select screen and a CPU fight, and prints the frame cost. `UME_ARENA3D_P1`, `UME_ARENA3D_P2` (end of a registry id, such as `ichigo3d` or `kfm.def`), `UME_ARENA3D_CAMERA=side`, `UME_ARENA3D_FRAMES` and `UME_ARENA3D_EVERY` choose what to record.
- `node scripts/web/arena3d-smoke.js web/dist` fights in Chromium with both cameras.

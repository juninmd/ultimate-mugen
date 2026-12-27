# Super Jump

[Português (BR)](pt-BR/Super-Pulo.md)

Press down, then up, and any fighter super jumps. It works the same for the original fighters, for UMF packs and for imported M.U.G.E.N characters, with nothing to declare.

| | Input |
| --- | --- |
| Straight up | down, up |
| Forward or back | down, then up with the direction held |
| Story mode | down, then the jump button |
| 3D arena, side camera | down, then the jump button |
| 3D arena, camera behind the fighter | step back, then the jump button |

Up has to come within 14 ticks (about a quarter of a second) of letting go of down. Holding up, or a slow second press, is still the plain jump.

## Reach

Height and distance grow together, from 3 to 10 times the fighter's own jump, with the *Strength* shown on the select screen (attack × life ÷ 1000).

| Strength | Reach |
| --- | --- |
| 50 or less | 3× |
| 80 | 4.4× |
| 100 | 5.3× |
| 150 | 7.7× |
| 200 or more | 10× |

To change the reach of one fighter, change its `stats.attack` or `stats.life`, or `data.attack` and `data.life` in the constants of an imported one. Gravity stays the same, so a jump 5 times higher lasts a little over twice as long.

## Rules

- Attacks and specials work in the air as in any jump. The climb ends as soon as the fighter attacks or gets hit.
- The air jump is only accepted once it would not brake the climb.
- A character that already brings a super jump of its own on the same input keeps its state, animation and effects and gains this reach.
- A character with a move on down, up and a button keeps it: a quick tap waits 6 ticks for the button before it becomes a super jump.
- A character that forbids jumping (`AssertSpecial NoJump`) does not super jump.
- Projectiles fired from up there are not removed by the height limit counted from the floor.

## Camera

The camera goes up with the jumper beyond the top of the stage, where the sky continues in the colour of the backdrop. An arrow at the edge points to whoever is out of view. `Match::sky_lift` is how far the picture went past the stage; `camera.y` never leaves the stage bounds, so scripts that read the camera see no difference.

Code: `crates/engine/src/super_jump.rs`, `crates/engine/src/super_jump/sky_camera.rs`, `src/render/high_sky.rs`, `src/render/off_screen.rs`. Tests: `cargo test -p ume-engine --test it super_jump::`.

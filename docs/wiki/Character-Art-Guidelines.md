# Character art guidelines: sprites, animation, hit boxes, effects

Summary of how 2D fighters are built (M.U.G.E.N / Ikemen GO practice) and how this engine applies it.
Sources: Elecbyte [AIR format](https://www.elecbyte.com/mugendocs-11b1/air.html) and
[collision box tutorial](https://www.elecbyte.com/mugendocs-11b1/tutorial2.html), community guides such as
[How to make a MUGEN / IKEMEN character](https://mugen.doomjoshuaboy.com/pages/how-to-make-a-character/).

## Sprites

- One consistent canvas per fighter and one **axis at the feet** on every frame. If the axis drifts, the fighter
  jitters or floats when switching between standing, walking and attacking.
- Native fighters: 400×400 RGBA canvas, axis `(200, 392)`, `refHeight` 320 (see [Sprite-Art-Standard](Sprite-Art-Standard.md)).
  `refHeight` is the scale: the same character must have the same height in every frame of a loop.
- A grounded pose (idle, walk, run, turn, land, get-up) must have its lowest opaque pixel on the axis row.
  Only intentional hops and aerial poses may leave the floor.
- Pixel art only: hard edges, no antialiasing, no glow baked into the body.

## Animations

- Timing lives in the animation data (ticks per frame). Fast frames 2-4 ticks, holds 6+; keep an attack as
  **anticipation, active and recovery** with distinct art for each.
- Loops (idle, walk, run) must close: last frame flows into the first with the same scale and floor line.
- Never put the attack box on the first frame: the hit would be instant and unblockable.

## Hit boxes

- `Clsn2` (hurt) is the default for the whole animation; `Clsn1` (attack) exists only on the active frames.
- Keep hurt boxes inside the attack reach so hits can trade.
- In native data a move's `hits[].at` is the 1-based frame whose entry carries `hit`; `ume-tools audit-moves` checks it.

## Effects

- Sparks and impact flashes are drawn above the fighters, usually additive, short (a few frames), and timed
  to the hit-pause so the flash lands on the contact frame.
- Effects are engine rendered; they are never baked into fighter sprites.

## Audit checklist (non-art, data only)

1. `ume-tools audit-moves` reports 0 problems.
2. Grounded poses: `bottom of opaque pixels - axisY` within 3 px of 0.
3. Loop frames: height of the figure (`opaque height * 100 / refHeight`) within about 10% of the idle pose.
4. Every attack animation has at least 3 distinct poses (anticipation, active, recovery). This needs art; the
   fighters that fall short are listed in the pull request that introduced this page.

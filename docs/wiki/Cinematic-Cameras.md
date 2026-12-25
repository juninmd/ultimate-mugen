# Cinematic cameras

The opening of every round, the knockout and the win pose run a short camera shot made of beats. The shot is a pure function of the match clock, so replays and rollback stay deterministic.

| Section | When | Default shot |
|---|---|---|
| `[[intro]]` | round 1, until the intro ends or is skipped | portrait of P1, glide to P2, pull back to both |
| `[[round]]` | from the ROUND call of round 2 on | both fighters, easing back to the play camera |
| `[[ko]]` | from a knockout until the win pose | both fighters, then the winner |
| `[[victory]]` | the win pose | the winner, slowly closing in |

The knockout flows into the win pose without returning to the play camera, and a short dark dip hides the jump to the next round. A time over or a draw has no knockout shot, and fights with more than two fighters keep the play camera.

- Framing: the camera centres the subject and keeps the feet near the bottom of the view. `zoom` is a wish: a tall fighter, a tall pose or a wide pair gets a smaller zoom so nothing is cropped. The stage edge still limits how far the camera travels.

- Beats live in `assets/cinematic.toml`. A copy named `cinematic.toml` next to the settings file replaces the sections it defines; an invalid file is ignored.
- Each beat: `subject` (`p1`, `p2`, `both`, `winner`), `duration` seconds, `ease` (`linear`, `in`, `out`, `in_out`, `back`), `glide` (seconds the camera takes to settle, 0.02 to 2, default 0.3), and `[from, to]` pairs for `zoom` (added to the stage zoom), `focus` (0 wide to 1 on the subject), `shake` (trauma), `sweep` (world px camera truck, gives background parallax) and, for 3D fighters only, `yaw` (orbit, radians), `pitch` (negative = low angle, positive = crane from above, radians), `lens` (0 to 0.6 perspective emphasis, nearer parts grow) and `detail` + `aim` (extra model zoom, 0 to 2 = up to 3x, rendered 1:1 in a sharper 640px window centred on a body height: 0 feet, 0.85 face, 0.6 sword arm).
- Values are clamped, so a bad file cannot break the view. `enabled = false` turns every shot off.
- Fighters without a 3D model get the same zoom and pan on their sprites; 3D fighters also orbit.
- The intro shot ends when the existing intro skip fires; Reduce motion disables zoom, pan, shake and orbit; the dark dip between rounds stays.
- Smoke: `node scripts/web/cinematic-smoke.js web/dist` (needs `bash scripts/build-web.sh`).

# Compatibility decisions

This page records the features the engine deliberately does not implement, so character and stage authors get a clear answer instead of a silent failure.

## Module state controllers

The Ikemen module/motif layer is triaged as a group. None of these is implemented yet; the compatibility checker reports them as unsupported controllers.

| Controller | Decision | Reason |
|---|---|---|
| `Storyboard` | Planned | Needs the screenpack/storyboard runtime; tracked with the screenpack work |
| `Dialogue` | Planned | Same runtime as `Storyboard` |
| `MatchRestart` | Planned | Needs the rules surface and a deterministic restart path |
| `LifebarAction` | Planned | Needs the `fight.def` lifebar renderer |
| `ChangeMovelist` | Planned | Needs a per-match move list; the debug move list is read-only today |
| `LoadFile` | Rejected by design | Characters run inside a deterministic match; disk reads from scripts are not allowed |
| `SaveFile` | Rejected by design | Same sandbox rule as `LoadFile` |
| `SaveState` | Rejected by design | No rollback snapshot in the engine; replaying the input stream is the supported path |
| `LoadState` | Rejected by design | Same as `SaveState` |
| `ShaderSet` | Rejected by design | Shaders are part of the engine renderer, not character content |

The `REJECTED_CONTROLLERS` list in `crates/engine/src/diagnostics.rs` is used by the load report: these names are marked `(rejected by design)` in the detail output, while the planned ones are simply unsupported.

## 3D stages

What is supported:
- **3D fighters** (UMF fighters drawn from a GLB, e.g. Ichigo 3D). The simulation stays 2D. See [3D fighters](Model3D.md).
- **3D stage** `airport3d` ("3D Airport - Sunset"), a native perspective backdrop built from our own GLB. Both need the `model3d` feature, on by default.
- Only GLB files shipped in the engine's assets. The engine does not load a `.glb` from a MUGEN stage folder.

What is not supported: MUGEN stages that request a model (`[Model]`, `model = *.glb`, `[StageInfo] scene = ...`). The stage loader detects the request, prints one warning per stage (`glTF/3D models are not supported; rendering the 2D background layers instead`) and renders the stage's 2D layers. A stage with only a 3D model has no fallback. Not verified: what a stage with no 2D layers draws. Check it by loading such a stage and reading the `load_stage` test in `crates/formats/tests/stage_3d.rs`.

Ikemen GO ships basic glTF (`.glb`/`.gltf`) stage support. It is credited as the reference for this area.

## Tracker music

`xm`, `it`, `mod` and `s3m` music is **rejected by design** for now. The audio backend decodes ogg/vorbis, mp3, flac and wav; an unsupported track logs a warning and the fight continues with the built-in music instead of going silent.

## Deliberate physics deviations

| Behaviour | M.U.G.E.N | Ultimate MUGEN | Reason |
|---|---|---|---|
| `guard.dist` when resolving a block | A defender can only block while the attacker or projectile is within `guard.dist` (default `size.attack.dist`, 160) | Same: the resolved hit uses the attacker's (or projectile's) position and scale; `guard.dist = 0` keeps the no-limit behaviour | Only guard-state entry checked the distance, so long-range pokes and projectiles were blocked from anywhere on the stage (`crates/engine/src/matchs.rs`). |
| Airborne get-hit state (5000-5099) with `physics = N` | No gravity: a fighter hit by repeated `yvel = 0` attacks stays in mid-air | The fighter falls, as if its state had ground-or-air gravity | Stops fighters from hovering while a projectile keeps hitting them. Attack states with `physics = N` (hover and flight moves) and the custom states a throw puts its victim in keep their scripted height. |

| Duplicate `[Begin Action N]` in an AIR file | First definition wins | First definition wins | Later copies used to overwrite the first and dropped its hitboxes. |
| `AnimTime` on an animation ending in a `-1` frame (M.U.G.E.N. characters) | 0 on that frame, negative before | Same | Taunts and one-shot states ending on a `-1` frame never finished. |
| `AnimTime` read by a M.U.G.E.N. custom state while a native fighter is the victim | The victim's own `-1` rule above | Same: the script's rules decide, not the fighter that owns the animation | A native fighter bounced by a throw waited for an animation end that never came: it lay in mid-air, untouchable, for six seconds. |
| Victim that a throw forgets in the air (custom state, no fall, captor back in control) | Stays there for good | Falls: after 45 ticks if the state has no exit at all, 160 if its exit never fires, 90 if it is drifting up without gravity, which also counts while the captor is in another move. Never while the captor is still in the same attack | Throws whose follow-up misses left the victim hanging or flying off the screen (`crates/engine/src/matchs/captive.rs`). |
| Custom state sending the victim to a state that does not exist for it (for example 5035) | Error, the victim freezes | The closest standard get-hit state (fall, trip, lie down or air recovery) | Native fighters have a smaller set of get-hit states than most `common1.cns`. |
| `NotHitBy`, `HitBy` and `HitOverride` with the default `time = 1` | Hold during the tick that sets them | Same: `NotHitBy` and `HitBy` age at the start of the fighter's next active tick, `HitOverride` after projectiles are checked | They ended before hits were checked, so a filter renewed on every tick protected nothing. Glowing body doubles of supers were struck, fell and stayed on the floor as copies of the fighter. |
| `GetHitVar` in the state that `HitOverride` sends a struck fighter to | Describes the hit that was overridden | Same: `damage`, `animtype`, `groundtype`, `hitcount`, the times and the velocities come from that hit, and nothing is taken from life. `damage` answers 0 during the shake and its value on the first tick after it, once (inferred from how fighters use it, not from the manual) | `damage` was always 0, so a summoned creature that pays its own damage with `LifeAdd value = -GetHitVar(damage)` could be struck forever and never fall. Without the single reading, a controller with `Time >= 0` would charge the same hit on every tick. |
| Helper on the tick that creates it | Runs its state before it can be struck | Runs on the next tick, and cannot be struck until then | It was struck before its own `NotHitBy` or `ChangeAnim` ran. |
| `normal` helper without `keyctrl` struck out of its script (an arrow, a boomerang) | Plays the common get-hit states with the body of its owner and may stay in the fight for good | Leaves the fight 20 ticks after it lies down or goes back to state 0, or at once when it is knocked out. Helpers of type `player` and helpers with `keyctrl` are never removed | The fighter seemed to multiply when it was hit (`crates/engine/src/matchs/lost_helpers.rs`). |
| Walk (20) and guard (130/131) exits | Engine hands control back when the direction is released | Same, even if the character's `common1.cns` has no exit | Characters were stuck walking or guarding. |
| Character-owned intro (states 190-199) | Round waits for the `intro` flag | Same; the engine face-off no longer replaces it | The intro was cut short. |
| Round start with a character that defines `Statedef 190` | The character's own intro state runs (its speech bubble, sounds, story variants) | Same; the engine enters it instead of its generic face-off pose, and skips its own speech bubble for M.U.G.E.N. characters | Characters' own intros and bubbles never ran and the generic bubble could talk over them. |
| `AfterImageTime`, `persistent` (universal, also on `HitDef`), `PlaySnd volume`, `Explod random`, `ScreenBound movecamera`, `Projectile air.juggle`, `Helper size.xscale/sprpriority/inheritjuggle` | Accepted | Implemented and applied by the engine; the import audit no longer reports them | Covered by `mugen_param_wiring.rs` and `helper_parity.rs`. |
| `AnimElem = N` | True on the first tick of the element; the tick an animation loops back does not count | Same | Looping flight and dive moves reset their speed on every loop and never came down. An element that lasts forever (`-1`) repeated sounds and speed changes on every tick. |
| `ScreenBound value = 0` | The fighter may leave the screen while the controller runs | Same; the last choice also holds through hit pauses | Moves that fly off the screen were held at the edge and never ended. |
| `Time = 0` in a state given by `TargetState` | Always runs | Same, whichever side throws | Throws done by player 2 skipped the first tick of player 1's state, so the thrown pose was wrong. |
| Control when the fight starts | Every living fighter gets control | Same, also for custom pre-fight walk states | Fighters with their own walk-in stood still for more than six seconds. |
| Bright full-screen flash (`EnvColor`, or a flat white `Explod`, `Projectile` or `Helper` sprite covering the view) | Drawn opaque on every tick the script asks for it | Drawn as one soft flash (30% opacity, fading out), at most one every 45 ticks; a white screen held by the script flashes once and gives the scene back. Off with reduced motion or effects at the minimum. Dark flashes and white sheets darkened by `PalFX` are unchanged | Some characters fire a white screen on every hit of a beam, 12 times per second, and team fights stack them. The fight became invisible and above the 3 flashes per second of WCAG 2.3.1. Presentation only (`src/render/flash_guard.rs`): scripts, replays and netplay see no difference. |
| `Pause`/`SuperPause pausebg` | The stage stops unless `pausebg = 0` | Same | Stages kept moving during supers. |
| `ModifyExplod` | Accepts the `Explod` parameters | Also reads `anim`, `angle`, `shadow`, `ownpal`, `postype`, `velocity`, `supermove` and `pausemove` | Effects kept their first look. |
| `Explod ownpal`, `Projectile projscreenbound` | Accepted | Accepted by the audit but ignored: `ownpal` is stored and no renderer path reads it; `projscreenbound` is not read and the audit reports it as unknown | Not implemented yet. The reference behaviour was not re-verified for this engine. |
| Explod `postype = left/right` `y` | Measured from the top of the screen | Same | Screen-anchored intro balloons were drawn below the visible area. |

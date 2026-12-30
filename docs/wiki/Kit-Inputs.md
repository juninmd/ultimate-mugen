# Kit Inputs

[Português (BR)](pt-BR/Entradas-de-Kit.md)

Native fighters no longer share one input set. Each archetype swaps some quarter-circle motions for inputs that fit its style. The move list in the pause menu shows the real input of every move.

| Fighter | Move | Input | Style |
| --- | --- | --- | --- |
| Valdric | Sovereign | hold back 40 ticks, forward + y | Charge (zone control) |
| Volta | Tesla | hold back 40 ticks, forward + y | Charge (zoner) |
| Bruno | Lariat | 360° motion + y | Grappler, command throw |
| Daichi | Aura Rush | 360° motion + x | Grappler rush |

Charge motions use the `~40$B, F, x` syntax and work in the training mode, versus and online. Air variants of a move need a motion that can be done in the air, so charge inputs are kept for ground-only moves.

## Which input wins

When several inputs match on the same frame the most specific one starts: supers, then specials, then the buttons of `abilities` (flight, teleport, super speed), then normals. A special that ends in the same buttons as an ability, such as `~D, DF, F, a+b` on a fighter that flies with `a+b`, therefore comes out; without the meter for it, the ability starts instead.

A double tap (`F, F`, `B, B` or `U, U` with `"kind": "movement"`) needs the stick to go back to neutral between the taps, with no other direction or button in between, so rolling two quarter circles never turns into a dash. Code: `crates/native/src/compile_moves.rs`, `crates/native/src/double_tap.rs`. Check for the whole roster: `cargo test -p ume-engine --release --test it native_rolled_motions:: -- --ignored`.

## Air mobility

`stats.airDashes` sets how many air dashes a fighter has before landing (default 1). Rushdown and aerial fighters get more, grapplers fewer.

| Fighter | Air dashes |
| --- | --- |
| Suzume, Jin, Akio, Lian, Kaito | 2 |
| Bruno | 0 |
| Everyone else | 1 |

Imported MUGEN characters that define their own states 110 or 115 (old `RUN_UP`/`RUN_DOWN` z-axis states in some `common1.cns` copies) never get the built-in air dash, so a double tap in the air cannot play an unrelated animation.

## Dash speed

A dash covers twice the ground its own script asks for: forward, back and in the air, for native and imported fighters alike. Only the movement across the floor doubles; the script still reads the speed it wrote, so the height, the duration and the animation of the dash stay the same, and walking and attacks do not change.

The engine finds the dash of each fighter when it enters the fight: the states that `Statedef -1` starts from `FF` and `BB` and the ones they continue into, or `100` and `105` when there is no such route, plus the built-in air dash. States that attack are left out. A fast dash never carries the fighter through a rival it would otherwise have bumped into. A dash made of `PosAdd` steps, such as a teleport, keeps its reach. Code: `crates/engine/src/dash_pace.rs`. Check a set of packs: `cargo run --release -p ume-native --example dash_audit -- <zip>...`.

## Rekka follow-ups

A move can only start from another move by declaring `rekka` in the character JSON:

```json
{"id":"gust_cross","name":"Gust Crossup","input":"b","kind":"special","anim":"mirage","rekka":{"after":["gustdash"],"window":[6,20]}}
```

`after` lists the source move ids, `window` is the range of state time (ticks inside the source move, hit pause does not count) where the follow-up input is accepted, and `contact: true` also requires the source to hit or be guarded. Without it the follow-up works on whiff too. The follow-up never starts from neutral, so it may reuse a plain button already used by a normal. Code: `crates/native/src/rekka.rs`.

In use: Lian (Flowing Silk Kicks, then `y`), Kaito (Storm Rush, then `x`) and Jin (Gust Dash, then `b`).

## Distance and state requirements

`requires` also accepts `distance` (pixels between the bodies, `min` and/or `max`) and `enemyState` (`air`, `ground`, `crouch`, `down`, `hit` or `attack`). Two moves can share one input and the engine picks by situation, as long as the conditions do not overlap. A variant must come before the move it overrides in the `moves` list, because the first move that fits wins.

In use: Daichi (Landslide Point Blank within 55 pixels, otherwise Landslide Heel) and Bruno (Bull Catch against an airborne enemy, otherwise Bulldozer Rush).

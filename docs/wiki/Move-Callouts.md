# Move callouts

Special and super moves spend meter (`cost` ≥ 500 or a draining cost). When one starts, a slanted lower-third banner announces the fighter and the move name for about 1.2 seconds, then fades out. The banner uses the side colour, respects the active language (`fighter_lines` translations) and stays above the fight HUD without blocking the fighters' feet.

The banner triggers from the move state list (`MoveInfo.state`, `cost`, `drain`) and reads the fighter's `state_time`, so it needs no extra per-frame state and does not change the simulation or replays.

## Turning it off

The switch lives in **Settings › Accessibility › Move callouts** (or `pause › System` while a fight is paused, because the same Settings screen opens from both). It is saved in `tweaks.toml`:

```toml
[accessibility]
move_callouts = false
```

The default is `true`. Toggling it affects the next rendered frame; existing fights keep running unchanged.

## Evidence

`UME_SHOTS_ONLY=announce` saves `callouts-on.png` (super move with the banner) and `callouts-off.png` (same moment with the option disabled), alongside the round/KO/win announcement shots.

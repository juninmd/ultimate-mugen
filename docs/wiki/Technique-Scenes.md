# Technique scenes

Some techniques are known by name before they hit. When a fighter uses one of them, or takes one of the known transformations, the fight holds for about two seconds and a full-screen scene plays with the fighter's own sprites.

| Scene | Recognised by names such as |
|---|---|
| Shadow clones | `Kage Bunshin`, `Multi Shadow Clone Jutsu` |
| Kamehameha | `Kamehameha`; with `x10` in the name the beam burns red |
| Infinite Void | `Infinite Void`, `Muryokusho`, `Domain Expansion` (other named domains are left alone) |
| Spirit bomb | `Genki Dama`, `Spirit Bomb` |
| Rei Gun | `Rei Gun`, `Spirit Gun` |
| Makankosappo | `Makankosappo`, `Special Beam Cannon` |
| Sacrifice | `Final Explosion`, `Self Destruct`, `Sacrifice` |
| Transformations | `Super Saiyan` (1 to 4, God, Blue), `Ultra Instinct`, `Ultra Ego`, `Majin ...` |

The name comes from the move list (moves that cost at least 500 or drain meter), from the labels of the `ChangeState` controllers in `Statedef -1`, and from the name of the form. A fighter imported from M.U.G.E.N needs no change to get its scene. Accents, spaces and hyphens do not matter.

## Rules

- One scene per technique, per fighter, per round. The second cast of the round goes straight to the move.
- Only in one-on-one fights. With three or more fighters on stage nothing stops.
- Never in online fights, and never for fighters made of a 3D model, which have no sprites.
- A new press of confirm or back closes the scene after its first 0.6 seconds.
- The scene is presentation only: the simulation waits, so replays and results do not change.
- **Reduce flashes** weakens the flash and drops the white fades. **Reduce shake** and **Reduce motion** stop the camera from shaking.

## Turning it off

**Settings › Accessibility › Technique scenes**, saved in `tweaks.toml`:

```toml
[accessibility]
technique_scenes = false
```

## Code and captures

`src/fight/vfx/technique.rs` decides when a scene plays, `technique/naming.rs` knows the names, `technique/stage.rs` holds lengths and sounds, and each scene has its own file. `src/session/scene_hold.rs` holds the simulation.

`UME_TOUR=scenes ultimate-mugen --shots <dir>` films every scene. `UME_SCENES=wave,golden` narrows it, `UME_EVERY` sets the frames between pictures and `UME_HERO` picks the fighter. `UME_OWN=1` plays the fighter's own techniques and forms instead, and `UME_OWN=forms` only the forms.

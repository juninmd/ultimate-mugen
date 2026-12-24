# Effect frames

Fighters are drawn only from pixel-art PNG sprites (`assets/chars/sprites/<id>/`). The only engine-drawn art left is the projectile and spark effects below.

A frame with `effect` draws an effect in place of the body. Use it for projectiles and sparks.

```json
{ "effect": { "type": "slash", "size": 26, "color": "#ff3a5c", "color2": "#ffd0d8", "phase": 0 }, "ticks": 3 }
```

| `type` | Shape |
|---|---|
| `orb` (default), `burst` | Energy ball / explosion |
| `dragon` | Forward-facing energy dragon with a trailing body |
| `beam` (`length`) | Horizontal ray |
| `pillar` (`length`) | Vertical column |
| `shockwave` | Ground wave |
| `slash`, `wave`, `water` | Arc cut |
| `kunai`, `shuriken` | Throwables |
| `ice`, `fire`, `darkfire`, `lightning`, `petal` | Elements |

Without `color`, the effect uses the palette's `energy` color. The effect hitbox is generated from its shape.

## Pixel effects by element

`"type": "pixel"` draws the shape in low resolution with a five-tone ramp and dithering, so it sits next to the pixel-art sprites. Each tone is more transparent than the one inside it, so the fighters stay visible behind the effect; `earth` is rock and hides more. `shape` picks the silhouette and `element` picks how it moves and breaks up.

```json
{ "effect": { "type": "pixel", "shape": "crescent", "element": "dark", "color": "#ff3a5c", "size": 26, "phase": 0.25 }, "ticks": 3 }
```

| `shape` | Use | Phases |
|---|---|---|
| `orb`, `beam` (`length`), `crescent`, `wave` | Projectiles | Loop: `0`, `0.25`, `0.5`, `0.75` |
| `owl` | Gliding owl of light, wings beating with `phase` | Loop |
| `vortex` (`length`) | Column of wind or water | Loop |
| `charge` | Energy gathering before a move | Loop or one shot |
| `impact`, `slash` | Hit burst, blade arc | One shot, from `0` to about `0.9` |
| `pillar` (`length`), `bolt` (`length`), `ring`, `dust` | Ground eruption, lightning strike, shockwave ring, dash dust | One shot |

`element` is `fire`, `ice`, `lightning`, `water`, `earth`, `wind`, `light` (default) or `dark`. `color` replaces the element's ramp and keeps its motion. `"nohit": true` removes the hitbox, for effects spawned by `vfx`. Ground shapes (`wave`, `pillar`, `vortex`, `bolt`, `ring`, `dust`) stand on the frame's axis.

Images are painted only when a frame is first shown, so a fighter with many effects does not load slower.

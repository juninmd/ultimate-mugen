# ADR 0012: Ability effects are pixel shapes described in data

- Status: Proposed
- Date: 2026-12-22

## Context

The original fighters are pixel art, but their fireballs, slashes and bursts were smooth vector gradients shared by every element, so ice, fire and shadow looked alike and none matched the sprites. Fighter art is PNG only and is never drawn by code; effects may be.

## Decision

- `"type": "pixel"` is a new frame effect in UMF: `shape` picks one of 12 silhouettes, `element` one of 8 motions, `color` an optional ramp. `crates/native/src/pixel_fx` paints it at low resolution with five tones and ordered dithering. The tones go from about a quarter opaque at the rim to about four fifths at the core (`earth` is denser), because fully opaque effects hid both fighters during a super.
- Frames are painted the first time they are shown, not when the fighter loads.
- Effects spawned by `vfx` keep animating during a super pause.
- A fighter's own sound bank accepts Ogg Vorbis next to WAV. The original fighters keep 15 ability sounds each in group `210`.

Rejected: PNG effect sheets (hundreds of large images per fighter in the web pack) and shaders (the simulation tests and the software paths could not see them).

## Consequences

- Older builds do not know `pixel`, so `fighters.lock.json` moves to the new zips in the same change that adds the renderer.
- A new shape or element needs an engine change; a new combination, colour or size does not.
- Existing effect types are untouched and imported M.U.G.E.N. characters are not affected.

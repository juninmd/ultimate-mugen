# ADR 0013: The 3D arena is a separate mode with its own GPU pass

- Status: Replaced by [0015](0015-3d-arena-runs-the-match.md)
- Date: 2026-12-24

## Context

The engine draws 2D sprites with no depth buffer, and its 3D fighters go through a CPU raster into a small texture. A ring with free movement and a moving camera needs depth, shadows and tens of thousands of triangles at full resolution, on WebGL2 too. The 2D simulation knows one axis plus lanes and must stay deterministic for rollback.

## Decision

- Rules live in a new crate, `ume-arena3d`, and share nothing with `ume-engine`.
- `ume-render` gains `scene3d`: one shadow map, one depth-tested pass, at most 4 samples, no compute and no storage buffers, so the same shaders run on WebGL2. It draws into the frame before the 2D batch and knows nothing about fighters.
- `ume-arena3d-view` joins both. The app only draws the HUD and reads input.
- Models are fetched on the web when the mode opens, and pipelines are built then, so the other modes pay nothing.

Rejected: extending the CPU raster (too slow at full resolution), an engine library such as Bevy (dependency and wasm size), and 3D positions inside `Match` (touches rollback and every M.U.G.E.N. rule).

## Consequences

- 2D fighters cannot enter the arena, and the arena has no netplay or replays yet.
- Removing the feature `model3d` removes the mode and its files.

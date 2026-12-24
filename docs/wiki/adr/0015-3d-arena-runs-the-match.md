# ADR 0015: The 3D arena runs the normal match

- Status: Accepted, replaces [0013](0013-separate-3d-arena.md)
- Date: 2026-12-24

## Context

The first 3D arena had its own rules and two fighters of its own. Players want it to be part of the game: any 3D fighter playable there, against M.U.G.E.N fighters with their real scripts. Those scripts only know one axis, a floor and a rival in front or behind.

## Decision

- The arena is a `Match` with `Match::ring3d` set. The two fighters keep fighting on the engine's own axis, and that axis turns on the disc when one of them steps aside. Scripts, commands and hit boxes run unchanged.
- What leaves the pair (shots, helpers, effects) keeps its own offset and heading (`Drift`), so it stays on the line where it started.
- Models are drawn by the `scene3d` pass. Sprites, shots and effects are drawn on projected cards inside the same pass, with the depth test.
- Alvor and Véspera are UMF fighters in the repository (`assets/fighters3d`), next to the ones fetched from mugen-assets. On the web every fighter model travels in the sprite pack and not in the wasm file.
- The crate `ume-arena3d` is removed. The GPU pass and the feature flag of ADR 0013 stay.

Rejected: porting the fighters to the separate rules (no M.U.G.E.N script would run) and real 3D positions for each fighter (every trigger that reads a distance would need a new meaning).

## Consequences

- Matches outside the arena take none of the new paths: `ring3d` is `None`.
- Hits are decided on the line between the two fighters, so depth matters for movement, dodges and shots, not for the reach of a blow.
- One against one only, with no netplay in this mode yet.

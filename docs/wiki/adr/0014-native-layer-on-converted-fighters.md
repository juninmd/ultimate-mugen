# ADR 0014: A converted fighter gains a native layer over untouched original data

- Status: Proposed
- Date: 2026-12-24

## Context

[ADR 0010](0010-exact-mugen-migration.md) made a converted fighter behave exactly like the original, but it stayed a guest: no element, no passive, no new move of its own, and a size set by whoever drew it. The 96 M.U.G.E.N. characters of `mugen-assets` had to become native fighters without losing the original moves or the credit of their authors.

## Decision

- The original data stays verbatim. Everything new is a layer: `moves`, `anims` with engine-drawn effects, `passives`, `awakening` and `abilities` compile for an exact fighter with the same code as for a native one.
- Size is `mugenScale`, a uniform change of `localcoord`, so sprites, boxes, helpers and full-screen effects scale together and no controller is edited.
- Each fighter uses free variables of its own for the native layer, chosen by reading the original code.
- `Name`, `P2Name` and `AuthorName` answer with the original `[Info]`; the new name is only the one on screen.
- Sounds may be `.ogg`; the `.wav` still wins when both exist.
- The roster is built by `tools/native/` in `mugen-assets` from one short spec per fighter.

Rejected: rewriting the original moves as native UMF moves (ADR 0010 already measured what is lost) and editing scale controller by controller (thousands of hard-coded offsets).

## Consequences

- Parity is checked before the layer is applied, so a new move can never hide a broken original one.
- Older builds ignore `.ogg` sounds and the native layer keys, so the engine change ships before the packs.
- Pictures of a converted fighter are decoded once per match: both sides share them, and they are freed when the last one leaves.
- Two existing engine rules changed for every fighter: `AttackMulSet` multiplies `data.attack` instead of replacing it, and a linked SFF v1 sprite no longer passes its palette on.

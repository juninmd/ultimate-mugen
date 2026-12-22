# ADR 0011: The original fighters live in mugen-assets

- Status: Proposed
- Date: 2026-12-22

## Context

The engine repository carried 23 original fighters (about 170 MB of JSON, PNG, WAV, voice and 3D models). Every clone and every build had them, so nobody could play with only their own M.U.G.E.N. characters, and the originals followed different rules from every other character in `mugen-assets`.

## Decision

- A fighter's zip holds everything it needs: JSON, profile, sprites, voice and, for a 3D fighter, its model. Engine code never names a fighter; `scripts/native-lockin.mjs` enforces it, with an explicit list of campaign files (story, bosses, cutscenes) that may.
- Each original fighter is one `umf/<Name>_UMF.zip` in `mugen-assets`, the same bundle the importer reads.
- `fighters.lock.json` pins one commit and one SHA-256 per zip. `node scripts/fetch-fighters.mjs` unpacks them into the ignored `assets/chars`; a zip can only write its own fighter, and a hash mismatch leaves the installed files alone.
- `ume-content` has the features `builtin-fighters` and `builtin-stages`. Official web and release builds keep the fighters; a build without them is supported and tested.
- In any build, `mugen_only` hides them at run time through the registry.

Rejected: a git submodule (pulls the whole 1.4 GB repository) and download at run time (Story, offline play and tests need the fighters present).

## Consequences

- Changing an original fighter takes two steps: merge the zip in `mugen-assets`, then move the lock here.
- A build needs the network once, or `--from <local checkout>`. CI downloads the zips on every run (about 132 MB).
- The Git history keeps its size; shrinking it would need a rewrite.
- The pinned commit must stay reachable in `mugen-assets`.

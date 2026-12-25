# ADR 0011: The original fighters live outside the engine repository

- Status: Proposed
- Date: 2026-12-22

## Context

The engine repository carried 23 original fighters (about 170 MB of JSON, PNG, WAV, voice and 3D models). Every clone and every build had them, so nobody could play with only their own M.U.G.E.N. characters, and the originals followed different rules from every other character.

## Decision

- A fighter's zip holds everything it needs: JSON, profile, sprites, voice and, for a 3D fighter, its model. Engine code never names a fighter; `scripts/native-lockin.mjs` enforces it, with an explicit list of campaign files (story, bosses, cutscenes) that may.
- Each original fighter is one `umf/<Name>_UMF.zip` in a separate private repository, the same bundle the importer reads.
- `fighters.lock.json` pins one commit and one SHA-256 per zip. `node scripts/fetch-fighters.mjs` unpacks them into the ignored `assets/chars`; a zip can only write its own fighter, and a hash mismatch leaves the installed files alone.
- The lock does not name the repository. Its address and a read-only token come from `UME_FIGHTERS_REPO` and `UME_FIGHTERS_TOKEN`; the token goes only to the GitHub API and never across a redirect. No workflow has them.
- `ume-content` has the features `builtin-fighters` and `builtin-stages`. The published site and releases are built without the fighters and with no secret: Kung Fu Man is the only one inside. Each player adds a repository in the marketplace, public or private, with a token saved on their own device.
- In any build, `mugen_only` hides them at run time through the registry.

Rejected: a git submodule (pulls the whole 1.4 GB repository), and repository secrets for the official builds (the fighters would be public again inside the game).

## Consequences

- Changing an original fighter takes two steps: merge the zip there, then move the lock here.
- A build needs the network once, or `--from <local checkout>`. Whoever has no access to the fighters builds a M.U.G.E.N only game, as CI does. Tests that need an original fighter carry `#[cfg(fighters)]` and run only where the zips were fetched.
- The Git history keeps its size; shrinking it would need a rewrite.
- The pinned commit must stay reachable in the fighter repository.

# Fighter forge

**English** · [Português (BR)](pt-BR/Forja-de-Lutador.md)

The fighter forge turns one TOML spec into a complete native fighter: the PNG shot list, the art checks and `meta.json`, and the `umf/2` JSON with normals, specials, EX moves, supers, the ultimate and the profile. It lives with the agent skill in `.agents/skills/ume-fighter-forge/` (`scripts/forge.py`, example `examples/kael.toml`). Art is never drawn by code: the forge only crops, rescales and checks PNGs made by a person or an image model.

| Command | What it does |
|---|---|
| `forge.py shotlist spec.toml --out shotlist.md` | Lists every pose PNG the fighter needs (about 130 plus `portrait.png`) with a description and the expected height |
| `forge.py normalize --src raw/ --out <sprites> --spec spec.toml [--mode ratio\|ref]` | Places each pose on the 400x400 canvas, feet on y=392, standing body 320 px, nearest-neighbour only |
| `forge.py art spec.toml --sprites <dir> --write-meta` | Fails on missing poses, wrong canvas, floating grounded poses and repeated attack images; writes `meta.json` |
| `forge.py build spec.toml --out assets/chars/<id>.json` | Writes the fighter; fails below the roster floor (17 normals, 9 specials, 3 supers, 3 projectiles) or on two moves sharing an input |

Special and super types: `projectile` (with a variant per button), `beam`, `rising`, `rush`, `teleport`, `counter`, `grab`, `dive`. Inputs use `qcf`, `qcb`, `dp`, `rdp`, `hcf`, `hcb`, `bf`, `fb`, `dqcf`, `dqcb`, `dd` plus a button, or a raw command. Archetypes (`balanced`, `rushdown`, `grappler`, `zoner`, `aerial`, `power`) set the stats. Defaults come from a study of the 99 characters of [mugen-assets](https://github.com/juninmd/mugen-assets) (`references/corpus-mugen-assets.md` in the skill): light normals 4/3/9 ticks of startup, active and recovery, heavies 8/5/16, supers at one bar and the ultimate at three.

Run `node scripts/umf2-migrate.mjs assets/chars` after `build`, then the gates of [Make a character](Make-a-Character.md) and the [web match smoke](Web-Match-Smoke.md).

[Make a character](Make-a-Character.md) · [UMF reference](UMF-Character.md) · [Sprite atlas import](Sprite-Atlas-Import.md) · [Wiki home](Home.md)

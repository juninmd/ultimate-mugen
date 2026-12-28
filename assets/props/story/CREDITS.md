# Street life sprites

The people, animals and vehicles that cross the story streets are pixel sprites rendered from free 3D models by `tools/street_life/`. Every model below is CC0 1.0 (public domain dedication); credit is given voluntarily.

| Sprites | Source | Author | License |
|---|---|---|---|
| `popcorn_cart`, `noodle_cart` (vendor), `thief`, `neighbour`, riders of `biker` and `wheelie` | https://opengameart.org/content/animated-characters-pack | Quaternius | CC0 |
| `dog`, `cat`, `pigeon`, `crow`, `vulture`, dog of `neighbour` | https://opengameart.org/content/animated-animales-low-poly | Quaternius | CC0 |
| `cow`, `ox`, `bull`, `boar` | https://opengameart.org/content/lowpoly-animated-farm-animal-pack | Quaternius | CC0 |
| `patrol` | https://opengameart.org/content/free-low-poly-vehicles-pack | Rgsdev | CC0 |
| motorcycle of `biker` and `wheelie` | https://opengameart.org/content/fancy-motorcycle | Teh_Bucket | CC0 |
| `monkey` | https://opengameart.org/content/monkey-3d-model-rigged-fbx | tomk | CC0 |
| `drone` | https://opengameart.org/content/futuristic-drone-in-3d | NetSysFire | CC0 |
| `rat`, `dropping`, `popcorn_bucket`, `coconut`, `coffee`, `loot`, carts, horns, helmets and the seat of `neighbour` | modelled in `tools/street_life/` | this repository | repository license |

License fields checked on the OpenGameArt pages on 2026-12-28. The colours were changed, props were added and the frames were reduced to a small palette with a 1 px outline.

To render again, unpack the downloads into one folder and run, with a Python that has `bpy`, `numpy` and `pillow`:

```
STREET_LIFE_SOURCES=<folder> python tools/street_life/build.py [sprite ...]
```

The scripts look for the file names inside the packs, plus `bike/bike.blend`, `drone/d.blend` and `monkey/` for the three single models.

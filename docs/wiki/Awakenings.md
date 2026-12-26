# Awakenings

Hold the transform button (`T`) and choose a form on the wheel, on the ground and with control. Every original fighter answers with its own transformation: the element decides the aura, the eruption, the particles, the sound and a small bonus; the emblem behind the body belongs to one fighter only.

## The transformation wheel

Hold the transform button (`T`, numpad `0`, `SELECT` or `L3` + `R3`, `AWAKE` on touch) and a wheel opens beside your fighter with every form it has and the ki each one costs. The fight goes on while it is open.

| Do this | Result |
|---|---|
| Hold, aim with the stick or the arrows, release | Transforms into the form you aimed at |
| Hold and release without aiming | Transforms into the strongest form your ki pays for (that one starts selected) |
| Tap | The wheel stays open for 4 seconds: aim, then press `T` or any attack to confirm |
| Confirm the current form | Closes the wheel and changes nothing |

How to read it:

- Each form is a medallion with the fighter as it looks in that form: same art, palette and tint as in the fight. The one you aim at grows, lights up and fills the centre, with its emblem turning behind the wheel.
- The plate below shows its name, its cost or what blocks it, and the attack and defense it gives.
- The blue ring around the centre is your ki; the gold part is what the chosen form will spend.
- A green dot marks the current form, a padlock a form you cannot use yet, and the gold ring outside counts down the 4 seconds after a tap.
- Reduce motion shows the wheel still: no opening bounce, no turning.
- A pack that changes colour with `RemapPal` when `Form` changes, in `Statedef -4` to `-1`, gets the right colours on the wheel with nothing else to set.

- The base form sits at the bottom and the forms go around clockwise: with two forms, left, up and right.
- Jumping straight to a stronger form pays every step in between. Going back to a lower form or to the base is free.
- A form your ki cannot pay for is a little darker, fills up as you charge and shows how much is missing. Choosing it costs nothing.
- Fighters with one or two forms, or none, also get [Unleashed Potential](Unleashed-Potential.md) and Fury on the wheel.
- You cannot attack or walk while the wheel is open, and being hit closes it. A choice made in the air happens on landing.
- In tag fights `T` still swaps partners, so the wheel does not open there. The CPU keeps transforming directly.

A new fighter needs nothing extra: the wheel reads `abilities.forms` (`name`, `cost`, `attack`, `defense`, `awakening`) and takes the face from the idle frame of each form. A form without its own sprites gets the fighter dyed in the form colour.

## The elements

| Element | Aura | Bonus per form |
|---|---|---|
| Fire | flame tongues and a fire pillar | attack +5% |
| Ice | crystals growing from the floor | damage taken 6% lower |
| Lightning | bolts from the sky and arcs on the ground | power refills by itself |
| Water | rising spiral and bubbles | life refills slowly |
| Earth | rock spires and floating stones | half of the extra damage a transformed fighter takes without guarding |
| Wind | whirlwind ribbons | speed +5% |
| Shadow | dark column and torn cloak | 4% of the damage dealt returns as life |
| Light | light column and rays | attack and defense +3% |

The bonus adds to what each form already gives, only lasts while transformed, and stops growing at the third form.

## The fighters

| Fighter | Element | Emblem | Forms |
|---|---|---|---|
| Akio Hoshi | Fire | five-point star | Starlight, Ascended Starlight |
| Black Widow | Lightning | red hourglass with spider legs | Lethal Widow |
| Bruno "Bulldozer" Volk | Earth | ring ropes and a champion plate | Ring Fury, Titan Mode |
| Captain Marlow Reyes | Water | ship's helm | Storm Captain, Sea Captain |
| Daichi Ginrou | Earth | wolf spirit head | Lupine Instinct, Silver Beast |
| Garan the Ashen Oni | Shadow | oni mask with horns | Awakened Oni, Unsealed Oni |
| Goku SSJ4 | Fire, then Light | teardrop ki flame, then silver great ape and moon | Limit Breaker, then Super Saiyan 5 (silver hair and fur) |
| Goku SSJ4 Vision | Light | golden great ape and moon | Golden Moon |
| Haruki Sumi | Shadow | sealing circle with talismans | Restrained Fury, Chapter Master |
| Ichigo Kurosaki | Shadow | twin crescents and hollow horns | Full Hollow |
| Jin Kazaguruma | Wind | spinning pinwheels | Typhoon, Gale Sovereign |
| Kaito Arashi | Wind | cyclone with a storm eye | Eye of the Storm, Typhoon Eye |
| Kaname Fuyutsuki | Ice | floating ice blades under a pale moon | Spirit Blade, Eternal Winter |
| Kuchiki Byakuya | Wind | fan of blades with petals | Bankai: Thousand Shadow Petals, Shukei: Hakuteiken (White Emperor) |
| Lian Feng | Wind | dragon coiling around the fighter | Jade Dragon, Phoenix Lantern |
| Mikazuki Oboro | Shadow | black sun with a corona | Awakened Veil, Absolute Eclipse, Primordial Eclipse |
| Shion Kurogane | Shadow | full moon | Full Moon, Black Moon |
| Suzume Kagerou | Shadow | opening lotus | Night Lotus (Partial), Crimson Shadow (Full Body), Spectral Lotus |
| Sylene Vashti | Ice | giant snowflake and ice tiara | Winter Queen, Frozen Queen |
| VX-9 Volta | Lightning | reactor rings | Overload, Overclocked Core |
| Valdric Morn | Light | floating crown and sun rays | Scarlet Dominance, Imperial Ascension |

Imported M.U.G.E.N characters without this data keep [Unleashed Potential](Unleashed-Potential.md).

![Every first form](https://raw.githubusercontent.com/juninmd/ultimate-mugen/master/docs/evidence/awakenings/all-fighters.jpg)

## For creators

Add `awakening` to the fighter JSON, or inside one entry of `abilities.forms` to change only that form:

```json
"awakening": { "element": "fire", "emblem": "star", "color": "#ff3b1f", "accent": "#ffd84a" }
```

| Key | Default |
|---|---|
| `element` | `profile.element`; `ki` counts as light and `dark` as shadow |
| `emblem` | none: only the elemental aura is drawn |
| `color` | the fighter's `color` |
| `accent` | white |

A fighter with no element at all keeps the older generic flames and gets no bonus. The accepted names are in `docs/schema/umf-2.schema.json`.

Code: `crates/engine/src/awakening.rs` (look and bonus), `crates/native/src/awakening.rs` (JSON), `src/fight/vfx/awakening/` (drawing), `src/sound/audio/aura_sfx.rs` (sounds). Tests: `crates/engine/tests/awakening_look.rs`. Capture every fighter and form with `UME_TOUR=awakening ultimate-mugen --shots <dir>`; `UME_CHARS` and `UME_STAGE` narrow it.

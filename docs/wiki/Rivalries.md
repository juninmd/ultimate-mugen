# Rivalries

[Português (BR)](pt-BR/Rivalidades.md)

A native fighter can declare `rivals` in its JSON, keyed by the opponent's fighter id. Each entry can change what the fighter says at the round start and give a small attack bonus in that matchup.

```json
"rivals": {
  "akio": { "intro": "Akio. Your star shines, but the storm asks no permission.", "taunt": "..." },
  "garan": { "attack": 1.06 }
}
```

| Key | Meaning |
| --- | --- |
| `intro` | First-speaker line at the round start, used instead of the generic `intro`. |
| `taunt` | Answer line, used instead of the generic `taunt`. |
| `attack` | Attack multiplier against that opponent only, clamped to 0.9 to 1.15. |

The bonus multiplies the fighter's attack after passives, so it never exceeds the global cap in [Passives](Passives.md). Fighters without `rivals` behave as before.

Current pairs follow [Lore](Lore.md): Kaito and Akio (friendly rivals), Suzume against Oboro, Sylene against Valdric and Kaname, Bruno and Marlow against Valdric, Shion against Garan.

## What the two fighters are to each other

`kind` names the relation: `rival` (default), `enemy`, `family`, `friend`, `mentor`, `teammate` or `love`. It shows as a badge on the versus screen and next to each name in the character sheet.

`translations` holds the same two lines in other languages. `intro` and `taunt` stay in English, so a build that does not know the key still says something.

```json
"rivals": {
  "sasuke_akatsuki_umf": {
    "kind": "family",
    "intro": "You are standing straighter. Have you been eating?",
    "taunt": "...",
    "translations": { "pt": { "intro": "...", "taunt": "..." }, "es": { "intro": "...", "taunt": "..." } }
  }
}
```

# Speech

`speech` gives a fighter its own lines, native or converted from M.U.G.E.N. Every line is a text per language (`en`, `pt`, `es`); English fills a missing one.

```json
"speech": {
  "intro": [{ "en": "...", "pt": "...", "es": "..." }],
  "taunt": [], "win": [], "transform": [], "lowLife": []
}
```

| Key | When it is said | Which line |
| --- | --- | --- |
| `intro` | Balloons at the start of the first round, unless `rivals` has a line for that opponent. The second fighter takes the next line, so a mirror match never repeats itself. The tail of the balloon points at who speaks. | One per match |
| `taunt` | When the fighter taunts | A different one each time |
| `transform` | On entering a transformation | The n-th line for the n-th form |
| `lowLife` | Once per match, at 30% of life | The first |
| `win` | Results screen, instead of `winQuote` | One per match |

`profile.motive` says why the fighter joined the tournament. The strip of the select screen alternates it with the biography, and the character sheet shows it with the forms and the relations.

The lines never touch the simulation, so replays and netplay stay identical. Code: `crates/engine/src/speech.rs` (data), `src/fight/hud/face_off.rs` and `face_off_box.rs` (start of the round), `src/easter/own_lines.rs` (during the fight), `src/app/win_line.rs`, `src/app/vs_bond.rs`, `src/app/mugen_sheet_story.rs`. Capture it all with `UME_TOUR=speech UME_CHARS=a,b ultimate-mugen --shots <dir>`.

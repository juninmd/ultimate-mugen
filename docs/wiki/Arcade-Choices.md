# Arcade choices

[Português (BR)](pt-BR/Escolhas-do-Arcade.md)

Between the fights of an Arcade run the story stops and asks something. Every answer changes a rule of a later fight, a line of dialogue or the ending, so two climbs with the same fighter do not tell the same story. Up/Down moves between the cards, Enter/A or a tap confirms. The effect of each answer is written on its card.

| Moment | When, with eight rivals | Answers |
|---|---|---|
| **The beaten** | after wins 1, 3 and 5 | *Hold out a hand*: the rival swears to help in the final battle. *Take the strength*: +8% attack until the end, and that rival will never help |
| **The answer** | before fights 2 and 6, and before every rival of the fighter's own story | *Taunt back*: the rival hits 15% harder, guards 20% worse and plays one CPU level sharper. *Show respect*: both start with full energy. *Stay silent*: the rival has 20% more life and plays two CPU levels duller |
| **The road** | after win 3 | two rivals with their strength. The stronger one is the hard road (+8% attack for a win), the other the calm one (+8% life for a win) |
| **The pact** | two fights before the final boss | *Refuse*: +10% life until the end. *Accept*: +20% attack, but against the boss 25% less life and nobody comes to help |
| **The throne** | after the final boss falls | *Break the throne*: whoever was helped walks down with the hero. *Take the throne*: the hero becomes the next usurper |

The conversation happens in the arena of that fight. A ladder with fewer than six rivals has no road, with fewer than five no pact, and with fewer than three no choices at all. A run with a [route file](Route-Files.md) keeps its own script.

## The oath

Rivals who swore to help wait beside the life bar during the fights against the final boss. When the hero would be knocked out, the first one still waiting jumps in: a comic panel with the ally and a line, the hero back on their feet with 30% of life and protected for 110 ticks, and every nearby enemy thrown back. Each ally does it once, and up to three can wait. An ally who already helped goes dark beside the bar and does not wait in the next phase; a rematch after a defeat gives them back.

## The usurper

Taking the throne is remembered. On the next Arcade run, whoever sat there guards the last step before the boss, in violet, inside the boss's own hall: 60% more life on top of the strength and the three techniques of a level 3 [nemesis](Nemesis.md), and two CPU levels sharper. It can be your own fighter. Beating the usurper empties the throne. The usurper stays out of a run that has that fighter as the final boss, as the co-op partner or as the hunting nemesis, and of ladders with fewer than three rivals.

## Data and code

The usurper is kept in `usurper.json`, next to the other saves (browser: local storage). Delete the file to empty the throne; a damaged file counts as empty. Replays keep the rules of the fight in `fate`, ten numbers; older replays play as before.

- Rules inside the fight: `crates/engine/src/matchs/fate.rs` (`FateRule`, `Edge`, `Match::seal_fate`, `Event::Oath`). A fight without a rule takes no extra work and no allocation
- When each question comes and what it is worth: `src/app/arcade/fate.rs`; flow: `src/app/arcade/moments.rs` and `usurper.rs`; faces, panel and versus screen: `src/app/arcade/fate_overlay.rs`
- Scenes: `Cutscene` kinds 50 to 54 are the questions and 55 to 65 what follows. Texts in `src/app/cutscene/fate.rs` and `fate_offers.rs`, cards in `choice.rs`, shots in `fate_scenes.rs`, arena behind the conversation in `backdrop.rs`
- Capture: `UME_TOUR=choices ultimate-mugen --shots <dir> --res 1280x720 --mute` plays three whole runs; `UME_CHOICES=sworn,crowned,again` picks them, `UME_HERO` and `UME_FINALE` the fighters
- Browser: `node scripts/web/choices-smoke.js web/dist` plays the oath, the duel, the throne and the usurper; `CHOICES=oath` picks one. `?e2e=1&e2e_arcade_beaten=3&e2e_arcade_rivals=5` and *Arcade* opens right after the third win

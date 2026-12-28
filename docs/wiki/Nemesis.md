# Nemesis

[Português (BR)](pt-BR/Nemesis.md)

In Arcade and Story, the fighter who beats you does not go away. It gets a name to remember, a scar and a new move, and later in the run it comes back without warning, remembering how the last fight ended. Losing again makes it stronger. Winning closes the account with a comic page.

| Moment | What you see |
|---|---|
| You lose | the page *A nemesis is born*: portrait with the scar, the knockout that made it, the move it learned and how to dodge it |
| Arcade, two or three fights later | the nemesis cuts in line: the page *Ambush!* opens before the versus screen, and that is the next fight. If it still had a rung ahead, it takes that rung early; if not, the ladder gets one more. It never cuts in after the final boss. If the run ended first, it waits in one of the first three rungs after the opening fight of the next run |
| Story, a few waves later | it walks in with an ordinary wave, never the opening one and never a boss fight, with its name and life bar over its head |
| You win | the page *Revenge!*, made of the knockout you just landed |

The rematch offered right after a defeat is the same fight again: a nemesis grows once per encounter, however many times you try, and only shows what it learned the next time it comes. When the nemesis is the final boss of the run, it waits on the throne and brings its techniques to that fight.

## What it remembers

How it won (a fast knockout, almost untouched, by one hit, on the clock or a fair fight), where, in how many seconds, against which fighter and how many times. The lines of the ambush come from that. A street thug who beats you earns a proper name.

## What it learns

One technique per level, up to four; at level 5 it uses them more often. A level 1 nemesis hits 10% harder with 18% more life, and each level after that adds 5% attack and 8% life. In Arcade it also plays one to three CPU levels sharper. Every technique has a 48-tick wind-up with its name over the fighter, and **any hit during the wind-up breaks it**. A technique never knocks anyone out: it leaves at least 1 life.

| Technique | What it does | Answer |
|---|---|---|
| Trail of Hate | a wave along the floor; both ways from level 4 on | jump |
| Shadow Step | vanishes and strikes from behind | turn the guard |
| Blade Rain | blades fall where you stand, marked on the floor first | walk away |
| Last Breath | once per fight, at 30% life or less, gets 20% back and pushes everyone away | hit it before it ends and the chance is gone |

Measured in Arcade conditions between computer players that start at the same CPU level, 256 fights per row: the rival wins 54% as an ordinary fighter, 70% at level 1, 75% at level 3 and 84% at level 5.

## Data and code

Up to eight rivals are kept in `nemesis.json`, next to the other saves (browser: local storage). Delete the file to forget them all. A damaged entry is dropped and a damaged file starts empty. Replays keep the rule in `grudge_first` and `grudge_level`; older replays play as before.

The scar is ink drawn over the page. The fighter's art is never changed, so it works with every fighter, imported ones included. 3D fighters show no scar. Hair or a mask can end up under the scar, because its place is worked out from the shape of the standing sprite.

- Rules and techniques: `crates/engine/src/matchs/grudge.rs`, `grudge_moves.rs` (`Match::bear_grudge`, `Event::Grudge`, engine state 19905); the blades and the wave are hazards of `crates/engine/src/stage_objects/`
- Memory, names and lines: `src/modes/nemesis/`
- Hunt, pages and fight overlay: `src/app/nemesis/` (`Cutscene` kinds 40 to 42)
- Capture: `UME_TOUR=nemesis ultimate-mugen --shots <dir> --res 1280x720 --mute`; `UME_NEMESIS=arcade,ambush,moves,revenge,street,faces` picks parts, `UME_HERO` and `UME_FOE` the fighters

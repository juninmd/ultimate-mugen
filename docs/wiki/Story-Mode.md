## Scrolling stages and wave villains

Each arena has a wide strip in `assets/stages/story/<arena>.png`, one segment per fight (4 waves plus the boss). Wave villains have around 10 % of the protagonist's maximum life (`villain_life_ratio` in `src/modes/story/stages.rs`: 9 % to 12 % depending on archetype). When a wave is defeated the screen is released: the protagonist keeps control and explores the segment freely, a GO arrow shows at the right edge, and the camera only scrolls to the next segment once the player walks to the exit; the next wave then waits frozen off screen (the screen clamp ignores it) and walks in from the right edge once the scroll lands and the screen locks again (`LaneRules::gate`, `Match::lane_scroll_step` in `crates/engine/src/lane.rs`, `App::story_advance_in_place` in `src/app/story/advance.rs`). Upon reaching the rightmost segment at the end of the stage, the stage boss awaits. Regenerate the strips with `python3 tools/story_segments.py`; the original stage art is never modified.

## Animated backdrops

The scrolling backdrop is alive in every segment. While a stage's eight ambient loop frames are loaded (see [Stages](Stages.md)), the renderer rebuilds the strip from the current frame on each draw instead of showing the static PNG: the first segment is the arena itself, the three middle segments are mirror chains of a window of the arena, and the boss segment is the arena flipped. Colour grading follows the same ramp as the baked strip and the 70 px seams are cross-faded with mirrored slices, so the result lines up with the static strip (a unit test compares both pixel by pixel outside the seams). The loop advances every eight simulation ticks, in step with versus mode, and costs no extra texture memory because it samples the frames the stage already loaded.

The layout lives in `src/stage/stages/story_loop.rs` (`runs`, `pieces`, `grade_at`, `seam_mix`) and the drawing in `src/render/story_loop.rs` (`Gfx::draw_backdrop`). The static strip stays as the fallback when no loop frames exist and still defines the strip size. To capture the evidence set, run `UME_TOUR=storyloop target/release/ultimate-mugen --shots <dir>` (add `UME_TOUR_BURST=1` for GIF frames); results are in `screenshots/story-loop/`.

Remaining health carries over between fights and recovers a little after each wave.

## Breakables, food and bonus rounds

Crates and barrels along each strip break when struck and can drop food, a gem or a battery; stages 1 and 3 end with a bonus round (wreck the car, break the stash). See [Stage objects](Stage-Objects.md).

## Street happenings

A stage is not only a row of thugs: each wave brings one happening, announced by a comic caption that says what to do.

| Key | Happening | What it asks for |
|---|---|---|
| `traffic` | something rolls along the hero's lane after a warning on the floor | change lanes, or lure the thugs into it |
| `barrage` | things fall on marked spots | leave the mark |
| `ambush` | two more thugs drop from the roof around the hero | watch both sides |
| `blackout` | only a circle around the hero is lit; the lights flicker back now and then | fight close |
| `bomb` | a bomb with a 12 s fuse bar in the middle of the street | hit it until it is defused (it drops a gem) |
| `reinforce` | two more thugs walk in when one is left, or after 7 s | finish the first ones fast |
| `drums` | three powder drums | blow them up beside the thugs |
| `captive` | a caged fighter | break the cage and the fighter helps for that wave |
| `rival` | a fighter drops in to settle a score and runs below 45 % life | win and take the food left behind |

- **Draw.** `StoryRun::seed` is new for each campaign and kept in the checkpoint. `deal` in `src/modes/story/events/deck.rs` shuffles the happenings per stage: no key repeats inside a stage, and the five stages open differently.
- **Forks.** From the second wave on, two signs at the exit name the happening of each road. The half of the street where the hero stands when leaving chooses it. Restarting a wave with a credit takes the first road.
- **Guest.** The caged ally and the rival are the alternate boss of the stage. When the player uses one of the two bosses, or the sprites of the guest are not downloaded yet in the browser, those cards are left out.
- **Ally rules.** The ally leaves when the wave ends, and the fight is lost if the hero falls even with the ally standing.
- **Boss.** Below half life of the stage boss, the falling things of the arena join the fight at a slower pace.
- **Fairness.** A danger takes 9 % to 14 % of the hero's life and never the last point; a thug loses five times that share and can be knocked out by it.

What rolls and falls in each arena is data in `assets/story/events.toml` (`story-events.toml` beside the executable, or in browser storage, replaces it). Code: rules of a rolling or falling danger in `crates/engine/src/stage_objects/dangers.rs`, the director in `src/modes/story/events.rs` with `events/threats.rs` (dangers and objects), `events/cast.rs` (fighters that come and go), `events/words.rs` and `events/scene.rs` (drawing), captions and signs in `src/app/story/street_events.rs`. The art comes from `python3 tools/story_events_art.py`.

`UME_EVENT=<key>` (or `?e2e=1&e2e_event=<key>` in the browser) forces one happening. Capture with `UME_TOUR=events ultimate-mugen --shots <dir> --res 1280x720 --mute`; `UME_EVENTS_PLAY=1` makes the CPU play every wave of the campaign instead. Browser check: `STREET_EVENT=<key> node scripts/web/events-smoke.js web/dist`.

### Street life

On top of the happening of the wave, the street itself is alive: three seconds into a wave, and every eight after that, something from that place crosses the fight. Each arena has its own set, and two waves in a row never deal the same ones.

| Arena | What happens there |
|---|---|
| Colonial square (`brazil`) | popcorn vendor, bikers, thief and patrol car, stray dog, pigeons, cattle, rats, rain, heat |
| Neon city (`neon`) | noodle vendor, bikers, thief and patrol car, rats, delivery drone, cat, pigeons, rain |
| Bamboo grove (`bamboo`) | monkey, boars, cattle, crows, rain, gale |
| Crater (`volcano`) | earthquake, heat, rats, vultures, bikers, stray dog |
| Rooftop (`dojo`) | gale, cat, crows, noodle vendor, rats, rain |

| Key | Trouble | What it does to the fight |
|---|---|---|
| `vendor` | a street vendor stops with the cart | leaves a snack; two blows break the cart, spill the food and upset the vendor |
| `bikers` | four riders, one after the other | run over whoever is on their lane; one blow drops a rider, who leaves a prize |
| `chase` | a thief with a sack, then the patrol car | drop the thief for two sacks of loot, then get out of the car's way |
| `dog`, `cat` | a stray runs by | takes food off the floor and trips whoever is in front |
| `monkey` | a monkey runs by | steals food off the floor and gives it back when hit |
| `birds` | a flock drops its mess on marked spots | luck for the hero (15 % energy), disgust for a thug (a short freeze) |
| `cattle` | a cow, an ox, then a bull | the first two shove, the bull charges for 14 % |
| `boar` | two boars charge | two blows drop one, which leaves a roast |
| `rats` | a pack of rats | trips whoever does not jump |
| `drone` | a delivery drone | one blow and the delivery is yours |
| `rain` | puddles and thunder | whoever runs through a puddle slides |
| `heat` | haze and a harsh sun | dries everyone's energy; two coconuts bring it back |
| `wind` | gusts | push everyone, more in the air; crouching holds the ground |
| `quake` | three tremors, each announced by *JUMP!* | whoever stands falls and loses 5 % |

- **The neighbour.** In the square and in the neon city, a man who lives on the street sits by the wall with his dog. He calls out what is coming before it arrives, and shares his coffee once with a hero below 75 % life. Nothing can hit him.
- **Fairness.** Whatever charges shows its lane on the floor first; a wave whose happening already uses the road gets no second convoy; a boss fight only gets weather or a quake.
- **Animals.** Only the ones that charge or steal (boar, monkey) react to a blow.

The cast, sizes, speeds, prizes and arenas are data in `assets/story/events.toml` (`[things.*]`, `[life.*]`, `[arenas.*]`). Code: passers-by, blows on them and the quake in `crates/engine/src/stage_objects/passersby.rs`; the director in `src/modes/story/events/life.rs` with `life/` (`trouble`, `acts`, `turns`, `witness`, `neighbour`, `sky`, `speech`, `words`, `scene`); balloons and lettered cries in `src/app/story/street_talk.rs`; haze, exhaust and siren light in `src/fight/vfx/street_sky.rs`; rain and leaves in `street_storm.rs`; sounds in `src/sound/audio/street_sfx.rs`. The sprites come from CC0 models, see `assets/props/story/CREDITS.md`.

`UME_LIFE=<key>` (or `?e2e=1&e2e_life=<key>` in the browser) forces one trouble. Capture with `UME_TOUR=life ultimate-mugen --shots <dir> --res 1280x720 --mute`; add `UME_LIFE_FILM=1` to film each scene with computer pilots. Browser check: `STREET_LIFE=<key> node scripts/web/life-smoke.js web/dist`.

## Comic pages

Every screen between two story fights is a page of a living comic book: ink borders, halftone, focus lines, balloons and hand-lettered sounds. The pictures inside the panels are the sprites and the stage art the game already ships; no art is added.

| Page | What it shows |
|---|---|
| Stage opening | the stage as a wide establishing panel, the hero, and the boss still in silhouette |
| Final boss talk | the two rivals face to face, their lines in balloons; words in capitals or ending in `!` shake |
| Spare or finish | the two outcomes side by side, the chosen one in colour |
| Stage clear | the knockout of that very fight, redrawn from the last frame of the match, plus the score and the next stage |
| Defeat | the hero on the ground on a cold page, with the way back |
| Story complete | a cover made of the knockouts of the whole run |

The knockout pictures come from the **journey** (`src/app/journey.rs`): when a foe falls, the pose, place, palette and stage of both sides are copied (`src/render/still.rs`), never a screen capture, so a picture costs a few bytes and no texture memory. At most 10 are kept and they start over with a new run. A foe standing far away or hidden behind the winner is moved so that both can be seen.

*Reduce motion* shows each page already settled. Code: the drawing kit in `src/toolkit/comic/` (`panel`, `tone`, `lettering`, `balloon`), the actors in `src/app/comic_cast.rs`, one file per page in `src/app/story/pages/`. Panels are cut by a convex clip on the CPU (`crates/render/src/clip.rs`), so a slanted panel adds no draw call. Capture with `UME_TOUR=comic ultimate-mugen --shots <dir> --res 1280x720 --mute`; `UME_COMIC=intro,talk,defeat,cover` picks pages and `UME_HERO=<name>` the fighter.

## Pacts of the Streets

The end of each of the first three stages (Back Alleys, Subway, Bamboo Grove) opens a two-panel comic decision before the stage-clear page: the player answers a named street witness with left/right, a tap on either panel, and the answer is kept for the rest of the run. The three decisions (Tereza's captured lookout, Otávio's train, Nina's word for the rooftops) change the next stage's crowd, extra wave foe, helper cameo, street happenings, carried life, score and rooftop boss life; the tally picks one of three Pact endings (**Lantern**, **Iron**, **Shadow**) appended to every fighter's epilogue, and the rooftop prefight line follows the same tally. Witnesses return on the next stage opening and the fight HUD shows a three-sigil ribbon of the choices made so far.

Texts live in `assets/story/pacts.json` (English, Portuguese and Spanish, with `{boss}` placeholders on the rooftop lines; a test checks every field and placeholder parity). Rules are pure data in `src/modes/story/pact.rs`, the page is `src/app/story/pages/pact.rs`, witness and HUD drawing in `src/app/story/pact_witness.rs`. Checkpoints are version 3: `pacts`, the mercy choice, the chosen helper, the prefight page and the road choices survive Resume; a version 1/2 save loads, fills any earlier road choices with the main road and reopens the pending decision for its stage. Capture with `UME_SHOTS_ONLY=story-pacts ultimate-mugen --shots <dir> --res 1280x720 --mute`.

## Road branches

After the campfire of the Neon stage (stage index 1) and the Volcano stage (index 3), the run stops on a two-card **Choose Your Road** comic page before the next stage intro. Left card is the **Main Road** (`+12%` carried life); right card is the **Alternate Road** (`+2500` score and the stage's `alt_boss` for the upcoming boss fight). Left/right keys, `OK` (main road) or a tap on a card decide; the choice is asked exactly once per branch point and the active route resets after the next boss is cleared. Rules and rewards are pure data in `src/modes/story/branch.rs` (`BRANCH_CLEARED`, `apply`, `pending`, `active_from_choices`), the page is `src/app/story/pages/branch.rs`, and `StoryRun.branch_choices` is the append-only history while `branch` is the route active for the current stage. The checkpoint is version 3: a v3 save with fewer choices than `max_choices(stage)` reopens the pending road page, corrupt road values reject the save, and v1/v2 saves migrate to all-main-road. Capture with `UME_SHOTS_ONLY=story-branch ultimate-mugen --shots <dir> --res 1280x720 --mute`.

## Final boss and epilogues

Before the final fight, after the spare-or-finish choice, the player may call a **helper**: left and right cycle the native roster (or `GO SOLO`), confirm accepts. The helper fights beside the hero as a CPU teammate in that fight only (`src/modes/story/helper.rs`, `src/app/story/helper.rs`); if the hero falls, control passes to the helper. Web hook: `?e2e=1&e2e_helper=1` jumps to this screen, smoke script `scripts/web/helper-smoke.js`.

The last stage (Kingpin Rooftop) ends against **Valdric Morn**, commander of the Red Star Empire and the kingpin behind the street gang. A player who picked Valdric faces **Kaito Arashi** instead (`final_boss` in `src/modes/story/epilogue.rs`, which reads the last entry of `STAGES`).

Beating the final boss plays an epilogue before the `STORY COMPLETE` card. Every fighter of the roster has its own, in English, Portuguese and Spanish, made of five pages:

| Page | Scene | Content |
|---|---|---|
| 1 | Rooftop at night, boss on the ground | the boss speaks to this fighter |
| 2 | Rooftop, fighter in the victory pose | the fighter answers |
| 3 | The fighter's home scenery at dawn | narration |
| 4 | Home scenery in daylight, victory pose | narration |
| 5 | Home scenery, dimmed | `THE END` card with the fighter and the epilogue title |

The scenery is the illustration of an existing stage with a slow pan, drifting light motes, letterbox bars, a fade when the scene changes and text typed letter by letter. `OK` reveals the line and then advances, `ESC` skips to the final card.

The fighter on screen plays its own animations: the walk cycle (`20`) carries it into the home scene, the taunt (`195`) or win pose (`181`) plays while it answers, and the win pose closes the story. Animations a fighter does not have fall back to the next one in the chain and finally to idle (`src/modes/story/epilogue_pose.rs`).

Texts live in `assets/story/epilogues.json`, keyed by fighter id. A fighter with no entry (imported M.U.G.E.N characters or custom ones) gets an invented epilogue: one of the `*:tale1` to `*:tale6` templates, picked by a stable hash of the fighter id, with `{name}` replaced by the fighter's display name. `*` stays as the last resort when the name is empty:

```json
{
  "mika": {
    "scene": "neon",
    "title": { "en": "Storm Season", "pt": "Temporada de Tempestade" },
    "boss": { "en": "Line the final boss says to this fighter." },
    "reply": { "en": "The fighter's answer." },
    "pages": [{ "en": "First narration page." }, { "en": "Second narration page." }]
  }
}
```

`scene` is any built-in stage id. A missing language falls back to English. To change or add epilogues without rebuilding, save a file with the same shape as `story-epilogues.json` next to the executable (or in browser storage): its entries replace the bundled ones fighter by fighter.

Code: data and lookup in `src/modes/story/epilogue.rs`, flow in `src/app/story/epilogue.rs`, drawing in `src/app/story/epilogue_draw.rs` and `epilogue_text.rs`. Evidence in `screenshots/story-epilogues/`, captured with `UME_TOUR=epilogue ultimate-mugen --shots <dir> --res 1280x720 --mute`; the browser check is `node scripts/web/epilogue-smoke.js web/dist`.

The loading screen is no longer a hero-versus-villain card in the story. Wave fights show a stage card (stage number, title, wave and hero name; `src/app/story/stage_card.rs`) so no enemy is exposed; the classic versus screen is kept for boss fights only, with a BOSS tag and the stage title over it.

Clearing a stage boss now pays a life bonus on top of the boss bonus: `StageTally` (`src/modes/story/tally.rs`) gives `remaining life x 2000 x stage number`, and the Stage Clear screen lists both (`STAGE BONUS +n   LIFE +n`). The browser hook `?e2e_clear=1` opens that screen for smoke checks.

Story juice (`src/fight/vfx/story_juice.rs`, active only while lane rules are on): footstep dust while the hero walks, sparkles over pickups, a `K.O.!` pop-up with ring and sparks when a foe falls, a ring and sound when the screen is released, and an animated GO cue (pulse plus sliding chevrons). Everything is procedural, no sprite is touched.

When the scroll lands and the screen locks again, `story_juice` adds a screen shake, a thud, rings on both screen edges and dust bursts under the waiting wave; while the hero is below 25 % life the vignette pulses.

# Game modes

**English** · [Português (BR)](pt-BR/Modos-de-Jogo.md)

The main menu is two columns of tiles: Up and Down walk the whole list, Right and Left change column. On the fight modes of the first column Left cycles the CPU difficulty from 1 to 8.

The main menu offers single fights (Arcade, Versus CPU, 2 Players, Training, CPU vs CPU) and three team modes. The select screen has a mode chip (`<` `>` or `M`) that cycles Versus CPU, 2 Players, CPU vs CPU and the team modes; in a team mode a size chip (`-` `+` or `Q` / `E`) picks the squad. The web build allows up to 7 per side; native Android and iOS cap at 5 because their sprite atlas is 2048.

| Mode | Fighters in play | Round ends when |
|---|---|---|
| Team · Sequence | 1 per side, the next teammate enters after a KO; the winner keeps its life | one side runs out of fighters |
| Team · Parallel | the whole team at once (2 to 7), each team starting on its own side of the screen, leader in front and the rest at random spots behind it (seeded, so replays match); `Tab` hands your controller to the next teammate | every member of a side is KO'd |
| Team · Tag | 1 active + the rest on standby (2 or 3 per side) | every member of a side is KO'd |

With more than two fighters on screen every fighter carries its side color (the `[hud]` `p1_tint` / `p2_tint`, or blue/orange with `colorblind`): a ring on the floor under its feet that stays on the ground during jumps, a ▼ and a small life bar over its head, and a `P1` / `P2` tag over the fighter each player controls.

## Fights told as a comic

Arcade, Story, Power Arena and Boss Mode carry the comic look of the [story pages](Story-Mode.md#comic-pages) into the fight. The other modes keep the classic look. `Mode::told_as_a_comic` (`src/app/mode.rs`) is the only switch.

| Moment | What it shows |
|---|---|
| Heavy hit, guard break, clash, wall shatter, boss stun, transformation | a hand-lettered sound over a small translucent star; light hits stay clean and two sounds never share the same instant |
| Deciding blow and boss stun | two ink frames (silhouettes, focus lines, two flat colours) for 0.17 s, in place of the white flash |
| Super | the cut-in is a slanted panel with halftone and focus lines |
| New form | the same panel, with the name of the form lettered large and the fighter in the caption; it takes the place of the banner |
| Combo | the number is lettered over a small star, with damage and scaling in a cream strip |
| Lines and announcements | balloons that point at the fighter who speaks, cream strips for banners, the kill feed, the street score of Story and the first-fight tips |
| Cutscenes | the place is lettered in the corner; lines are written in a window at the bottom, with the portrait of the speaker in its left corner. The narrator has no portrait |
| Knockout in a crowded fight | a small panel in the corner with the pose of that knockout |
| Results | a page with the winner, the deciding knockout and the winning line in a balloon |
| Power Arena and Boss Mode setup | the rules in a cream note |

The reduce-flash and *Reduce motion* options skip the ink frames, and *Reduce motion* also shows sounds and panels already settled. No art is added and the shapes go through the same batch as the HUD. Code: drawing kit in `src/toolkit/comic/`, fight effects in `src/fight/vfx/comic/`, ink frame in `src/render/inked.rs`, HUD in `src/fight/hud/comic/`, results in `src/app/results_comic.rs`, cutscene lines in `src/app/cutscene/panel.rs`. Capture with `UME_TOUR=comicfight ultimate-mugen --shots <dir> --res 1280x720 --mute`; `UME_COMIC=arcade,story,arena,boss` picks modes, `UME_HERO` and `UME_FOE` the fighters.

## Arcade / Story Mode

`Arcade` in the main menu runs the Scarlet Eclipse Tournament story campaign with full cutscenes, dynamic villain progression, and secret fighter unlocks:

- **Prologue (`Cutscene kind: 0`).** Each of the 15 native fighters has a unique opening narrative and personal vow before entering the tournament ladder.
- **Dynamic Boss Rotation.** The 8-opponent ladder culminates in a dedicated final boss battle with a tailored pre-boss cutscene and an arena that exists only there:
  - **Tier 0 (First Run):** The supreme architect **Mikazuki Oboro** (`oboro`) in the **Hall of the Eclipse**, which changes in every phase: red moon, black sun, primordial void, and then the **Eye of the Storm** (4 phases).
  - **Tier 1 (After Beating Oboro):** **Garan the Ashen Oni** (`garan`) becomes the main villain at the **Gate of Ashes** and awakens into his Unsealed Oni form, then into the Magma Titan inside the **Heart of the Volcano** (3 phases).
  - **Tier 2 (After Beating Garan):** **Valdric Morn** (`valdric`) ascends as the imperial tyrant on the **Throne of the Red Star** and awakens into Imperial Ascension, then into the Emperor of the Fall on the **Falling Throne** (3 phases).
  - **Tiers 3-8:** **Suzume Kagerou** (`suzume`, 3 phases: Temple of the Crimson Lotus -> Crimson Shadow -> Spectral Garden), **Sylene Vashti** (`sylene`, 3 phases: Glacial Crown -> Endless Whiteout), **Kaname Fuyutsuki** (`kaname`, 2 phases: Sanctuary of the Frost Blade), **Captain Marlow Reyes** (`marlow`, 3 phases: Deck of the Salt Storm -> Ship of the Kraken), **Kuchiki Byakuren** (`byakuren`, 2 phases: Sanctuary of a Thousand Petals) and **Shion Kurogane** (`shion`, 3 phases: Altar of the Black Moon -> Moonless Shrine). Every boss has a dedicated arena, a native-character base, tuned life/attack/defence/speed, passive regeneration floors and AI levels per phase.
  - **Subsequent Clears:** Rotates cyclically among all 9 bosses. If the player selects the active villain, the engine shifts to the next boss in the rotation to prevent mirror fights.
  - **Story routes and rival dialogues (`Cutscene kind: 10`).** Every native hero (17 routes) owns a bundled Arcade story with two rival matches, themed stages and a pre-fight rival dialogue before each rival match; clearing each boss plays its own pre-fight, phase-transition and defeat dialogue. Text is authored in Portuguese, English and Spanish in `src/modes/boss/story/` and `src/modes/boss/catalog/`.
- **Every final boss gets its own last trial.** The last phase of a boss is a fight about the arena, not only about life bars. `RITES` in `src/modes/boss/catalog.rs` says which trial a boss has, and the scene before it is always `Cutscene kind: 21`.
  - **Heart of the Volcano (Garan, phase 3).** Beaten as Unsealed Oni, Garan brings the Gate of Ashes down into the throat of the volcano, where a chained heart of magma beats behind the fight. He opens every round as **Magma Titan** (`form = 5`) in an arena 3324 px wide, with no platforms and no ring out.
    - **Magma armor.** No blow, special or super hurts him while the armor is whole; they all show `IMMUNE`. The gauge under his life bar says so.
    - **Geysers are the key.** Vents along the floor boil before they blow, and the sign `LURE HIM!` shows that it is time to bring him there. A geyser that catches him cracks the armor for 6 seconds: he is stunned for the first 2, everything hurts him, and each clean blow takes at least 3% of his life. One opening never takes more than one of his five bars; then the armor closes and throws everybody back.
    - **The same geyser burns you.** `GET OUT!` means that you are the one on the vent. A **lava wave** along the floor (`JUMP!`) and a **blade of burning air** at head height (`DUCK!`) come between the geysers, and all of them come faster as he loses life. Each one takes 8% of life, never the last point.
    - The helper of the CPU knows the trick too: it stands behind a boiling vent and waits for him to come.
    - Code: `crates/engine/src/matchs/ordeal/rite.rs` and `crack.rs`, `crates/engine/src/ai/ordeal/caldera.rs`, `src/stage/caldera.rs`. Art comes from `tools/caldera/build.py`. Capture with `UME_SHOTS_ONLY=finale UME_FINALE=caldera`; in the browser, `?e2e=1&e2e_arcade_boss=1&e2e_arcade_rung=2` and *Arcade* opens straight at this phase.
  - **Ship of the Kraken (Marlow, phase 3).** Beaten as Sea Captain, Marlow goes down with his deck and comes back on a ghost ship in the arms of the kraken. He opens every round as **Captain of the Abyss** in an arena 3324 px wide, with no platforms and no ring out.
    - **Body of tide.** Blows, specials and supers pass through him and show `IMMUNE`. Only a cannonball makes him solid.
    - **Six cannons are the key.** They stand along the deck, one every 554 px. A green lamp and an arrow mean that a cannon is loaded: any attack beside it lights the fuse, and it fires at the captain by itself, on whichever side he is. The ball breaks him open for 6 seconds, with the same rules as the cracked armor above: stunned for the first 2, at least 3% of his life for each clean blow, one life bar at most. He can jump over the ball. A cannon takes 10 seconds to load again, so keep moving to the next one.
    - **The sea attacks too.** A **wave** washes the deck (`JUMP!`), the **boom** of the mast swings at head height (`DUCK!`) and the **arms of the kraken** burst through the planks where you stood (`RUN!`). Each one takes 8% of life, never the last point. While they rage he stands and commands them.
    - A CPU helper dodges, walks to the nearest loaded cannon and fires it.
    - Code: `crates/engine/src/matchs/ordeal/battery.rs`, `crates/engine/src/ai/ordeal/deck.rs`, `src/stage/ghost_deck.rs`. Art comes from `tools/ghost_deck/build.py`. Capture with `UME_SHOTS_ONLY=finale UME_FINALE=deck`; in the browser, `?e2e=1&e2e_arcade_boss=6&e2e_arcade_rung=2` and *Arcade* opens straight at this phase.
  - **Falling Throne (Valdric, phase 3).** Beaten as Imperial Ascension, Valdric drags his whole hall out of the tower and fights while it plunges from the sky. He opens every round as **Emperor of the Fall** in an arena 3324 px wide, with no platforms and no ring out.
    - **Imperial shield.** Three pillars, one every 554 px, feed a shield that turns everything away and shows `IMMUNE`. A beam ties each standing pillar to him.
    - **Break the pillars.** Any attack beside a pillar takes one of its 3 crystals. When the third pillar falls his attacks go out, he is dragged down beside that pillar and the shield drops for 6 seconds, with the same rules as the cracked armor above: stunned for the first 2, at least 3% of his life for each clean blow, one life bar at most. Then the pillars rise again.
    - **The star fires back.** A **laser** from the sky starts behind you and sweeps 264 px along the floor (`RUN!`). If it crosses a pillar it takes 2 crystals, so luring it is the fast way. A **shockwave** runs along the floor (`JUMP!`) and an imperial **lance** flies at head height (`DUCK!`). Each one takes 8% of life, never the last point. While they rage he stands and commands them.
    - A CPU helper dodges and goes from pillar to pillar.
    - Code: `crates/engine/src/matchs/ordeal/shrine.rs`, `crates/engine/src/ai/ordeal/throne.rs`, `src/stage/skyfall.rs`. Art comes from `tools/skyfall/build.py`. Capture with `UME_SHOTS_ONLY=finale UME_FINALE=throne`; in the browser, `?e2e=1&e2e_arcade_boss=2&e2e_arcade_rung=2` and *Arcade* opens straight at this phase.
  - **Endless Whiteout (Sylene, phase 3).** Beaten as the Frozen Queen, Sylene brings the aurora down as a blizzard. She opens every round as **Empress of the Whiteout** in a white court 3324 px wide, with no platforms and no ring out.
    - **Heat.** A bar over each fighter's head holds 14 seconds of heat. It drains by the second, twice as fast while standing still. Above the white mark the fists burn. Below it the cold sets in, and at zero the fighter freezes for 1.4 seconds.
    - **Bonfires.** Three braziers, one every 554 px, fill the bar in about a second and a half.
    - **Ice mantle.** Nothing hurts her, but a blow with burning fists breaks one of the 5 shards that circle her and costs some heat. When the last one breaks the mantle melts for 6 seconds, with the same rules as the cracked armor above.
    - **Winter fights back.** Ice thorns run along the floor (`JUMP!`), a **gale** blows at head height (`DUCK!`) and puts out every bonfire it crosses, and icicles fall where you stood (`RUN!`). Any attack beside a dead bonfire lights it again (`LIGHT IT!`); left alone it comes back after 9 seconds. Each peril takes 8% of life, never the last point. While they rage she stands and commands them.
    - A CPU helper warms up, carries the fire to her and lights dead bonfires.
    - Code: `crates/engine/src/matchs/ordeal/hearth.rs`, `crates/engine/src/ai/ordeal/whiteout.rs`, `src/stage/whiteout.rs`. Art comes from `tools/whiteout/build.py`. Capture with `UME_SHOTS_ONLY=finale UME_FINALE=whiteout`; in the browser, `?e2e=1&e2e_arcade_boss=4&e2e_arcade_rung=2` and *Arcade* opens straight at this phase.
  - **Moonless Shrine (Shion, phase 3).** Beaten under the Black Moon, Shion steps back into the night. He opens every round as **Shadow of the Black Moon** in a shrine 3324 px wide, with no platforms and no ring out.
    - **Moonlight.** Three beams walk the map from edge to edge. In the dark he is only a silhouette and every blow goes through him. While a beam is on him he is flesh, for blows of any kind. After 3 blows in the light he slips away with a burst of wind.
    - **Mirrors.** Three bronze mirrors stand one every 554 px. Any attack beside a mirror **while a beam shines on it** (`STRIKE!`) throws the light at him wherever he is and pins the shadow for 6 seconds, with the same rules as the cracked armor above. A used mirror stays dull for 8 seconds. Struck in the dark it does nothing (`WAIT FOR LIGHT!`).
    - **The night fights back.** Thorns of shadow run along the floor (`JUMP!`), a red blade crosses at head height (`DUCK!`) and claws rise where you stood (`RUN!`). Each takes 8% of life, never the last point. While they rage he stands and commands them.
    - A CPU helper waits by a mirror for the light and strikes him when a beam reveals him.
    - Code: `crates/engine/src/matchs/ordeal/moon.rs`, `crates/engine/src/ai/ordeal/moonless.rs`, `src/stage/moonless.rs`. Art comes from `tools/moonless/build.py`. Capture with `UME_SHOTS_ONLY=finale UME_FINALE=moonless`; in the browser, `?e2e=1&e2e_arcade_boss=8&e2e_arcade_rung=2` and *Arcade* opens straight at this phase.
- **Choose the final boss (`Cutscene kind: 9`).** After you pick your fighter, a screen shows every final boss in their own arena, with the number of phases. Left/Right or a tap walk the bosses, Enter/A or the button confirms, Esc/B goes back to the fighters. The cursor starts on the villain of the rotation (tagged `MAIN VILLAIN`), so confirming right away plays the classic order. The choice stays for the whole run and its rematches. Your own fighter and your co-op partner are never on the list; any other fighter with `"boss": true` joins it. The screen is skipped when fewer than two bosses are installed, or when the fighter has its own [route file](Route-Files.md). Code: `src/app/arcade/boss_choice.rs`, `src/app/cutscene/boss_pick.rs`; the strip of faces is shared with the ally screen (`pick_strip.rs`). Browser check: `node scripts/web/boss-choice-smoke.js web/dist`. Evidence: `UME_SHOTS_ONLY=finale UME_FINALE=choice ultimate-mugen --shots <dir>`.
- **Automatic stages.** Arcade skips stage select completely: the first fight picks its stage with the same ladder rotation as later fights (`(index * 3 + 1) % stages`), bosses use their own arena, later boss phases use the spirit stage, and a [route file](Route-Files.md) stage overrides the choice. Back from the intro or VS returns to character select. Versus, Training, Survival, Team and other modes keep the stage grid. Code: `src/app/arcade/stage.rs`, `src/app/arcade/flow.rs`.
- **Nemesis.** Whoever beats you learns a move, gets a scar and cuts in line a few fights later. See [Nemesis](Nemesis.md).
- **Rounds.** Every opponent of the ladder falls in a single round. Only the final boss keeps the *Rounds to win* setting, with a minimum of two wins, so there is always a round 2. From round 2 on the boss is **enraged**: 25% more attack, 25% more defense, a full power gauge, an aura and a warning on screen, whoever won round 1. A boss that lost the round before also transforms, in every phase of the fight, and phases 2 and 3 open every round in their own form. The three phases of Oboro are three fights, each with its own rounds. Code: `App::arcade_rules` in `src/app/arcade/finale.rs`, `crates/engine/src/matchs/fury.rs`; replays keep the rule (`final_boss`).
- **Five life bars, four transformations.** Every boss met in the arcade has **5x the life**, drawn as five stacked bars with the count beside them, and the round clock grows by the same 5x. This covers each phase of the final boss and a rival whose file has `"boss": true`; Boss Mode keeps its own numbers. The final boss always has at least **four transformations**: a fighter with fewer gets the missing ones on top of its own, each with a name, colors and aura, and a fighter with more keeps all of them. Each lost bar brings the next form, for free and as soon as the boss stands with control, so no form is skipped when a combo takes two bars at once. A phase that opens in a later form climbs only what is left. An added form is worth 10% more attack than the one before and, like every form, 15% more damage taken without a guard; it brings no new move. Names and colors: `src/modes/boss/ascents.rs`; building the forms: `crates/native/src/extra_forms.rs`; the climb: `crates/engine/src/matchs/arcade_boss.rs`.
- **Boss Empowerment & Oboro Phases.** When fighting as the arcade final boss, villains receive true boss status (`boss = true`, 2000 HP, 125% attack multiplier, boss AI level, power gauge auto-generation, aura VFX, and a dedicated `CHEFE FINAL` banner). When facing Oboro:
  - **Phase 1:** Oboro fights with flight, shadow teleportation, super speed, and his first awakening (**Véu Desperto**, `form = 1`). If Oboro loses a round during the match, he automatically breaks his seal at the start of the next round (`Match::awaken_defeated_boss`).
  - **Phase 2 (Awakening: Absolute Eclipse - `Cutscene kind: 3`):** When the stolen body arc below does not happen, defeating the boss the first time triggers the **Awakening: Absolute Eclipse** cutscene (`kind: 3`), launching Phase 2 (`Match::awaken_boss_phase(2)`) where Oboro starts in **Eclipse Absoluto** (`form = 2`) with boosted max life (`1.15x`), dark regeneration, accelerated meter gain, level-8 AI, and Phase 2 moves (*Corte do Eclipse Carmesim*, *Chama do Eclipse Eterno*, *Julgamento do Eclipse Absoluto*).
  - **Phase 3 (Climax Battle Cutscene - `Cutscene kind: 4` & Supreme Awakening):** Defeating Oboro in Phase 2 triggers an animated supersonic combat clash cutscene with striking animations, weapon sparks, and speedlines where Oboro ascends into his ultimate celestial form: **Eclipse Primordial** (`form = 3`). Phase 3 features supreme stats (1.62x attack, 1.48x defense, 1.30x life), supernova cyan aesthetic, enhanced AI, and exclusive moves (*Colapso Primordial*, *Supernova do Eclipse Primordial*).
  - **Phase 4 (Storm Sovereign - `Cutscene kind: 21`):** The last phase is a different fight. The hall collapses into the **Eye of the Storm**, as wide as the Power Arena map (5540 px) and with no platforms and no ring out, and Oboro opens every round as **Storm Sovereign** (`form = 5`):
    - **Immune to magic and skills.** Specials, supers and projectiles bounce off and show `IMMUNE`. Only normal attacks and throws (hit attributes `NA` and `NT`) hurt him. Each clean one takes at least 4% of his life, so weak normals still count and five of them empty one of his five bars, and he neither heals nor loses life any other way.
    - **Five hits and the globe.** Five pips under his life bar count the clean hits. At the fifth he takes back control and releases a **wind globe** that throws everybody within 440 px away. The count then starts over.
    - **The arena attacks too.** Lightning rods glow and the lane lights up before each hazard, and a sign says what to do: a **ground ray** (`JUMP!`), a **wind blade** at head height (`DUCK!`) and **chained lightning bolts** on your position (`RUN!`). Each one takes 8% of life, never the last point, and guarding does not stop it. While he commands them he stands open and does not block, so that is the moment to close in and punch. Hazards come more often and in combinations as he loses life, and round 2 starts one step up.
    - Code: `crates/engine/src/matchs/ordeal.rs` and `ordeal/` (rules, globe, hazards), `crates/engine/src/ai/ordeal.rs` (CPU fighters dodge too), `src/stage/storm_eye.rs`, `src/fight/hud/ordeal_alert.rs`. Art comes from `tools/storm/build.py`. Capture with `UME_SHOTS_ONLY=finale UME_FINALE=storm`; in the browser, `?e2e=1&e2e_arcade_boss=0&e2e_arcade_rung=3` and *Arcade* opens straight at this phase.
  - **Finishing Strike Cutscene (`Cutscene kind: 5`) & Shattered Eclipse:** Every final boss has a defeat cutscene. Defeating Oboro's supreme form triggers a climactic finishing blow cutscene where the hero delivers a supersonic decisive strike, an anime impact frame, shatters Oboro's cursed blade, and breaks the eclipsed moon into radiant golden dawn rays.
- **Optional CPU ally (`Cutscene kind: 8` and `7`).** After the pre-boss cutscene, and only then, a screen asks who fights beside you. Left/Right walk the roster, Enter/A or a tap confirms, Esc/B or the first tile goes on without help. The ally is a CPU teammate (2 versus 1, or 3 versus 1 in co-op) for every phase and rematch of that run, gets an arrival cutscene, and is named in the ending. Code: `src/app/arcade/ally.rs`, `src/app/cutscene/ally_pick.rs`.
- **The stolen body (`Cutscene kind: 16` to `20`).** One villain does not wait for phase 2. When phase 1 falls he takes over **your** fighter, and the arcade changes hands:
  1. `16` shows the possession and `17` asks who will free your fighter. You have to choose, and the list never holds the possessed fighter, the villain or somebody already in your team.
  2. You face your own fighter, in the palette you picked and drawn in the violet of the eclipse. It is one extra rung in the ladder: a single round in the red moon arena.
  3. `19` brings both back: phase 2 is against **the villain and your fighter at the same time**, and the round ends only when both are down. The possessed fighter returns with 60% of the life and a CPU level capped at 5, and is never treated as a boss: one life bar, no opening form, no rage.
  4. `20` frees your fighter, who comes back to your hands for phase 3, the storm and the ending. A CPU ally or a co-op partner stays beside you through all of it.

  Losing any of these fights and choosing the rematch repeats the same fight. The arc is skipped with a [route file](Route-Files.md) or when nobody else can be chosen; then phase 2 opens with scene `3`. Code: `src/app/arcade/possession.rs`, `src/app/cutscene/possession.rs`, `Match::possess` in the engine. Browser check: `node scripts/web/possession-smoke.js web/dist`. Captures of the whole arc: `UME_TOUR=possession ultimate-mugen --shots <dir>`.
- **Interludes (`Cutscene kind: 11` to `15`).** Five short scenes fill the climb, each boss with lines of its own (`src/modes/boss/voices.rs`):
  - `11` **The throne watches**, a quarter of the way up: the rival you just beat kneels and tells the boss about you.
  - `12` **The nightmare**, halfway: your fighter faces their own shadow, which answers with your own victory quote.
  - `13` **The eve**, before the last rival: a beaten rival catches up and gives a hint about that boss.
  - `14` **Standing again**: the first time you lose to the final boss and choose the rematch, once per run.
  - `15` **After the credits**: if you read the ending to its last page, the next villain of the rotation shows up.

  Ladders with fewer than three rivals and route files have no interludes. Code: `src/app/arcade/interlude.rs`, `src/app/cutscene/interlude.rs`, `interlude_scenes.rs`.
- **Directed cutscenes.** Each arcade scene is a `Shot` (`src/app/cutscene/direction.rs`, `scenes.rs`): a camera plate, a camera move, the actors with pose and path, and one effect. `stagecraft.rs` plays it with the sprites of the fighters, `plates.rs` loads the art, `titles.rs` writes the title cards. *Reduce motion* freezes the camera and the shakes.
- **Film language in the cutscenes.** Pages change with a slash that cuts the picture in two, or with the previous picture breaking like glass before an awakening and a defeat (`transition.rs`). Each arena has its own weather: petals, embers, snow, rain, feathers, pollen or motes (`weather.rs`). Fighters get a contact shadow, a rim light in the colour of the scene and a reflection on wet floors (`lights.rs`), a blow lands in two ink frames without a white flash (`impact.rs`), and a face-off opens with the eyes of both rivals (`eyes.rs`). Words in capitals or ending in `!` shake while they are being written. The page about the eight fallen rivals shows the knockouts of that run and the last ending page turns into a champion cover made of them (`memories.rs`). *Reduce motion* and reduced flashes skip the cuts, the shaking and the impact frames. Capture with `UME_TOUR=cuts` (`UME_FINALE=<bosses>`, `UME_CUTS=<scenes>`).
- **Character Ending Cutscenes (`Cutscene kind: 2`) & Oboro Unlock.** Following the defeat cutscene, the player's character-specific ending cutscene plays (`src/app/cutscene/endings.rs`) with personalized victory epilogue narrative. Completing the ladder unlocks **Mikazuki Oboro** on the character select screen, advances the villain rotation, and returns directly to the Main Menu (`Screen::Menu`).

## Story (brawler stages)

`Story` in the main menu is a Final Fight / Sengoku style run: five stages, each a few **waves of street thugs fought all at once** (1 versus 2 to 4, using the simultaneous-team rules) closed by a **stage boss**.

- **Stage checkpoints.** Clearing a stage saves the next stage, fighter, palette, life, score and credits in one local checkpoint. Open Story again and select **Resume** to start that stage, or **New campaign** to choose a fighter. A new campaign replaces that checkpoint when it clears a stage. Finishing the campaign clears the checkpoint. Saves are stored in `story-checkpoint.json` beside the executable or in browser storage.
- **Structure & right-scrolling progression.** Stage = 4 waves + 1 boss along a wide stage strip (`assets/stages/story/<arena>.png`). As each wave of street thugs is defeated, the protagonist advances to the right while the camera scrolls smoothly into the next stage segment (`Match::lane_scroll_step`, `App::story_advance_in_place`), culminating in the **stage boss** at the far right end of the stage. Backdrops: Back Alleys (Brazil square), Subway (Neo-Metropolis), Bamboo Grove, Industrial Area (Volcanic Crater) and the Kingpin Rooftop (Dojo). Bosses: Bruno, Marlow, Lian, Garan, Valdric. Picking a boss as your fighter swaps in the alternate (Daichi, Kaname, Shion, Haruki, Kaito).
- **Wave villain & boss tuning.** Wave villains have around 10 % of the protagonist's maximum life (`9 %`–`12 %` via `villain_life_ratio` in `src/modes/story/stages.rs`) so waves play like brisk beat-'em-up encounters; stage bosses at the end of the stage get 150 % life and 110 % attack.
- **Life carries over.** The bar you end a wave with is the bar you start the next with, plus 20 % after a wave and 60 % after a stage (the "food pickups" of the arcade originals).
- **Breakables, food and bonus rounds.** Every fight has crates or barrels that break when struck and may drop food (apple +12 %, pizza +25 %, roast +50 % life), a gem (score) or a battery (power). After the bosses of stages 1 and 3 a bonus round starts in place: wreck the car or break the whole stash before the clock runs out. Rules, data file and art: [Stage objects](Stage-Objects.md).
- **Credits.** You start with 3 credits; a KO offers *Continue* (resumes the same fight with 60 % life) until they run out.
- **Score.** The engine's `ScoreTotal` of the fight plus a wave bonus (500 x stage, boss x4).
- **Difficulty.** CPU level rises with the stage and +2 on bosses (cap 8).
- **Rebinding conflicts.** In Controls, binding a key that another action of the same player uses swaps the two keys and says so; binding a key the other player already uses is allowed but shows a warning (`KeyMap::conflicts`, `src/input/keybinds/conflict.rs`; `UME_SHOTS_ONLY=keys` captures it).
- **Walking the street (depth lanes, Final Fight style).** In story fights up and down walk in depth: a tap takes one step (`STEP`, 8 units), holding keeps walking, and it also works in the air. Up no longer jumps, so jumping has its own button and never waits to find out whether a press was a tap. The keys are those of the [3D arena](Arena-3D.md): jump P1 `Z` / pad `R2` / `JUMP` on the virtual pad, dodge P1 `X` / `R1` / `DODGE` (a quick hop in depth that cannot be hit for 11 ticks), guard P1 `C` / `L1` / `GUARD` (P2 `Num -`, `Num +`, `Num *`; all rebindable). Down, then jump, is the super jump, and motions such as down, down-forward, forward still read. There is no crouch for the player in story mode. Each stage limits the band to its real floor (`lane_far` / `lane_near` in `src/modes/story/stages.rs`). Strikes and shots connect, and bodies push each other, only within 14 units of depth (`Match::lanes`, `crates/engine/src/lane.rs`; the walk is in `lane/stride.rs`, the depth of shots, helpers and effects in `lane/depth.rs`). Two foes at a time line up with the hero and the others wait on another lane (`lane/tactics.rs`). A ring marks the hero and an orange ring marks each foe within reach of the hero's lane (`src/render/street_marker.rs`). Sprites, shadows, reflections, shots and effects follow the lane and nearer ones draw in front. Other modes never enable lanes. Capture with `UME_TOUR=street` (`UME_HERO=<name>` picks the fighter).
- **Street happenings and forks.** Every wave brings one happening (traffic, falling things, ambush, blackout, time bomb, reinforcements, powder drums, a caged ally or a rival), drawn again for each campaign and never repeated inside a stage. From the second wave on, two signs at the exit show what waits on each road: leave by the upper or the lower half of the street to choose. Details: [Story Mode](Story-Mode.md#street-happenings).
- **Street life.** Between those happenings the place itself gets in the way: vendors, noisy bikers, a thief with a patrol car behind, stray dogs, cattle, rats, pigeons, rain, heat, gales and earthquakes, each on the maps where it belongs. Details: [Story Mode](Story-Mode.md#street-life).
- **Final boss and epilogues.** The final boss is **Valdric Morn** on the Kingpin Rooftop (a player using Valdric faces **Kaito Arashi**). Beating him plays a five-page cutscene epilogue written for each fighter, in English, Portuguese and Spanish, before the `STORY COMPLETE` card. Texts live in `assets/story/epilogues.json` and can be replaced with a `story-epilogues.json` file next to the executable. Details: [Story Mode](Story-Mode.md#final-boss-and-epilogues).
- **Guard button.** Story has a dedicated guard button (P1 `C`, P2 `Num *`, pad `L1`, rebindable). While held, a grounded fighter with control blocks like holding back, but without walking away. It is ignored outside Story and the 3D arena.
- **Story HUD.** Thugs get no life bar or roster tile. The hero keeps the left panel, a strip under the timer shows stage, wave, score and credits (the bottom of the screen stays free for the near lane), and the boss fight adds a wide **Stage Villain** bar (name and life) on the right.
- **Street thugs (`assets/chars/npc_*.json`, generated by `ume-tools gen-story-npcs`).** Fighters with dedicated sprite packs under `assets/chars/sprites/npc_*/`, hidden from select (`"npc": true`), scaled in Story Mode to ~10 % of the protagonist's life, each with its own trait:

Their move sets retain a playable fighter as a mechanical base. Their art is PNG sprites only; replace the files under `assets/chars/sprites/npc_*/` and rebuild the web packs with `ume-tools pack-sprites`.

| NPC | Move set base | Story Life | Trait |
|---|---|---|---|
| Brute | Bruno | 11 % of hero | `strong` and `hkick` carry armor |
| Razor | Suzume | 9 % of hero | 35 % faster, kicks lunge forward |
| Spitfire | Akio | 10 % of hero | `jab` throws a small orb (ranged pressure) |
| Colossus | Daichi | 12 % of hero | Slower, armor on every basic strike |
| Phantom | Jin | 9 % of hero | Faster, invulnerable while he kicks |

Evidence capture: `UME_TOUR=storymode ultimate-mugen --shots <dir> --res 1280x720 --mute` plays the whole run with a CPU-driven hero and saves every intro, wave, boss and result screen.

## 3D Arena

Any fighter of the roster, 3D or sprite, on a round ring with free movement and two cameras: see [3D Arena](Arena-3D.md).

## Survival

`Sobrevivência` in the main menu is an endless run against the whole roster:

- **Opponents.** After you pick your fighter, the game picks the opponent each round (never the hidden boss, never a broken pack). The stage rotates every round.
- **Escalation.** The CPU level climbs every two fights, starting from your difficulty setting and capped at 8.
- **Life carries over.** The bar you end a fight with is the bar you start the next one with, plus the recovery configured under Gameplay › *Life recovered (Survival)* (0 / 20 / 35 / 50 / 100 %). A KO ends the run.
- **Score.** Each win banks the engine's own `Score`/`ScoreTotal` for your side plus a `1000 × round` clear bonus, so the number is deterministic and comes from the simulation itself.
- **Game over.** The end screen shows the score, how many fights you won and the local best; the best is persisted in `ultimate-mugen.cfg` (`survival_best`) and a new record is highlighted.
- **Replays.** The last fight is archived like any other and can be watched from the game-over screen (R button) or the Replays browser; the replay keeps the starting life so the re-simulation matches exactly.

Engine score stats used: `Fighter::score` and `Fighter::score_total`, filled by `HitDef.score` and the `ScoreAdd`/`TargetScoreAdd` controllers and read by the `Score`/`ScoreTotal` triggers.

## Two-player co-op (Arcade and Survival)

Press `V` on the character select screen (or click the **CO-OP 2P** button) to start Arcade or Survival with two
human players **on the same side**:

- P1 and P2 pick one fighter each; both are on the field together (2 versus 1) using the engine's simultaneous-team
  support, so the normal pushboxes, targeting and camera work apply.
- The side only loses the round/run when **both** fighters are KO'd (`team_simul` KO rule).
- Inputs are independent: P1 uses the player-1 keys/pad, P2 the player-2 ones (`Tab` is not needed). The HUD tags
  each fighter `P1` / `P2` by its pilot slot instead of by side.
- Arcade keeps both fighters across the ladder and swaps the opponent each round; Survival does the same each wave.
- Replays record both slots, so a co-op fight replays exactly.

Engine switches: `Match::team_simul`. Slots are added interleaved (`P1`, opponent, `P2`), so `roots()[0]` and
`roots()[2]` are the human pair.

## Tag team

Each side lists 2 or 3 fighters. Only the first one is in play at the start of every round; the others wait on standby.

- **Swap.** Press the Tag button (`F` for P1, Num Enter for P2; rebindable under Controls, action "Troca (Tag)"). On gamepads and touch the awakening button (R3 / SELECT) swaps instead, because awakening is disabled in this mode. The CPU swaps by itself when its fighter is below 30 % life and the partner is clearly healthier.
- **Cooldown.** After every swap the side waits `tag_cooldown_max` ticks (default 180, three seconds) before it can swap again. The HUD shows a bar and a `TAG` mark under each teammate's portrait.
- **Tag cancel window.** A swap is accepted only when the active fighter has control, or during the first `tag_cancel_window` ticks (default 30) after one of its attacks touched the opponent (hit or block). So you can cancel the recovery of a connected move into the partner, but not in the middle of a whiff or while being hit.
- **Standby fighters.** They are invisible, cannot be hit, pushed or targeted (`enemy`, `P2`, `EnemyNear` skip them), receive no input and keep their life. They follow the active fighter's position so they enter exactly where the swap happened, in state 0 with control.
- **KO.** When the active fighter dies, the next living teammate enters automatically after 50 ticks (cooldown ignored). The round ends only when every member of a side has no life left; the round timer decides by the summed life of the whole team.
- **Life and variables** of a swapped-out fighter are untouched; everybody starts the next round with full life.
- **Scripts.** `TeamMode` returns `3` in this mode. `TagOut` / `TagIn` swap the fighters for real (see [Ikemen extensions](Ikemen-Extensions.md)); `Standby` is `1` for the waiting fighters and `NumPartner` counts the teammates.
- **Replays** record the Tag button like any other input, so a Tag fight replays exactly.

Engine switches (`Match`): `team_tag`, `tag_cooldown_max`, `tag_cancel_window`. Events: `Event::Tag { side, fighter }`.

## Fights bigger than 1 vs 1

Any match with more than two fighters on the card, and every Power Arena or Boss Mode fight whatever its size (`Match::crowded`: simultaneous and tag teams, co-op, story waves, Power Arena) drops the cinematic stops so the rest of the field keeps fighting:

- A transformation (`T`) keeps its flare, aura and protection for the fighter who transforms, but the one-second freeze only happens in a plain 1 vs 1 (`Match::awakening_flare`).
- `SuperPause` still spends power, plays its spark and sound and raises `Event::Super`, but it does not freeze the match, darken the screen or grant `unhittable`; `Pause`, `SlowMo`, the slow part of `Cinema`, the rush-cancel slow motion and `Zoom` / `Camera` requests are ignored.
- The SUPER ART cut-in, screen flash, radial blur and throw focus only play for supers of a human-controlled fighter; CPU supers keep their local spark.
- The camera always keeps the human-controlled fighters framed. Each human slot sends `k::PILOT` with its input, the engine stores it in `Fighter::piloted` and strips it before the command buffer, so replays reproduce the same camera.
- In the Power Arena the platform rim counts as the screen edge for `FrontEdgeBodyDist` / `BackEdgeBodyDist`, so MUGEN wall-splat states bounce there instead of chasing a receding screen edge; a fighter in a hit state that slides more than 120 px past the rim rings out, and the camera never zooms past 1.25 × `zoom_max`.

## Training dummy

In Training the pause menu (Game tab) has a **Dummy behaviour** row. Confirming it cycles the plan, which applies at once and is kept across restarts of the fight:

| Plan | What the dummy holds |
|---|---|
| Stand | Nothing |
| Crouch | Down |
| Jump | Up on every landing |
| Guard | Back, only while the rival attacks or a projectile is alive (it does not walk away) |
| Low guard | Down, plus back while threatened |
| Record my inputs | Nothing; every input you press is recorded (up to 10 s) |
| Play recording | Your recorded inputs on a loop, mirrored to the dummy's facing |
| AI learns you | Counts how you switch actions (walk, crouch, jump, attack) and answers your likeliest next one: back guard before an attack; attack when you jump, walk or crouch. Keeps learning across plan changes |

The plan lives in `Pilot::Dummy(DummyPlan)` (`src/session/dummy.rs`); the dummy presses real input bits, so guard rules, pushback and chip damage are the engine's own. The recording lives in `src/session/dummy_tape.rs`. The right-side panel (`src/fight/hud/training_panel.rs`) always shows the current dummy plan during Training and adds the tape length when present. Screenshots: `UME_SHOTS_ONLY=pause` writes `training-dummy-*.png` and `pause-training-dummy.png`; `UME_SHOTS_ONLY=training` writes `training-tape-playback.png`. Evidence: `training-dummy-badge-before.png`, `training-dummy-badge-after.png`, `training-dummy-badge-panel.png`.

## Reset positions in Training

Press **Backspace** during a training fight, or pick **Reset positions** in the pause menu (Game tab, also available to touch and gamepad players), to bring both fighters back to their start points in the center with full life, full meter and neutral idle state. Projectiles, explods, combat text, pauses and active transformations are cleared, combo counters restart and the camera returns to its start; the dummy plan and the best combo stay. The action lives in `Match::training_reset` (`crates/engine/src/matchs/round_reset.rs`) and is wired to the Backspace shortcut in `src/app/fight_screen.rs` and the pause action in `src/app/pause.rs`. It is a no-op outside Training. Evidence: `UME_SHOTS_ONLY=training` writes `training-reset-before.png`, `training-reset-after.png` and `pause-training-reset.png`; tests in `crates/engine/tests/training_mode.rs`.

## Training combo stats

During Training the card under the frame data panel shows the live combo damage and the best combo of the session: **CURRENT COMBO** counts the hits and damage while a combo is active, and **BEST COMBO** keeps the highest hit count of the session, using the highest damage to break ties. The pure state lives in `src/fight/hud/training_stats.rs`; the card is drawn by `src/fight/hud/training_stats_panel.rs` and reset positions keeps the session best. The pause menu (System tab) has **Reset training stats** to clear the current and best combo at once, with a toast in the footer. Evidence: `UME_SHOTS_ONLY=training` writes `training-stats-best.png`, `training-stats-current.png`, `pause-training-stats.png`, `pause-training-stats-reset.png` and `training-stats-reset.png`; the before/after comparison is `training-combo-stats-before.png` and `training-combo-stats-after.png`, and `training-combo-stats-tests.png` shows the passing tests.

## Optional input history in Training

The compact **INPUTS** card on the left of the Training HUD shows the last 14 human inputs with the direction arrow, numpad notation, buttons and frames held. It can be hidden or shown in the pause menu's System tab, **Input history**, also during a fight; the choice is saved as `input_history` in `ultimate-mugen.cfg`, so it is kept across restarts and only affects Training. While hidden, the combo counter returns to its normal left margin. Evidence: `UME_SHOTS_ONLY=training` writes `training-input-history-on.png`, `training-input-history-off.png`, `pause-training-input-history-off.png` and `pause-training-input-history-on.png`.

## Infinite life and meter in Training

Training's pause menu (Game tab) has an **Infinite life and meter** row. When turned on, both non-helper fighters refill to full life and full power meter on every tick, so combos, supers and transformations can be practised without stopping to reset. The training HUD panel shows **INFINITE** while it is active and the pause row shows **ON**; the toggle stays across restarts inside Training and never applies outside it. The pure refill lives in `src/session/training_refill.rs` and runs from `Session::step` only in training matches. Evidence: `UME_SHOTS_ONLY=training` writes `training-infinite-before.png`, `training-infinite-after.png` and `pause-training-infinite.png`.

## Step one frame in Training

While paused in Training, press **`.`** (or pick **Step one frame** in the pause menu Game tab, which also works with touch and gamepad) to advance the frozen fight by exactly one 60 Hz tick. The pause menu stays open, the row shows the current frame (`F n`), and a short toast confirms the new frame number; use it to inspect startup, active and recovery ticks one at a time. The shortcut is disabled during replays and while a confirmation dialog is open. It reuses `Session::step_frame` (`src/session.rs`), with the training gate in `src/app/fight_screen/training_step.rs`; the pause action lives in `src/app/pause.rs` and `src/app/pause/state.rs`. Evidence: `UME_SHOTS_ONLY=training` writes `pause-training-frame-step.png` and `training-frame-step-advanced.png`.

## Move list frame data

The pause menu's **Moves** tab shows each move's frame data in the preview card header: startup, active, recovery and total ticks (`S n · A n · R n · T n`), or only `T n` for animations without hitboxes. The count comes from the Clsn1 boxes of the move's preview animation, using the same convention as the Training frame data panel (`training_data::analyze`). It works for native and imported M.U.G.E.N fighters and updates as you move through the list. Evidence: `UME_SHOTS_ONLY=pause` writes `pause-moves-frame-data.png`.

## Confirm before leaving a fight

Leaving a fight from the pause menu asks for confirmation first, so a stray key or tap cannot end a match by accident. **Restart fight** (outside Training), **Change fighters** and **Main menu** open a modal that starts on **Cancel**; `Left`/`Right` or `Up`/`Down` switch between Cancel and the action, `Enter` confirms, `Esc` cancels, and touch or mouse can tap either button. In Training, **Restart fight** still restarts at once because it only resets the drill. The dialog lives in `src/app/pause/confirm.rs` and its pure transition rules are covered by unit tests. Evidence: `UME_SHOTS_ONLY=pause` writes `pause-confirm-leave.png` and `pause-confirm-leave-selected.png`.

## Power Arena

Choose **Power Arena** in the main menu, set up the match and pick your fighters to start against the CPU. The fight happens in the **Realm of the Void**, a map of its own: 29 floating slabs on six tiers of 64 px every 5,540 px, at least 300 px apart on the same tier, so each hop is a real double jump (80 to 120 px of open air between a slab and the next one up). Jump through them from below and land on them while descending. Fighters can recover while they are above the base. Once they fall past its edge, they tumble into the void, and the round ends when the fighter falls out. The camera follows changes in elevation and zooms out as fighters separate horizontally or vertically.

The two fighters start on the floor under an inner platform of the first tier, so a walk and a jump reach it. Until the rival lands on a platform, or until a hit connects, the CPU climbs toward its own platform and does not attack. After that first landing the CPU fights with its usual pressure, and a ring-out still ends the round.

Open a match directly on the web with `?modo=arena&p1=kaito&p2=shion&luta=1`.

### Controls: pick a side, guard on purpose

- **Hold a side to choose who to fight.** Holding left or right for `SIDE_PICK_TICKS` (9 frames) turns your fighter to the closest enemy on that side and locks on: the facing, homing moves and the one-on-one duel follow that enemy until it falls, gets more than 640 px away or you hold the other side. A short step back keeps the facing, and with nobody on that side nothing changes. Code: `crates/engine/src/matchs/side_pick.rs` (`Fighter::aim`).
- **Walking back never guards.** A human guards with the **Guard** key (`C` for player 1, numpad `*` for player 2, rebindable) or by holding **down + back**, which works on keyboard, gamepad and touch. The CPU and your CPU partners guard as before. Code: `Match::wants_guard` in `crates/engine/src/matchs/guard.rs`. The setup screen and a line at the start of the first arena fight explain it.

### Squad vs. swarm (1 to 20 against up to 100)

The menu entry opens a setup screen before the fighter select: **your squad** (1, 2, 3, 4, 5, 10 or 20 fighters, up to 10 on Android/iOS, every one picked by you), **enemies** (1, 5, 10, 25, 50 or 100), how many of them are on the field **at once** (AUTO, 12, 25, 50 or 100) and the enemy **type** (random fighters, or pick one fighter who is repeated). Mouse, touch, keyboard and gamepad all work on it.

- **At once** decides how many enemies share the field. AUTO uses 100 on a computer (desktop build or browser), 25 in a phone or tablet browser and 12 on Android/iOS; any device can ask for up to 100 and the screen warns when that is above its AUTO. With 100 enemies the simulation takes about 0.3 ms per frame and allocates nothing (`tick_alloc.rs`). When one falls, a fresh one enters after a short delay on the floor or a platform 600 to 1,500 px from your squad (up to 3,600 px with 100 on the field), at the spot farthest from every other fighter, until the chosen total is spent. The round ends when the last enemy is down or your whole squad is.
- Random enemies are drawn from a budget of distinct fighters shared with your squad (24 on desktop, 16 in the browser, 10 on mobile, never fewer than 3 enemy kinds): a solo player in the browser meets up to 15 different enemies, a squad of 5 meets 11. Copies of one fighter share their sprites and are spread evenly over the field, so the sprite atlas and memory stay flat no matter how many enemies you choose.
- The map grows with the crowd: it is built from an odd number of tiles of the original 1,108 px arena (1, 3, 5 or 7) times `ARENA_MAP_SCALE` (5), so 5 to 35 tiles (5,540 to 38,780 px), with the platform layout repeated. Ring-out edges follow the wider map. A 1 vs 1 keeps the classic spawn points in the middle.
- **One-on-one duels:** each fighter of your squad is paired with one enemy (closest pairs first, recomputed every frame, `Match::duel_partner` in `crates/engine/src/matchs/duel.rs`). Enemies without a duel wait: the CPU stays 480 to 720 px from the nearest squad fighter (each group of eight waits 180 px farther out, so 100 enemies form rings instead of one pile), backs off when you come closer and never attacks (`crates/engine/src/ai/arena_wait.rs`). Walking up to a waiting enemy, or beating your current one, starts the next duel.
- The camera follows your squad only, so far-away enemies do not stretch the zoom. Fighters outside the view are not drawn.
- A **minimap** appears under the top HUD whenever the map is wider than the view: green and cyan dots are your squad, red dots the enemies, and the yellow frame is the camera. The HUD shows enemies left over the chosen total.

- **Rule: life or ring out:** the setup screen's **Rule** row picks how fighters are eliminated. **Life** is the classic rule: out when life runs out or when falling off the arena. **Ring out** (`Match::enable_ring_out`, `crates/engine/src/matchs/ring_out.rs`) keeps every fighter at 1 life at least, so no one is knocked out by damage; instead each hit launches farther the less life is left (`launch_scale`: 1x at full life up to 2.5x at none), and below 35% life every hit knocks the fighter into the air. Only falling off the arena eliminates. Throws and `LifeAdd` follow the same rule. Evidence: `UME_SHOTS_ONLY=arena-queda ultimate-mugen --shots <dir> --res 1280x720 --mute` lands the same hit at full and at low life near the edge.
- **Teams: 2, 3 or 4:** the setup screen's **Teams** row splits the enemies into rival teams (`Match::enable_factions`, `crates/engine/src/matchs/factions.rs`). Your squad is always team 0; with 3 or 4 teams the enemies are dealt round-robin into 2 or 3 rival teams that also fight each other, and the last team standing wins. Who can hit, push, guard, clash with and target whom follows `Fighter::faction` (helpers and projectiles take their owner's), so the classic 2-team match is unchanged. With more than 2 teams the arena drops duel pairing so everyone fights at once; each team has its own color over the fighters' heads and on the minimap, and a tally above the minimap counts who is still standing per team. Picking 3 or 4 teams raises the enemy count to at least 5. Evidence: `UME_SHOTS_ONLY=arena-times ultimate-mugen --shots <dir> --res 1280x720 --mute` runs a 2-player squad against 2 rival teams and prints how many hits landed between rival enemy teams.
- **Map art:** nine PNGs in `assets/stages/void/` drawn by `src/stage/void_arena.rs`: a spiral nebula, seven giant star orbs, floating grandstands with spectators, the central pillar with its flame, broken columns, floor, floor edge, slab and drifting rocks, each with its own parallax. Far away, pairs of fighters cross the sky as streaks of light and clash. The pillar sinks as the round clock runs. Everything stays still with reduced motion. The web build fetches the PNGs when the setup opens; nothing is embedded in the wasm. Regenerate with `pip install bpy==5.3.1 pillow` (Python 3.13) and `python tools/void/build.py [piece...]`.
- **Power elixir:** a glowing flask floats on the highest platform (marked in gold on the minimap). Whoever reaches it first, your fighter or any enemy, doubles their maximum life and refills it completely. It exists once per round and is given back when the next round starts. Code: `crates/engine/src/matchs/elixir.rs`, drawing in `src/power_arena_elixir.rs`.
- **Who knocked out whom:** in the Power Arena and in Boss Mode a feed on the right side lists the last five eliminations for five seconds each: "Garan the Ashen Oni knocked out Kaito Arashi", "Kaito Arashi rang out Shion Kurogane", or "Shion Kurogane fell off the arena" when nobody hit them. The credit goes to the root fighter of the last hit (`Fighter::last_hit_by`), names use each team's color, and a fighter that respawns can be listed again. Code: `src/fight/hud/kill_feed.rs`. Evidence: `UME_SHOTS_ONLY=boss UME_BOSS=garan UME_BOSS_SQUAD=10 UME_BOSS_FRAMES=450` writes `boss-fight.png` with the feed.

Code: simulation in `crates/engine/src/matchs/swarm.rs` (`Match::enable_swarm`, `swarm_step`) and `crates/engine/src/matchs/power_arena.rs`, opening climb in `crates/engine/src/ai/arena.rs`, setup screen in `src/app/arena_setup.rs`, `arena_rows.rs`, `arena_limits.rs` and `arena_pick.rs`, platform layout in `crates/engine/src/matchs/power_platforms.rs`, map in `src/stage/void_arena.rs`, minimap in `src/stage/power_arena.rs`. Evidence capture: `UME_SHOTS_ONLY=arena ultimate-mugen --shots <dir> --res 1280x720 --mute` also prints step and draw times, atlas fill and upload size (`UME_ARENA_SLOTS`, `UME_ARENA_POOL` and `UME_ARENA_TOTAL` override the profile).

## Boss Mode

Choose **Boss Mode** in the main menu. A squad of up to 20 fighters (10 on Android/iOS) takes on a single boss on the **Eclipse Sanctum**, a map that exists only in this mode and never shows up in the stage list.

- **Map:** 5,540 px wide, with 29 stone slabs hung from chains in four tiers of 52 px; the top tier leaves the center open so the eclipse stays in view. The platform layout is its own (`crates/engine/src/matchs/arena_layout.rs`, `Match::arena_layout`): the floor, the camera roof and the CPU climb read it, and the Power Arena has its own. A squad fighter that falls off either end is out; the boss is held on the map.
- **Map art:** seven PNGs in `assets/stages/eclipse/` drawn by `src/stage/boss_arena.rs`: eclipse sky, colossal guardians and ruins (each with its own parallax and zoom share), floor tile, broken floor edge, slab (two 40 px caps plus 80 px spans, so slab widths are 80 + 80n) and chain. Eclipse pulse, guardian eyes, brazier fire and embers are drawn live and stay still with reduced motion. The web build fetches the PNGs when the Boss Mode setup opens; nothing is embedded in the wasm. Regenerate with `pip install bpy==5.3.1 pillow` (Python 3.13) and `python tools/eclipse/build.py [piece...]`.
- **Boss rules:** 50x life, 10x attack, 2x speed (the boss runs two state-machine and physics steps per frame), infinite meter (always full). It never falls: hits take life, but the boss keeps its current move, takes no hit freeze, is never thrown or juggled and never enters hit or knockdown states. Only the hit that empties its life knocks it out.
- **Stun on every lost bar:** each time the boss loses one of its 50 life bars it is stunned for 3 seconds (180 ticks): it drops its move, comes down if it was in the air and cannot act, while stars circle its head and its bar reads STUNNED. A hit that takes several bars gives one stun, and a bar lost during a stun starts the 3 seconds again. A character's own code cannot leave the stun early. Code: `crates/engine/src/matchs/boss_stun.rs` (`BOSS_STUN_TICKS`, `Event::BossStun`, engine state 19904), `src/fight/vfx/boss_stun.rs`. Evidence: `UME_BOSS_STUN=1` with `UME_SHOTS_ONLY=boss` writes `boss-stun.png` and `boss-stun-over.png`.
- **Boss phases:** at half life the boss becomes **Enraged** (attack x1.25 on top of the 10x) and at 20% it takes its **Final Form** (three steps per frame instead of two). Each phase fires once per fight, in order, even when one hit skips past both: the screen shakes, a burst and a banner play, and the boss bar shows ENRAGED or FINAL FORM next to the bar count. Code: `crates/engine/src/matchs/boss_phase.rs` (`Event::BossPhase`, `Match::boss_phase`), `src/fight/vfx/boss_phase.rs`. Evidence: `UME_BOSS_LIFE=0.45` (or `0.15`) with `UME_SHOTS_ONLY=boss` sets the boss life after the start shot and writes `boss-life-45.png`.
- **Setup:** pick the squad size (1, 3, 5, 10, 15 or 20) and the boss: **daily** (a random fighter that changes every day at 00:00 UTC, the same for everyone with the same roster) or **choose** (picked in the fighter select after your squad). The **You pick** row says how many fighters of the squad are yours: **all** (the default, no CPU pick) or a smaller number, and only then the CPU draws the rest, without repeating anyone while the roster has someone new.
- **Healing bean:** instead of the Power Arena elixir, a glowing bean waits on a top slab of the map (x = -1040 first). A squad fighter who is hurt and reaches it refills their life (the bar does not grow); full-life fighters and the boss leave it alone. It grows back 30 seconds later on the other top slab (x = 1040), then alternates. Code: `crates/engine/src/matchs/boss_bean.rs` (`BEAN_SPOTS`, `BEAN_RESPAWN_TICKS`), drawn by `src/stage/power_arena_elixir.rs`. Evidence: `UME_BOSS_BEAN=1` with `UME_SHOTS_ONLY=boss` writes `boss-bean.png` and `boss-bean-eaten.png`.
- **Memory:** the field may hold 21 different fighters. Copies of one fighter share its palette, so they share one sprite set, and the uncropped decoded art of a fighter is released once it is compiled (see [Performance](Performance.md)): 20 vs 1 in the browser with 16 different fighters went from 2,141 MB to 1,148 MB of wasm memory. Squad portraits in the HUD strip use cached 128 px thumbnails, so 19 tiles do not re-upload full portraits every frame.
- **HUD:** the boss life bar at the top right is stacked: each color is one of the 50 bars and the counter (`x50`) shows how many are left; the round ends when the boss or the whole squad is down (20-minute clock).
- **Daily boss record:** a win against the daily boss is kept on the player card (`player-card.json`, `boss_best`) for that day. A smaller squad beats any bigger one, and with the same squad the faster win counts; a new day or a new daily boss starts over. The setup screen shows today's record under the rules, and the results screen says when a win sets a new one. Fights against a chosen boss never count. Code: `src/data/player_card/boss_record.rs`. Evidence: `UME_BOSS_RECORD=1` with `UME_SHOTS_ONLY=boss` writes `boss-results-record.png` and `boss-setup-record.png` from a sample win (squad of 5, 151 s).

Open a match directly on the web with `?modo=boss&p1=kaito&p2=garan&luta=1&time=20` (`p2` is the boss, `time` the squad size).

Code: rules in `crates/engine/src/matchs/boss.rs` (`Match::enable_boss`, `absorb_boss_hit`, `boss_step`), setup and picks in `src/app/boss_setup.rs` and `src/app/boss_pick.rs`, bar in `src/fight/hud/boss_bar.rs`. Evidence: `UME_SHOTS_ONLY=boss ultimate-mugen --shots <dir>` prints step and draw times for 20 vs 1 (`UME_BOSS=<id>`, `UME_BOSS_SQUAD`, `UME_BOSS_PICKS`, `UME_BOSS_FRAMES`); web smokes `node scripts/web/boss-smoke.js web/dist` (20 vs 1) and `boss-setup-smoke.js` (setup screen and picks).


# Character select

## Research summary

Common traits of well-known fighting-game select screens (Street Fighter, Tekken, King of Fighters, Guilty Gear, Marvel vs. Capcom, Smash):

- A compact roster grid in the centre, with a highly visible cursor and the hovered fighter shown large on the side of the player who owns the cursor.
- Each player has a distinct colour (blue for P1, red for P2) used for the cursor, the name plate and the panel edge.
- The big portrait changes instantly on hover with a short slide and fade, never a hard pop.
- Confirming gives an immediate, clearly different response: flash, pose change, a "ready" mark and a sound.
- Team modes show a row of slots that fill in order, with the next slot highlighted.
- The stage is chosen on the same screen or right after it, with a thumbnail and name.
- Every fighter is shown at a comparable on-screen size so small characters are not lost.

## Design adopted

- Glass panels, the same look as the menu and HUD: translucent body, light top edge, accent edge per side.
- Left and right panels with the hovered fighter in a large frame, a coloured glow from the fighter's own colour, a floor shadow, slide and fade on change, a flash and ring on confirm and the confirmation pose.
- Smoothly following cursor with pulsing fill, corner brackets and a P1/P2/CPU tag; non-hovered tiles are dimmed.
- Team slots (up to 5) with portrait, name and a numbered badge on the picked tiles.
- Stage chip in the header, cycled with `[` and `]` or by clicking the arrows; the stage grid still confirms it after the fighters in Versus, Training, Survival, Team and other modes. Arcade skips the grid and picks the first stage automatically.
- Palette row under each side panel: 12 numbered swatches with the current one highlighted. `,` / `.` cycle, `P` picks a random palette, clicking a swatch jumps to it; each side keeps its own palette and team members are stored independently. The last palette of each player is persisted in `ultimate-mugen.cfg` (`pal1`, `pal2`) and in replays.
- Keyboard, gamepad and touch/mouse use the same navigation as before.
- Grid navigation moves by column: `Up` and `Down` keep the current column and land on the closest tile of the target row, so a shorter last row never blocks or skips the cursor. `PgUp`/`PgDn` move a whole page, `Home`/`End` jump to the ends, the wheel scrolls by row and `R` picks a random tile.

## Uniform character size

`draw_char_fit` scales a fighter so the union of the bounding boxes of all idle-animation frames fits a fixed frame, centred horizontally with the feet on the baseline. The extent is computed once per fighter and cached (`App::char_extent`). The same function is used by the select panels, the roster tiles that fall back to sprites, and the versus screen. Sprite and stage art files are never modified.

## Faces on the tiles

A portrait that already shows the face is drawn whole. A full-body portrait (200 px or taller, on a mostly transparent background) is framed on head and shoulders instead, because the whole figure is a few pixels wide on a tile. `src/app/portrait_bust.rs` finds the frame once per picture: it skips thin things above the head, such as a spear, and centres on the solid mass below. The same frame is used by the team slots, the player card and the tournament. The picture itself is not changed.

A portrait drawn smaller than its size is averaged down first and filtered (`src/app/portrait_shrink.rs`), so a 420 px picture does not turn into noise on a 60 px tile. Portraits drawn at their size or larger keep sharp pixels.

The MUGEN mark sits in the bottom right corner of the picture, above the name, where the country flag of the other fighters goes, so it does not cover the face.

## Performance

- Only visible tiles are drawn and decoded. A frame decodes portraits for at most 4 ms (`src/app/select_thumb.rs`), so the grid fills in a few frames, also while the cursor moves, and no frame waits for all of them.
- Upper-case names and the stage/filter labels are cached or written into a reused buffer, so the screen allocates nothing per frame in steady state.

## Names on the tiles

The name under the picture is the whole name, made up to 20% smaller to fit and cut with an ellipsis when it still does not. Fighters whose names start with the same word stay apart.

## Ratings, cards and sorting

Every fighter has four grades from 0 to 99 and an overall one, computed in `src/app/rating.rs`:

| Grade | Comes from |
| --- | --- |
| **STR** (strength) | `stats.attack`, the level of the fighter. An imported M.U.G.E.N fighter uses `data.attack` |
| **HP** (life) | `data.life` |
| **SPD** (speed) | `velocity.walk.fwd.x`, brought to a 320 wide screen, so an HD fighter that walks at the same pace gets the same grade |
| **POW** (power) | damage of the strongest super: `stats.superDamage`, or the sum of hits, projectiles and throw of the best `super` move times the attack of the fight |

Overall = 35% strength + 35% power + 20% life + 10% speed. Each grade follows its own curve, so fighters close to each other still get different numbers. The attack, life and speed tuning of the player changes the grades. A converted fighter may hold a `data.attack` far from its level, because its original author wrote small or large hits: the menus, the super jump and the transformation wheel use the level (`CharDef::force`), the fight uses `data.attack`.

Where the grades show:

- The side panel of the hovered fighter, the character sheet and the search results show the overall and the four grades (`src/app/rating_badge.rs`).
- Each tile has a thin gold bar at its bottom edge for the overall.
- Team modes show the average of the picked team beside its slots.
- `C`, or the COMPARE CARDS chip, opens the fighter cards (`src/app/select_compare.rs`): two cards, bronze, silver, gold or legend, and who leads in each grade. Left and right change the fighter, up and down switch cards, `Enter` moves the cursor to the fighter of the active card and `Esc` goes back.
- The versus screen shows the scoreboard (`src/app/versus_score.rs`): both overalls, the lead and the four grades side by side. In team fights it compares the averages of the two teams, and each portrait of the team strip has its own overall.

Press `O` on the select screen to cycle the order: roster, overall, life, speed, name. The choice is saved as `sort=` in the config. The numbers come from the data of the character, without loading its preview, and are computed once.

### Match rules before the fight

Press `T` or click the RULES chip above COMPARE CARDS to tune the next fight without leaving character select (`src/app/select_rules.rs`). The sheet lists round time (99, 60, 30 seconds or infinite), rounds to win (best of 1, 3 or 5), fighter life (50% to 200%), game speed (75% to 130%), single round and knockdowns on hit. Up and down choose a row, left and right cycle its value, Enter or Esc closes the sheet, and tapping the left or right half of a value cycles it on touch. Every change is saved immediately to `ultimate-mugen.cfg` and read when the next fight starts, updating the timer ring and life bars; the chip shows a compact `99s·2R·100%` summary. When `[rules]` in `tweaks.toml` overrides a value, the chip shows an asterisk and the sheet notes that the file is in control. The sheet fits above the footer and stays clear of the ratings, fighter card, chips and grid.

### Commands before the fight

Press `L` or click the COMMANDS chip beside COMPARE CARDS to open the comic-styled command card for the fighter under the cursor, without starting a fight. It lists the physical and energy moves in two sections, drawn with the player's current keyboard, gamepad or touch glyphs (`ui.input_icons`), meter cost badges and the startup/active/recovery/total frame line. Up and down, the wheel or a click/tap choose a move; the right side plays an animated preview of the highlighted move and falls back to the cached portrait while the preview streams in. `L`, `Esc` or the X chip closes the card; `Enter` moves the select cursor to the shown fighter. Fighters with an empty move list show the localized "No move list available" line and keep the chip usable. The screen lives in `src/app/select_commands.rs`, `src/app/select_commands/card.rs` and `src/app/select_commands/preview.rs`; no simulation, replay, config or save format changes.

## Large rosters (1000+ fighters and stages)

- The visible list (filter, search and sort) is computed once and reused until the filter, sort, search text or the playable set changes (`src/app/select_view.rs`). With 1017 fighters a name sort costs about 0.9 ms when rebuilt and 0.08 ms when reused.
- The grid only uses as many rows as fit above the footer, or above the team slots in team modes, so the slots never cover the last row (`src/app/select_grid.rs`).
- The cursor tag (P1, P2, CPU) is drawn inside the tile, so it no longer covers the name of the tile above. Tile names are cut to the tile width with an ellipsis (`App::fit_label`).
- A search pill under the title shows the current search and the number of results; `/` or a click opens the search page, `Esc` or a click clears it. Search matches name, id, author, series and profile, ignores accents, case and hyphens, and needs every typed word to match (`src/data/search_text.rs`). Names that start with the search come first (then name matches, id, author, series and profile-only hits), and the pack or repository a fighter came from does not count. Each result shows the face, the credit and the grades, and the count uses the current filter scope. On the search page the arrows and `PgUp`/`PgDn` choose a result and `Enter` moves the cursor to it; a search with no results stays open on the red `No fighters found` message. The grid shows the same empty state with a `Clear search` button instead of falling back to the whole roster when the query matches nothing under the active filter.
- The footer shows the page (`page 3/15`) next to the position.
- `F` or the star button marks the fighter under the cursor as a favorite; favorites show a gold star on their tile and are saved (`favorites.txt`). Every pick is recorded in the 24 most recent picks (`recent.txt`). The FAVORITES and RECENT filter chips show only those fighters, recent ones newest first (`src/app/select_marks.rs`).
- The author chip (`U`, `Shift+U` or a click) cycles through authors ordered by fighter count and combines with the other filters (`src/app/select_author.rs`).
- On touch devices the search page shows an on-screen keyboard (letters, digits, space, delete, OK, close) and fewer result rows; tapping a result picks it (`src/app/select_search/keyboard.rs`). `UME_OSK=1` forces it on desktop.

## Stage select

- Filter chips (All, Originals, M.U.G.E.N, Favorites, Recent), cycled with `Tab`, and a search box opened with `/` or a click; `Esc` clears the search.
- `F` or the favorite button marks the selected stage as a favorite; favorites show a gold star on their tile and are saved in `stage_favorites.txt`. Confirming a fight records the chosen stage in the 16 most recent (`stage_recent.txt`); the FAVORITES and RECENT chips show only those stages, recent ones newest first (`src/app/stage_select/marks.rs`).
- Names are cut to the tile width with an ellipsis; `Home`/`End` jump to the ends; the footer shows position and page.
- `Random` picks among the stages that match the current filter and search.
- M.U.G.E.N stage previews start only after the cursor rests for 0.12 s, one per frame, and previews more than six rows away are released, so scrolling through hundreds of M.U.G.E.N stages does not keep every decoded stage in memory.

## Stress mode

`UME_STRESS=<n>` (desktop) or `?stress=<n>` (web) adds `n` generated fighters and `n` generated stages (up to 5000) that reuse the bundled content with generated names, authors and series. It is a test hook only. `UME_STRESS=1000 UME_SHOTS_ONLY=roster ultimate-mugen --shots <dir> --res 1280x720 --mute` prints `roster-perf:` lines (view cost per sort, CPU time per frame while walking the grid and the stage list, memory) and saves screenshots of the grid, search and stage filters.

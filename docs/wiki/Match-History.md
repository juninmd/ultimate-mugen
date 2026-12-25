# Match history

The **Player card** screen keeps the last 10 counted bouts on this device (`player-card.json`, field `sets`). Each entry stores the result (`won`), both fighter ids, the mode key (`mode`), the bout duration in seconds (`seconds`) and the UTC date key (`date`). Training and replay playback are not recorded.

The **Matches** tab lists each bout with its result plate, fighters, mode name, `mm:ss` duration and date. Modes are stored with `Mode::key` and shown with the current language via `Mode::label`; older entries saved before `mode`, `seconds` and `date` existed still load and show `—` for those fields.

Code: `src/data/player_card/record.rs`, `src/app/player_card_lists.rs`. Evidence: `UME_SHOTS_ONLY=ficha` writes `ficha-partidas.png`.

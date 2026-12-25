# Combo Trials

Training mode shows a ladder of seven combo goals above the arena. They work for every fighter, native or M.U.G.E.N, because they only read the combo counters the engine already keeps.

| # | Goal |
|---|---|
| 1 | 3 hits |
| 2 | 5 hits |
| 3 | 8 hits |
| 4 | 25% of the rival's life in one combo |
| 5 | 6 or more hits finishing with a super (at least 1000 power spent) |
| 6 | 10 or more hits without spending any meter |
| 7 | 45% of the rival's life in one combo |

A combo is judged when it ends. Goals are cleared in order, a flash says TRIAL CLEAR and progress is saved per fighter in `trials.json` (next to the config, or in browser storage on the web build). Finishing the ladder shows ALL TRIALS CLEARED.

## How it works

- `src/modes/trials.rs`: pure `Tracker`, fed once per frame with the player's `combo_count`, `combo_damage`, `power` and the rival's `life_max`. It tracks power at the start and the lowest power during the combo to know whether meter was spent.
- `src/app/trials_hud.rs`: reads the match after each tick (never changes it) and draws the panel; hidden while paused, in replays and outside training.
- `Tracker::demo` replaces the live sample and exists only for the screenshot tour: `UME_SHOTS_ONLY=trials`.
- Cost: one struct update per frame in training only; no allocation.

## Guided tutorial

Training pause menu > **Guided tutorial** toggles a seven-lesson overlay (move, block, attack, special, charge ki, transform, super) that replaces the trials card while active. Each lesson advances only when the player actually performs it; hold lessons show a progress bar, and the card shows the live input notation in its top-right corner. Choosing the pause entry again turns it off. It is an overlay inside Training, not a new screen, so the dummy, trials progress and round flow are untouched.

- `src/modes/tutorial.rs`: pure `Tracker` fed with the human input bits, facing, form and power; unit-tested progression, including facing-relative blocking and meter-spent supers.
- `src/app/tutorial_hud.rs`: reads the session after each tick (never changes the simulation) and draws the card with the real key/button names for the current device.

## Input history and frame data

Training already showed the last 14 human inputs and the measured advantage after contact; the history now labels each entry in facing-relative numpad notation (`3LP`, `5SP1+SP2`, frames held on the right) and a **FRAME DATA** card on the right shows the current or last attack: state/anim, startup, active, recovery and total ticks, plus the last measured advantage when there is one.

- `src/fight/hud/training_data.rs`: pure input buffer (`push_input`, coalescing repeats), numpad `notation`, `history_visible`, and `analyze`, which mirrors the devtools frame-data convention (startup is the first tick with a hitbox, counted from 1) over the current animation's `clsn1` frames. The overlay is read-only: it never writes to the match, so rollback checksums are untouched. The whole input card can be turned off in the pause menu's System tab (**Input history**, saved as `input_history`).
- Limits: numbers come from the animation being played, so multi-animation and projectile-spawning moves are approximate (a move with no hitbox in its animation shows `S —`); advantage is the measured recovery difference from the existing tracker, shown only after contact.

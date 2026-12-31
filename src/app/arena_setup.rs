use super::arena_limits::{at_once_choices, squads, FOE_TOTALS};
use super::arena_rows::{rules, step_in};
use super::*;
use crate::i18n::tr3;

const ROW_SQUAD: usize = 0;
const ROW_FOES: usize = 1;
const ROW_AT_ONCE: usize = 2;
const ROW_KIND: usize = 3;
const ROW_RULE: usize = 4;
const ROW_TEAMS: usize = 5;
const ROW_GO: usize = 6;

impl App {
    pub(crate) fn arena_opponents(&self) -> usize {
        match self.mode {
            Mode::PowerArena => self.arena.total,
            Mode::Boss => 1,
            _ => self.team_n,
        }
    }

    pub(crate) fn open_arena_setup(&mut self) {
        self.set_mode(Mode::PowerArena);
        crate::void_arena::art::prefetch();
        self.audio.sfx("confirm");
        self.screen = Screen::ArenaSetup { row: ROW_GO };
    }

    pub(crate) fn arena_setup_screen(&mut self) {
        let Screen::ArenaSetup { mut row } = self.screen else {
            return;
        };
        if self.mode == Mode::Boss {
            return self.boss_setup_screen(row);
        }
        if !crate::void_arena::preview(&self.ui) {
            crate::screen_art::ScreenArt::Select.background(&self.ui);
        }
        self.ui.motes(24, 0.8);
        let squad = self.arena.squad;
        let sub = if self.arena.teams > 2 {
            format!(
                "{}v{} · {}",
                squad,
                self.arena.total,
                crate::arena_rules::teams_title(self.arena.teams, false)
            )
        } else {
            format!("{}v{}", squad, self.arena.total)
        };
        self.ui.adapted_header(
            tr3("ARENA DO PODER", "POWER ARENA", "ARENA DEL PODER"),
            &sub,
            VW,
        );

        let squad_sizes = squads();
        let squads: Vec<(usize, String)> =
            squad_sizes.iter().map(|&n| (n, n.to_string())).collect();
        let at_once_sizes = at_once_choices(self.arena.total);
        let at_once: Vec<(usize, String)> = at_once_sizes
            .iter()
            .map(|&n| {
                (
                    n,
                    if n == 0 {
                        "AUTO".to_string()
                    } else {
                        n.to_string()
                    },
                )
            })
            .collect();
        let foes: Vec<(usize, String)> = FOE_TOTALS.iter().map(|&n| (n, n.to_string())).collect();
        let kinds = [
            (true, tr3("ALEATÓRIOS", "RANDOM", "AL AZAR").to_string()),
            (false, tr3("ESCOLHER", "CHOOSE", "ELEGIR").to_string()),
        ];
        let mut changed = false;
        if let Some(n) = self.arena_row(
            ROW_SQUAD,
            row,
            tr3("SEU TIME", "YOUR SQUAD", "TU EQUIPO"),
            &squads,
            squad,
        ) {
            self.arena.squad = n;
            row = ROW_SQUAD;
            changed = true;
        }
        if let Some(n) = self.arena_row(
            ROW_FOES,
            row,
            tr3("INIMIGOS", "ENEMIES", "ENEMIGOS"),
            &foes,
            self.arena.total,
        ) {
            self.arena.total = n;
            self.arena.teams = crate::arena_rules::fit_teams(self.arena.teams, n);
            row = ROW_FOES;
            changed = true;
        }
        if let Some(n) = self.arena_row(
            ROW_AT_ONCE,
            row,
            tr3("AO MESMO TEMPO", "AT ONCE", "A LA VEZ"),
            &at_once,
            self.arena.at_once,
        ) {
            self.arena.at_once = n;
            row = ROW_AT_ONCE;
            changed = true;
        }
        if let Some(random) = self.arena_row(
            ROW_KIND,
            row,
            tr3("TIPO", "TYPE", "TIPO"),
            &kinds,
            self.arena.random,
        ) {
            self.arena.random = random;
            row = ROW_KIND;
            changed = true;
        }
        if let Some(ring_out) = self.arena_row(
            ROW_RULE,
            row,
            tr3("REGRA", "RULE", "REGLA"),
            &rules(),
            self.arena.ring_out,
        ) {
            self.arena.ring_out = ring_out;
            row = ROW_RULE;
            changed = true;
        }
        let teams: Vec<(usize, String)> = crate::arena_rules::TEAMS
            .iter()
            .map(|&n| (n, n.to_string()))
            .collect();
        if let Some(n) = self.arena_row(
            ROW_TEAMS,
            row,
            tr3("TIMES", "TEAMS", "EQUIPOS"),
            &teams,
            self.arena.teams,
        ) {
            self.set_arena_teams(n);
            row = ROW_TEAMS;
            changed = true;
        }
        let nav_dir = i32::from(self.c.pressed(nav::RIGHT)) - i32::from(self.c.pressed(nav::LEFT));
        if self.c.pressed(nav::DOWN) {
            row = (row + 1).min(ROW_GO);
            changed = true;
        }
        if self.c.pressed(nav::UP) {
            row = row.saturating_sub(1);
            changed = true;
        }
        if nav_dir != 0 {
            changed = true;
            match row {
                ROW_SQUAD => self.arena.squad = step_in(&squad_sizes, self.arena.squad, nav_dir),
                ROW_FOES => self.arena.total = step_in(&FOE_TOTALS, self.arena.total, nav_dir),
                ROW_AT_ONCE => {
                    self.arena.at_once = step_in(&at_once_sizes, self.arena.at_once, nav_dir)
                }
                ROW_KIND => self.arena.random = !self.arena.random,
                ROW_RULE => self.arena.ring_out = !self.arena.ring_out,
                ROW_TEAMS => self.set_arena_teams(step_in(
                    &crate::arena_rules::TEAMS,
                    self.arena.teams,
                    nav_dir,
                )),
                _ => {}
            }
        }
        if changed {
            self.arena.fit_at_once();
            self.audio.sfx("select");
        }

        self.arena_notes();

        let go = (VW / 2.0 - 170.0, 610.0, 340.0, 70.0);
        let hot = row == ROW_GO || self.hover_rect(go.0, go.1, go.2, go.3);
        self.ui.adapted_button(
            go.0,
            go.1,
            go.2,
            go.3,
            tr3("ESCOLHER LUTADORES", "PICK FIGHTERS", "ELEGIR LUCHADORES"),
            hot,
        );
        let start = self.clicked_rect(go.0, go.1, go.2, go.3)
            || (self.c.pressed(nav::OK | nav::START) && row == ROW_GO);
        if self.c.pressed(nav::BACK) || is_key_pressed(KeyCode::Escape) {
            self.audio.sfx("cancel");
            self.screen = Screen::Menu { cur: 10 };
            return;
        }
        if start {
            self.arena_begin_pick();
            return;
        }
        if self.c.pressed(nav::OK) && row != ROW_GO {
            row = (row + 1).min(ROW_GO);
        }
        self.screen = Screen::ArenaSetup { row };
    }

    fn set_arena_teams(&mut self, teams: usize) {
        self.arena.teams = teams;
        if teams > 2 {
            self.arena.total = self.arena.total.max(crate::arena_rules::TEAMS_FOE_FLOOR);
        }
    }

    fn arena_begin_pick(&mut self) {
        self.arena.squad = self.arena.squad.clamp(1, super::boss_squad::squad_cap());
        self.team_n = self.arena.squad;
        self.team_pick.clear();
        self.team_pal.clear();
        self.team = None;
        self.audio.sfx("confirm");
        self.screen = Screen::Select {
            cur: [self.sel.0, self.sel.1],
            picking: 0,
            picked: [None, None],
        };
    }
}

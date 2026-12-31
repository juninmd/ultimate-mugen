use super::select_hero::side_accent;
use super::*;
use crate::i18n::tr3;
use std::cell::Cell;

mod card;
mod verdict;

pub(super) const CARD_W: f32 = 340.0;
pub(super) const CARD_X: [f32; 2] = [114.0, VW - 114.0 - CARD_W];
pub(super) const CARD_Y: f32 = 74.0;
pub(super) const CHIP: (f32, f32, f32) = (510.0, 238.0, 190.0);

#[derive(Clone, Copy)]
struct Duel {
    ids: [usize; 2],
    side: usize,
    age: f32,
}

thread_local! {
    static DUEL: Cell<Option<Duel>> = const { Cell::new(None) };
}

fn stepped(view: &[usize], current: usize, by: isize) -> usize {
    let Some(last) = view.len().checked_sub(1) else {
        return current;
    };
    let at = view.iter().position(|&i| i == current).map_or(0, |at| {
        (at as isize + by).rem_euclid(last as isize + 1) as usize
    });
    view[at]
}

impl App {
    pub(crate) fn open_compare(&self, ids: [usize; 2], side: usize, age: f32) {
        DUEL.with(|duel| duel.set(Some(Duel { ids, side, age })));
    }

    pub(super) fn compare_chip(&mut self) {
        let Screen::Select {
            cur,
            picking,
            picked,
        } = self.screen
        else {
            return;
        };
        let label = format!(
            "{}{}",
            self.key_tag("C"),
            tr3("COMPARAR CARTAS", "COMPARE CARDS", "COMPARAR CARTAS")
        );
        if !self.select_chip_w(CHIP.0, CHIP.1, CHIP.2, &label, false) && !is_key_pressed(KeyCode::C)
        {
            return;
        }
        let side = picking.min(1);
        let first = picked[0].unwrap_or(cur[0]);
        let mut second = cur[1];
        if side == 0 && second == first {
            second = stepped(&self.char_view(), first, 1);
        }
        self.open_compare([first, second], side, 0.0);
        self.audio.sfx("select");
    }

    pub(super) fn compare_page(&mut self) -> bool {
        let Some(mut duel) = DUEL.with(Cell::get) else {
            return false;
        };
        let dt = get_frame_time();
        duel.age += dt;
        let leave = is_key_pressed(KeyCode::C) || self.c.pressed(nav::BACK);
        let choose = self.c.pressed(nav::OK | nav::START);
        if leave || choose {
            DUEL.with(|open| open.set(None));
            self.audio.sfx(if choose { "confirm" } else { "select" });
            self.sel_row = 0;
            if let Screen::Select { cur, picking, .. } = &mut self.screen {
                if choose {
                    cur[(*picking).min(1)] = duel.ids[duel.side];
                }
            }
            return true;
        }
        self.compare_input(&mut duel);
        self.compare_previews(duel, dt);
        self.select_backdrop(duel.ids[duel.side]);
        crate::wide_art::veil(Color::new(0.02, 0.01, 0.06, 0.6));
        self.ui.text(
            tr3(
                "CARTAS DOS LUTADORES",
                "FIGHTER CARDS",
                "CARTAS DE LOS LUCHADORES",
            ),
            VW / 2.0,
            48.0,
            30.0,
            hex("#ffcc33"),
            Align::Center,
            true,
        );
        for side in 0..2 {
            self.compare_card(side, duel.ids[side], duel.age, duel.side == side);
            self.compare_arrows(side, duel.side == side);
        }
        self.compare_verdict(duel.ids, duel.age);
        if !self.c.touch.enabled {
            let hint = tr3(
                "ESQ/DIR trocam o lutador  ·  CIMA/BAIXO mudam de carta  ·  ENTER escolhe",
                "LEFT/RIGHT change the fighter  ·  UP/DOWN switch cards  ·  ENTER picks",
                "IZQ/DER cambian el luchador  ·  ARRIBA/ABAJO cambian de carta  ·  ENTER elige",
            );
            self.ui.text(
                hint,
                VW / 2.0,
                700.0,
                15.0,
                hex("#a79fc4"),
                Align::Center,
                false,
            );
        }
        DUEL.with(|open| open.set(Some(duel)));
        true
    }

    fn compare_input(&mut self, duel: &mut Duel) {
        let before = (duel.ids, duel.side);
        if self.c.pressed(nav::UP | nav::DOWN) || is_key_pressed(KeyCode::Tab) {
            duel.side = 1 - duel.side;
        }
        let mut by = i32::from(self.c.pressed(nav::RIGHT)) - i32::from(self.c.pressed(nav::LEFT));
        for side in 0..2 {
            let x = CARD_X[side];
            if self.clicked_rect(x - 62.0, 290.0, 56.0, 90.0) {
                (duel.side, by) = (side, -1);
            } else if self.clicked_rect(x + CARD_W + 6.0, 290.0, 56.0, 90.0) {
                (duel.side, by) = (side, 1);
            } else if self.clicked_rect(x, CARD_Y, CARD_W, 560.0) {
                duel.side = side;
            }
        }
        duel.ids[duel.side] = if by == 0 {
            duel.ids[duel.side]
        } else {
            stepped(&self.char_view(), duel.ids[duel.side], by as isize)
        };
        if duel.ids != before.0 {
            self.sel_dwell = 0.0;
            duel.age = duel.age.min(0.35);
        }
        if (duel.ids, duel.side) != before {
            self.audio.sfx("select");
        }
    }

    fn compare_previews(&mut self, duel: Duel, dt: f32) {
        self.sel_dwell += dt;
        self.reg.reap_streams();
        for i in duel.ids {
            let entry = &self.reg.chars[i];
            #[cfg(target_arch = "wasm32")]
            if self.sel_dwell >= 0.25 {
                let _ = crate::web_sprites::ready(entry);
            }
            if self.sel_dwell < 0.12
                || entry.preview_in_use(1)
                || entry.broken.get()
                || !entry.tile_art_ready()
            {
                continue;
            }
            entry.stream_preview(1);
        }
    }

    fn compare_arrows(&self, side: usize, active: bool) {
        let color = alpha(
            if active { side_accent(side) } else { WHITE },
            if active { 1.0 } else { 0.4 },
        );
        for (x, out) in [
            (CARD_X[side] - 34.0, -1.0),
            (CARD_X[side] + CARD_W + 34.0, 1.0),
        ] {
            let nudge = if active {
                (self.ui.t * 5.0).sin() * 3.0 * out
            } else {
                0.0
            };
            let points = [
                vec2(x + 14.0 * out + nudge, 335.0),
                vec2(x - 9.0 * out + nudge, 313.0),
                vec2(x - 9.0 * out + nudge, 357.0),
            ];
            crate::poly::solid(&points.map(|p| self.sp(p.x, p.y)), color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrows_go_around_the_list_the_player_filtered() {
        let view = [4, 9, 2];
        assert_eq!(
            (
                stepped(&view, 2, 1),
                stepped(&view, 4, -1),
                stepped(&view, 4, 1)
            ),
            (4, 2, 9)
        );
        assert_eq!((stepped(&view, 77, 1), stepped(&[], 5, 1)), (4, 5));
    }
}

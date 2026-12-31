use super::select_hero::side_accent;
use super::*;

pub(super) const CARD: (f32, f32, f32, f32) = (500.0, 300.0, 300.0, 100.0);

impl App {
    pub(super) fn select_card(
        &mut self,
        side: usize,
        idx: Option<usize>,
        locked: bool,
        label: &str,
    ) {
        let (x, y, w, h) = CARD;
        let acc = side_accent(side);
        let tint = idx.map_or(Color::new(0.1, 0.1, 0.14, 1.0), |i| {
            rgb(self.reg.chars[i].color)
        });
        self.ui.quad(
            [
                vec2(x + 14.0, y),
                vec2(x + w, y),
                vec2(x + w - 14.0, y + h),
                vec2(x, y + h),
            ],
            Color::new(0.03, 0.03, 0.07, 0.86),
        );
        self.ui.quad(
            [
                vec2(x + 14.0, y),
                vec2(x + 110.0, y),
                vec2(x + 96.0, y + h),
                vec2(x, y + h),
            ],
            alpha(tint, 0.7),
        );
        self.ui.quad(
            [
                vec2(x + 10.0, y),
                vec2(x + 16.0, y),
                vec2(x + 2.0, y + h),
                vec2(x - 4.0, y + h),
            ],
            acc,
        );
        let name = match idx {
            Some(i) => {
                self.portrait_fit(i, x + 12.0, y + 6.0, 90.0, h - 12.0);
                self.draw_card_flag(i, x + w, y + h + 4.0);
                self.names_up[i].clone()
            }
            None => {
                self.ui.text(
                    "?",
                    x + 56.0,
                    y + h * 0.78,
                    72.0,
                    Color::new(1.0, 1.0, 1.0, 0.25),
                    Align::Center,
                    true,
                );
                if self.mode.is_team() {
                    crate::i18n::tr3(
                        "ADVERSÁRIOS SORTEADOS",
                        "RANDOM OPPONENTS",
                        "RIVALES AL AZAR",
                    )
                    .to_string()
                } else {
                    self.select_waiting_label(crate::i18n::tr3(
                        "AGUARDANDO",
                        "WAITING",
                        "ESPERANDO",
                    ))
                }
            }
        };
        self.ui.rect(x + 122.0, y + 12.0, 44.0, 20.0, acc);
        self.ui
            .text(label, x + 144.0, y + 28.0, 15.0, BLACK, Align::Center, true);
        if locked {
            self.ui.text(
                crate::i18n::tr3("PRONTO", "READY", "LISTO"),
                x + w - 26.0,
                y + 28.0,
                14.0,
                hex("#ffcc33"),
                Align::Right,
                true,
            );
        }
        let size = self.fit_size(&name, 20.0, 13.0, w - 150.0);
        let fitted = self.fit_label(&name, size, w - 150.0);
        self.ui
            .text(&fitted, x + 122.0, y + 58.0, size, WHITE, Align::Left, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chips_stay_clear_of_the_rival_card() {
        let [compare, commands] = [select_compare::CHIP, select_commands::CHIP];
        assert!(compare.1 + select_chips::H <= commands.1);
        assert!(commands.1 + select_chips::H <= CARD.1);
    }

    #[test]
    fn the_rules_chip_stays_clear_of_the_other_chips_card_rating_and_footer() {
        let (x, y, w) = select_rules::CHIP;
        let h = select_chips::H;
        let rules = (x, y, w, h);
        let compare = {
            let (x, y, w) = select_compare::CHIP;
            (x, y, w, h)
        };
        let commands = {
            let (x, y, w) = select_commands::CHIP;
            (x, y, w, h)
        };
        let overlap = |a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)| {
            a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
        };
        for other in [
            compare,
            commands,
            CARD,
            select_hero::RATING,
            (0.0, 652.0, VW, 68.0),
        ] {
            assert!(!overlap(rules, other), "{rules:?} overlaps {other:?}");
        }
        assert!(rules.1 + rules.3 <= compare.1);
    }

    #[test]
    fn the_rules_sheet_fits_above_the_footer() {
        let (x, y, w, h) = select_rules::PANEL;
        assert!(x >= 0.0 && y >= 0.0 && x + w <= VW && y + h <= 652.0);
        for row in 0..select_rules::ROWS {
            let (rx, ry, rw, rh) = select_rules::row_rect(row);
            assert!(rx >= x && rx + rw <= x + w);
            assert!(ry >= y && ry + rh <= y + h);
        }
    }
}

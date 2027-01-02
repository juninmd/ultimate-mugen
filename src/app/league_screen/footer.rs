use super::outcome::outcome_copy;
use super::FIGHT_BTN;
use crate::app::App;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::modes::league::Report;
use crate::ui::*;

impl App {
    pub(super) fn league_left_footer(
        &self,
        report: Option<Report>,
        accent: Color,
        bx: f32,
        bw: f32,
        ly: f32,
        pulse: f32,
    ) {
        if let Some(r) = report {
            let (head, sub, col) = outcome_copy(&r);
            self.ui.rect(
                bx,
                ly + 386.0,
                bw,
                58.0,
                Color::new(col.r, col.g, col.b, 0.14),
            );
            self.ui.rect(bx, ly + 386.0, 5.0, 58.0, col);
            self.ui
                .text(&head, bx + 18.0, ly + 408.0, 15.0, col, Align::Left, true);
            self.ui
                .text(&sub, bx + 18.0, ly + 430.0, 14.0, WHITE, Align::Left, false);
        } else {
            self.ui.text(
                tr3(
                    "PRONTO PARA O PRÓXIMO DUELO",
                    "READY FOR THE NEXT BOUT",
                    "LISTO PARA EL PRÓXIMO DUELO",
                ),
                bx + 18.0,
                ly + 420.0,
                15.0,
                hex("#7f88ad"),
                Align::Left,
                false,
            );
        }
        let hot = self.hover_rect(FIGHT_BTN.0, FIGHT_BTN.1, FIGHT_BTN.2, FIGHT_BTN.3);
        self.slanted_button(
            FIGHT_BTN,
            tr3("LUTAR [ENTER]", "FIGHT [ENTER]", "LUCHAR [ENTER]"),
            accent,
            if hot { 1.0 } else { pulse },
        );
        self.ui.text(
            tr3(
                "[ESQ/DIR] trocar adversário · [ESC] sair",
                "[LEFT/RIGHT] switch opponent · [ESC] quit",
                "[IZQ/DER] cambiar rival · [ESC] salir",
            ),
            bx,
            ly + 526.0,
            13.0,
            hex("#a49cc0"),
            Align::Left,
            false,
        );
    }
}

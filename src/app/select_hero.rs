use super::select_hero_art::HeroArt;
use super::*;

const HERO_CX: f32 = 250.0;
const HERO_FEET: f32 = 408.0;
const HERO_W: f32 = 440.0;
const HERO_H: f32 = 318.0;
pub(super) const INFO_RIGHT: f32 = VW - 40.0;
pub(super) const INFO_W: f32 = 700.0;
pub(super) const NAME_Y: f32 = 196.0;
pub(super) const RATING: (f32, f32, f32, f32) = (INFO_RIGHT - 420.0, NAME_Y + 50.0, 420.0, 40.0);
const NAME_MAX: f32 = 70.0;

pub(super) fn side_accent(side: usize) -> Color {
    if side == 0 {
        hex("#3fa9ff")
    } else {
        hex("#ff4d6d")
    }
}

impl App {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn select_hero_side(
        &mut self,
        side: usize,
        idx: Option<usize>,
        locked: bool,
        hovering: bool,
        pal: i32,
        label: &str,
    ) {
        if hovering {
            if let Some(i) = idx {
                return self.select_hero(side, i, locked, pal, label);
            }
        }
        self.select_card(side, idx, locked, label);
    }

    fn select_hero(&mut self, side: usize, i: usize, locked: bool, pal: i32, label: &str) {
        let s = self.ui.s;
        let col = rgb(self.reg.chars[i].color);
        let acc = side_accent(side);
        self.select_panel_note(side, i);
        let ease = if locked {
            1.0
        } else {
            1.0 - (1.0 - (self.sel_dwell / 0.3).min(1.0)).powi(3)
        };
        glow(
            self.ui.x(HERO_CX),
            self.ui.y(HERO_FEET - 150.0),
            260.0 * s,
            alpha(col, 0.5),
        );
        draw_ellipse(
            self.ui.x(HERO_CX),
            self.ui.y(HERO_FEET + 6.0),
            130.0 * s,
            14.0 * s,
            0.0,
            Color::new(0.0, 0.0, 0.0, 0.5),
        );
        self.char_tint = Color::new(1.0, 1.0, 1.0, ease);
        let slide = (1.0 - ease) * 80.0;
        match self.hero_art(i, pal) {
            HeroArt::Pose(d) => {
                let anim = if locked && d.anims.contains_key(&181) {
                    181
                } else {
                    0
                };
                let t = self.preview_t;
                self.draw_char_fit(
                    &d,
                    anim,
                    t,
                    HERO_CX - slide,
                    HERO_FEET,
                    HERO_W,
                    HERO_H,
                    false,
                );
            }
            HeroArt::Portrait(sprite) => {
                self.hero_portrait(&sprite, HERO_CX - slide, HERO_FEET, vec2(HERO_W, HERO_H));
            }
            HeroArt::Loading => self.ui.progress_bar(
                HERO_CX - 90.0,
                HERO_FEET - 160.0,
                180.0,
                (self.sel_dwell / 0.4).min(0.95),
                crate::i18n::t("common.loading"),
            ),
            HeroArt::Nothing => {}
        }
        self.char_tint = WHITE;
        if self.sel_flash.0 == side && self.sel_flash.1 > 0.0 {
            let f = self.sel_flash.1;
            draw_circle_lines(
                self.ui.x(HERO_CX),
                self.ui.y(HERO_FEET - 160.0),
                (1.0 - f) * 360.0 * s,
                5.0 * s,
                alpha(acc, f),
            );
            self.ui.rect(
                0.0,
                84.0,
                VW,
                336.0,
                Color::new(1.0, 1.0, 1.0, 0.25 * f * f),
            );
        }
        self.select_hero_info(side, i, locked, label);
    }

    fn select_hero_info(&mut self, side: usize, i: usize, locked: bool, label: &str) {
        let ui = &self.ui;
        let e = &self.reg.chars[i];
        let col = rgb(e.color);
        let acc = side_accent(side);
        let name = self.names_up[i].as_str();
        let size =
            (NAME_MAX * INFO_W / ui.measure(name, NAME_MAX, true).max(1.0)).clamp(30.0, NAME_MAX);
        let slide = self.select_name_slide(side);
        let x = INFO_RIGHT + slide;
        ui.text(name, x + 9.0, NAME_Y + 8.0, size, col, Align::Right, true);
        ui.text_bold(
            name,
            x,
            NAME_Y,
            size,
            if locked { hex("#ffcc33") } else { WHITE },
            BLACK,
            Align::Right,
        );
        let series = crate::credit_line::truncate(crate::i18n::fighter_lines::shown(&e.series), 48)
            .to_uppercase();
        ui.text(
            &series,
            INFO_RIGHT,
            NAME_Y + 34.0,
            17.0,
            Color::new(0.85, 0.88, 0.96, 0.9),
            Align::Right,
            false,
        );
        let mut tag_right = INFO_RIGHT;
        let mut tag = |text: &str, fill: Color| {
            let w = ui.measure(text, 14.0, true) + 26.0;
            let x = tag_right - w;
            ui.quad(
                [
                    vec2(x + 6.0, 104.0),
                    vec2(x + w, 104.0),
                    vec2(x + w - 6.0, 126.0),
                    vec2(x, 126.0),
                ],
                fill,
            );
            ui.text(text, x + w * 0.5, 121.0, 14.0, BLACK, Align::Center, true);
            tag_right = x - 8.0;
        };
        tag(label, acc);
        if locked {
            tag(crate::i18n::tr3("PRONTO", "READY", "LISTO"), hex("#ffcc33"));
        } else if e.mugen {
            tag("MUGEN", hex("#22e8ff"));
        }
        self.rating_strip(RATING.0, RATING.1, RATING.2, i);
        self.select_author(&e.author, INFO_RIGHT - 190.0, NAME_Y + 104.0);
        self.rules_chip();
        self.compare_chip();
        self.commands_chip();
    }
}

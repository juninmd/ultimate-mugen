use super::super::rating_badge::{short_names, tone};
use super::super::select_hero_art::HeroArt;
use super::*;
use crate::poly;

const TIP: f32 = 560.0;
const EDGE: f32 = 6.0;

struct Metal {
    light: &'static str,
    deep: &'static str,
    name: fn() -> &'static str,
}

fn metal(overall: f32) -> Metal {
    match overall.round() as i32 {
        85.. => Metal {
            light: "#fff2b0",
            deep: "#c9861a",
            name: || tr3("LENDA", "LEGEND", "LEYENDA"),
        },
        75..=84 => Metal {
            light: "#ffe07a",
            deep: "#a8741c",
            name: || tr3("OURO", "GOLD", "ORO"),
        },
        65..=74 => Metal {
            light: "#f2f5fb",
            deep: "#7f8aa0",
            name: || tr3("PRATA", "SILVER", "PLATA"),
        },
        _ => Metal {
            light: "#eab07c",
            deep: "#7d4a26",
            name: || tr3("BRONZE", "BRONZE", "BRONCE"),
        },
    }
}

fn outline(x: f32, y: f32, inset: f32) -> [Vec2; 7] {
    let (l, r, t, b) = (x + inset, x + CARD_W - inset, y + inset, y + TIP - inset);
    let mid = x + CARD_W / 2.0;
    [
        vec2(l + 26.0, t),
        vec2(r - 26.0, t),
        vec2(r, t + 26.0),
        vec2(r, b - 64.0),
        vec2(mid, b),
        vec2(l, b - 64.0),
        vec2(l, t + 26.0),
    ]
}

impl App {
    pub(in crate::app) fn compare_card(&mut self, side: usize, i: usize, age: f32, active: bool) {
        let k = 1.0 - (1.0 - (age / 0.35).clamp(0.0, 1.0)).powi(3);
        let away = (1.0 - k) * if side == 0 { -220.0 } else { 220.0 };
        let (x, y) = (CARD_X[side] + away, CARD_Y);
        let rating = self.rating(i);
        let (metal, own) = (metal(rating.overall()), rgb(self.reg.chars[i].color));
        let at = |inset: f32| outline(x, y, inset).map(|p| self.sp(p.x, p.y));
        if active {
            glow(
                self.ui.x(x + CARD_W / 2.0),
                self.ui.y(y + 270.0),
                360.0 * self.ui.s,
                alpha(side_accent(side), 0.35 * k),
            );
        }
        poly::grad_v(
            &at(0.0),
            alpha(hex(metal.light), k),
            alpha(hex(metal.deep), k),
        );
        poly::grad_v(
            &at(EDGE),
            alpha(poly::shade(own, 0.62), k),
            alpha(hex("#0c0718"), k),
        );
        poly::outline(
            &at(EDGE + 4.0),
            1.2 * self.ui.s,
            alpha(hex(metal.light), 0.45 * k),
        );
        self.card_art(i, side, x, y, k);
        let count = ((age - 0.25) / 0.8).clamp(0.0, 1.0);
        let grown = 1.0 - (1.0 - count).powi(3);
        self.ui.text_bold(
            &format!("{:.0}", rating.overall() * grown),
            x + 30.0,
            y + 88.0,
            72.0,
            hex(metal.light),
            BLACK,
            Align::Left,
        );
        self.ui.text_bold(
            (metal.name)(),
            x + 34.0,
            y + 114.0,
            17.0,
            alpha(hex(metal.light), k),
            alpha(BLACK, k),
            Align::Left,
        );
        self.card_name(i, x, y, alpha(hex(metal.light), k));
        for (cell, (name, value)) in short_names().iter().zip(rating.rows()).enumerate() {
            let (cx, cy) = (
                x + 44.0 + (cell % 2) as f32 * 136.0,
                y + 398.0 + (cell / 2) as f32 * 42.0,
            );
            self.rating_box((cx, cy, 52.0, 32.0), value * grown, k);
            self.ui.text(
                name,
                cx + 62.0,
                cy + 24.0,
                20.0,
                alpha(WHITE, k),
                Align::Left,
                true,
            );
        }
        let tag = if side == 0 {
            "P1"
        } else if self.mode == Mode::Versus {
            "P2"
        } else {
            "CPU"
        };
        self.ui.text(
            tag,
            x + CARD_W / 2.0,
            y + 528.0,
            22.0,
            alpha(side_accent(side), k),
            Align::Center,
            true,
        );
        self.ui.rect(
            x + CARD_W / 2.0 - 0.8,
            y + 402.0,
            1.6,
            70.0,
            alpha(tone(rating.overall()), 0.35 * k),
        );
    }

    fn card_name(&self, i: usize, x: f32, y: f32, ink: Color) {
        let name = &self.reg.chars[i].name.to_uppercase();
        let size = self.fit_size(name, 28.0, 14.0, CARD_W - 50.0);
        self.ui.rect(
            x + EDGE,
            y + 340.0,
            CARD_W - 2.0 * EDGE,
            44.0,
            Color::new(0.0, 0.0, 0.0, 0.55),
        );
        self.ui.text(
            &self.fit_label(name, size, CARD_W - 50.0),
            x + CARD_W / 2.0,
            y + 362.0 + size * 0.36,
            size,
            ink,
            Align::Center,
            true,
        );
    }

    fn card_art(&mut self, i: usize, side: usize, x: f32, y: f32, k: f32) {
        let (cx, feet) = (x + CARD_W / 2.0 + 24.0, y + 338.0);
        self.char_tint = alpha(WHITE, k);
        match self.hero_art(i, 1) {
            HeroArt::Pose(d) => {
                self.draw_char_fit(&d, 0, self.preview_t, cx, feet, 270.0, 300.0, side == 1)
            }
            HeroArt::Portrait(sprite) => self.hero_portrait(&sprite, cx, feet, vec2(270.0, 300.0)),
            HeroArt::Loading => self.ui.progress_bar(
                cx - 80.0,
                feet - 130.0,
                160.0,
                (self.sel_dwell / 0.8).min(0.95),
                crate::i18n::t("common.loading"),
            ),
            HeroArt::Nothing => {}
        }
        self.char_tint = WHITE;
    }
}

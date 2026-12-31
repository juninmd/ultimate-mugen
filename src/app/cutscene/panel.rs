use super::stagecraft::{light, LETTERBOX};
use super::Page;
use crate::app::App;
use crate::comic::balloon::Caption;
use crate::comic::lettering::{sfx, spoken_line, spoken_width, Sfx};
use crate::comic::{CREAM, INK};
use crate::gfx::*;
use crate::i18n::tr3;
use crate::poly;
use crate::ui::*;

const BOX: (f32, f32, f32, f32) = (90.0, 574.0, 1100.0, 104.0);
const FACE: f32 = 156.0;
const SLANT: f32 = 14.0;
const TEXT_MARGIN: f32 = 26.0;
const TEXT_SIZE: f32 = 22.0;
pub(super) const LETTERS_PER_SECOND: f32 = 48.0;

pub(super) fn spoken(page: &Page, t: f32) -> (usize, bool) {
    let total = page.text.chars().count();
    let shown = ((t * LETTERS_PER_SECOND) as usize).min(total);
    (shown, shown >= total)
}

impl App {
    pub(super) fn scene_bars(
        &self,
        (act, scene): (&str, &str),
        accent: Color,
        page: usize,
        pages: usize,
    ) {
        self.ui.rect(0.0, 0.0, VW, 56.0, BLACK);
        self.ui.rect(0.0, VH - LETTERBOX, VW, LETTERBOX, BLACK);
        self.ui
            .text(act, 94.0, 24.0, 14.0, light(accent), Align::Left, true);
        self.ui
            .text(scene, 94.0, 44.0, 18.0, WHITE, Align::Left, true);
        self.ui.text(
            &format!("{}/{}", page + 1, pages),
            1186.0,
            38.0,
            15.0,
            hex("#a49cc0"),
            Align::Right,
            true,
        );
    }

    pub(super) fn scene_card(&self, (title, sub): (&str, &str), accent: Color, t: f32) {
        let since = if crate::tweaks::current().reduce_motion {
            9.0
        } else {
            t - 0.8
        };
        let size = self.fit_size(title, 58.0, 26.0, 560.0);
        sfx(
            &self.ui,
            &Sfx {
                text: title,
                x: 94.0,
                y: 156.0,
                size,
                slope: -0.02,
                fill: poly::lerp_c(light(accent), CREAM, 0.6),
                edge: INK,
            },
            since * 1.6,
        );
        Caption {
            text: sub,
            x: 98.0,
            y: 178.0,
            wide: 600.0,
            size: 19.0,
        }
        .draw(&self.ui, since - 0.5);
    }

    pub(super) fn scene_panel(
        &mut self,
        name: &str,
        col: Color,
        page: &Page,
        t: f32,
        speaker: Option<(usize, Color)>,
    ) {
        let (x, y, w, h) = BOX;
        let s = self.ui.s;
        let body = slant(&self.ui, BOX);
        poly::grad_v(
            &body,
            Color::new(0.05, 0.03, 0.12, 0.9),
            Color::new(0.02, 0.01, 0.06, 0.94),
        );
        poly::outline(&body, 2.0 * s, alpha(col, 0.9));
        let start = speaker.map_or(x, |_| x + FACE);
        poly::grad_h(
            &slant(&self.ui, (start, y - 30.0, 400.0, 30.0)),
            alpha(col, 0.95),
            alpha(col, 0.35),
        );
        self.ui.text(
            name,
            start + 22.0,
            y - 8.0,
            self.fit_size(name, 20.0, 12.0, 360.0),
            WHITE,
            Align::Left,
            true,
        );
        if let Some((index, veil)) = speaker {
            self.speaker_face(index, col, veil);
        }
        let (mut left, done) = spoken(page, t);
        let shake = if crate::tweaks::current().reduce_motion || done {
            0.0
        } else {
            t
        };
        let wide = x + w - TEXT_MARGIN * 2.0 - start;
        for (row, line) in crate::profile::wrap(&page.text, wide, |line| {
            spoken_width(&self.ui, line, TEXT_SIZE)
        })
        .iter()
        .enumerate()
        {
            let written: String = line.chars().take(left).collect();
            left = left.saturating_sub(line.chars().count() + 1);
            spoken_line(
                &self.ui,
                &written,
                (start + TEXT_MARGIN, y + 33.0 + row as f32 * 28.0),
                TEXT_SIZE,
                (WHITE, light(col)),
                shake,
            );
        }
        if done {
            let c = vec2(self.ui.x(1160.0), self.ui.y(y + h - 18.0));
            let blink = Color::new(1.0, 1.0, 1.0, 0.5 + 0.5 * (self.ui.t * 5.0).sin().abs());
            poly::solid(
                &[
                    c + vec2(-7.0, -8.0) * s,
                    c + vec2(8.0, 0.0) * s,
                    c + vec2(-7.0, 8.0) * s,
                ],
                blink,
            );
        }
    }

    fn speaker_face(&mut self, index: usize, col: Color, veil: Color) {
        let (x, y, _, h) = BOX;
        let top = y + h - FACE;
        let frame = slant(&self.ui, (x, top, FACE, FACE));
        set_clip(Some(&frame));
        self.face_tile(index, x, top, FACE, 1.0);
        set_clip(None);
        poly::solid(&frame, veil);
        poly::outline(&frame, 3.0 * self.ui.s, light(col));
    }
}

fn slant(ui: &Ui, (x, y, w, h): (f32, f32, f32, f32)) -> [Vec2; 4] {
    [
        (x + SLANT, y),
        (x + w, y),
        (x + w - SLANT, y + h),
        (x, y + h),
    ]
    .map(|(a, b)| vec2(ui.x(a), ui.y(b)))
}

pub(super) fn hint(kind: u8, last: bool) -> &'static str {
    if kind == 0 {
        return tr3(
            "ENTER/A avançar · START pular · ESC/B voltar",
            "ENTER/A next · START skip · ESC/B back",
            "ENTER/A avanzar · START saltar · ESC/B volver",
        );
    }
    if last {
        tr3(
            "ENTER/A voltar ao menu · ESC/START pular",
            "ENTER/A back to menu · ESC/START skip",
            "ENTER/A volver al menú · ESC/START saltar",
        )
    } else {
        tr3(
            "ENTER/A avançar · ESC/START pular",
            "ENTER/A next · ESC/START skip",
            "ENTER/A avanzar · ESC/START saltar",
        )
    }
}

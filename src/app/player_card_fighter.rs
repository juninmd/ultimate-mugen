use super::*;
use crate::player_card::{mastery, matches_word};

const PAD: f32 = 12.0;
const MAX_FACE: f32 = 100.0;

impl App {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn fighter_card(
        &mut self,
        (x, y, w, h): (f32, f32, f32, f32),
        place: usize,
        name: &str,
        count: u32,
        color: Color,
        index: Option<usize>,
    ) {
        self.ui.adapted_glass(x, y, w, h, color, 1.0);
        let face = (h - PAD * 2.0).min(MAX_FACE);
        let face_y = y + (h - face) / 2.0;
        match index {
            Some(index) => self.face_tile(index, x + PAD, face_y, face, 1.0),
            None => {
                self.ui
                    .rect(x + PAD, face_y, face, face, Color::new(1.0, 1.0, 1.0, 0.06));
                self.ui.text(
                    "?",
                    x + PAD + face / 2.0,
                    face_y + face * 0.7,
                    face * 0.56,
                    Color::new(1.0, 1.0, 1.0, 0.25),
                    Align::Center,
                    true,
                );
            }
        }
        self.ui
            .rect_lines(x + PAD, face_y, face, face, 1.5, alpha(WHITE, 0.45));
        let text_x = x + PAD * 2.0 + face;
        let room = x + w - text_x - PAD;
        self.ui.text(
            &format!("#{place}"),
            text_x,
            face_y + 20.0,
            18.0,
            hex("#ffcc33"),
            Align::Left,
            true,
        );
        let size = self.fit_size(name, 21.0, 11.0, room);
        self.ui
            .text(name, text_x, face_y + 48.0, size, WHITE, Align::Left, true);
        self.ui.text(
            &format!("{count} {}", matches_word(count)),
            text_x,
            face_y + 74.0,
            16.0,
            hex("#d8d0f0"),
            Align::Left,
            false,
        );
        let xp = index.map_or(0, |i| self.player.fighter_xp_of(&self.reg.chars[i].id));
        let level = mastery(xp);
        let rank = crate::player_card::title(level.level);
        self.ui.text(
            &format!(
                "{} {} · {rank}",
                crate::i18n::tr3("NV", "LV", "NV"),
                level.level
            ),
            x + w - PAD,
            face_y + 20.0,
            16.0,
            hex("#7dffb0"),
            Align::Right,
            true,
        );
        self.ui
            .adapted_meter(text_x, face_y + 82.0, room, level.progress);
    }
}

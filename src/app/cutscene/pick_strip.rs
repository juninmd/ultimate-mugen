use crate::app::App;
use crate::controls::nav;
use crate::gfx::*;
use crate::ui::*;
use std::ops::Range;

const TILES: usize = 9;
const TILE: f32 = 84.0;
const GAP: f32 = 12.0;
const STRIP_Y: f32 = 520.0;
const BUTTON: (f32, f32, f32, f32) = (430.0, 640.0, 420.0, 48.0);

pub(super) enum Answer {
    Browse(usize),
    Accept,
    Back,
}

pub(super) struct Tile {
    pub slot: usize,
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub hot: bool,
}

fn window(cursor: usize, slots: usize) -> Range<usize> {
    let shown = slots.min(TILES);
    let first = cursor.saturating_sub(TILES / 2).min(slots - shown);
    first..first + shown
}

fn tile_x(slot: usize, visible: &Range<usize>) -> f32 {
    let wide = visible.len() as f32 * (TILE + GAP) - GAP;
    (VW - wide) / 2.0 + (slot - visible.start) as f32 * (TILE + GAP)
}

impl App {
    pub(super) fn pick_heading(&self, (above, title, below): (&str, &str, &str), color: Color) {
        let clear = Color::new(0.0, 0.0, 0.0, 0.0);
        let dark = Color::new(0.02, 0.01, 0.05, 0.94);
        self.ui.gradient_v(0.0, 0.0, VW, 170.0, dark, clear);
        self.ui.gradient_v(0.0, 430.0, VW, 90.0, clear, dark);
        self.ui.rect(0.0, 520.0, VW, 200.0, dark);
        self.ui.text(
            above,
            VW / 2.0,
            46.0,
            16.0,
            hex("#ffcc33"),
            Align::Center,
            true,
        );
        self.ui.text_bold(
            title,
            VW / 2.0,
            92.0,
            self.fit_size(title, 40.0, 24.0, 1100.0),
            color,
            BLACK,
            Align::Center,
        );
        self.ui.text(
            below,
            VW / 2.0,
            122.0,
            17.0,
            alpha(WHITE, 0.85),
            Align::Center,
            false,
        );
    }

    pub(super) fn pick_strip(
        &mut self,
        cursor: usize,
        slots: usize,
        face: impl Fn(&mut App, &Tile),
    ) {
        let visible = window(cursor, slots);
        for slot in visible.clone() {
            let hot = slot == cursor;
            let grow = if hot { 5.0 } else { 0.0 };
            let tile = Tile {
                slot,
                x: tile_x(slot, &visible) - grow,
                y: STRIP_Y - grow,
                size: TILE + grow * 2.0,
                hot,
            };
            face(self, &tile);
            self.ui.rect_lines(
                tile.x,
                tile.y,
                tile.size,
                tile.size,
                if hot { 3.0 } else { 1.0 },
                if hot {
                    hex("#ffcc33")
                } else {
                    alpha(WHITE, 0.35)
                },
            );
        }
        let ends = [
            (
                visible.start > 0,
                tile_x(visible.start, &visible) - 30.0,
                "<",
            ),
            (
                visible.end < slots,
                tile_x(visible.end - 1, &visible) + TILE + 30.0,
                ">",
            ),
        ];
        for (more, x, arrow) in ends {
            if more {
                self.ui.text(
                    arrow,
                    x,
                    STRIP_Y + 54.0,
                    30.0,
                    hex("#ffcc33"),
                    Align::Center,
                    true,
                );
            }
        }
    }

    pub(super) fn pick_button(&self, label: &str, color: Color, hint: &str) {
        self.slanted_button(BUTTON, label, color, 0.5 + 0.5 * (self.ui.t * 3.0).sin());
        self.ui.text(
            hint,
            VW / 2.0,
            708.0,
            14.0,
            alpha(WHITE, 0.75),
            Align::Center,
            false,
        );
    }

    pub(super) fn pick_answer(&mut self, cursor: usize, slots: usize) -> Answer {
        if self.c.pressed(nav::BACK) {
            return Answer::Back;
        }
        let visible = window(cursor, slots);
        let touched = visible
            .clone()
            .find(|&slot| self.tapped_in(tile_x(slot, &visible), STRIP_Y, TILE, TILE));
        let (x, y, w, h) = BUTTON;
        if self.c.pressed(nav::OK | nav::START)
            || self.tapped_in(x, y, w, h)
            || touched == Some(cursor)
        {
            return Answer::Accept;
        }
        let next = if self.c.pressed(nav::RIGHT) {
            (cursor + 1) % slots
        } else if self.c.pressed(nav::LEFT) {
            (cursor + slots - 1) % slots
        } else {
            touched.unwrap_or(cursor)
        };
        if next != cursor {
            self.audio.sfx("select");
        }
        Answer::Browse(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strip_always_shows_the_cursor_and_stays_on_screen() {
        for slots in [1, 2, 9, 10, 1000] {
            for cursor in [0, slots / 2, slots - 1] {
                let visible = window(cursor, slots);
                assert!(
                    visible.contains(&cursor)
                        && visible.end <= slots
                        && visible.len() == slots.min(TILES)
                );
                assert!(
                    tile_x(visible.start, &visible) > 30.0
                        && tile_x(visible.end - 1, &visible) + TILE < VW - 30.0
                );
            }
        }
    }
}

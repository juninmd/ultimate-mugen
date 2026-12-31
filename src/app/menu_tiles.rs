use super::menu_focus::mix;
use super::menu_icons::ICON_OF;
use super::*;
use crate::ui_tokens::*;

const ROWS: usize = 9;
const GAP: f32 = 10.0;
const TILE_W: f32 = (LIST_W - GAP) / 2.0;
const PITCH: f32 = 53.0;
const TILE_H: f32 = 45.0;
const TOP: f32 = 184.0;
const SLANT: f32 = 12.0;
const GROW: f32 = 4.0;

pub(super) fn tile_rect(item: usize) -> (f32, f32) {
    (
        LIST_X + (item / ROWS) as f32 * (TILE_W + GAP),
        TOP + (item % ROWS) as f32 * PITCH,
    )
}

pub(super) fn step_right(cur: usize, count: usize) -> usize {
    if cur >= ROWS {
        cur
    } else {
        (cur + ROWS).min(count - 1)
    }
}

pub(super) fn step_left(cur: usize) -> usize {
    cur.checked_sub(ROWS).unwrap_or(cur)
}

pub(super) fn next_difficulty(level: i32) -> i32 {
    if level >= 8 {
        1
    } else {
        level + 1
    }
}

fn tile_shape(x: f32, y: f32, w: f32, h: f32) -> [Vec2; 4] {
    [
        vec2(x + SLANT, y),
        vec2(x + w, y),
        vec2(x + w - SLANT, y + h),
        vec2(x, y + h),
    ]
}

impl App {
    pub(super) fn menu_tiles(&mut self, mut cur: usize) -> (usize, bool) {
        let mut clicked = false;
        let pointer_moved = mouse_delta_position().length() > 0.0;
        for i in 0..MENU.len() {
            let (x, y) = tile_rect(i);
            if pointer_moved && cur != i && self.hover_rect(x, y, TILE_W, TILE_H) {
                self.audio.sfx("select");
                cur = i;
            }
            if self.clicked_rect(x, y, TILE_W, TILE_H) {
                cur = i;
                clicked = true;
            }
        }
        for i in 0..MENU.len() {
            self.menu_tile(i);
        }
        (cur, clicked)
    }

    fn menu_tile_label(&self, item: usize) -> String {
        let name = self.menu_text(MENU[item].0);
        if item == 0 && !self.story_enabled() {
            return format!("{name} [{}]", crate::i18n::tr3("OFF", "OFF", "OFF"));
        }
        name
    }

    fn menu_tile(&self, item: usize) {
        let ui = &self.ui;
        let lit = self.menu_focus.level(item);
        let delay = (item % ROWS) as f32 * 0.035 + (item / ROWS) as f32 * 0.09;
        let shown = 1.0 - (1.0 - ((self.screen_t - 0.05 - delay) / 0.28).clamp(0.0, 1.0)).powi(3);
        let (base_x, base_y) = tile_rect(item);
        let grow = GROW * lit;
        let (x, y) = (base_x - (1.0 - shown) * 90.0 - grow, base_y - grow * 0.5);
        let (w, h) = (TILE_W + grow * 2.0, TILE_H + grow);
        let accent = crate::menu_art::accent_of(item);
        let tint = |k: f32, a: f32| Color::new(accent.r * k, accent.g * k, accent.b * k, a * shown);
        let shape = tile_shape(x, y, w, h);
        let corners = shape.map(|q| vec2(ui.x(q.x), ui.y(q.y)));
        if lit > 0.01 {
            ui.quad(
                tile_shape(x - 5.0, y - 5.0, w + 10.0, h + 10.0),
                tint(1.0, 0.2 * lit),
            );
        }
        crate::poly::grad_v(
            &corners,
            Color::new(0.16, 0.13, 0.27, 0.86 * shown),
            Color::new(0.07, 0.05, 0.15, 0.9 * shown),
        );
        if lit > 0.01 {
            let pulse = 0.88 + 0.12 * (ui.t * 5.0).sin();
            crate::poly::grad_v(&corners, tint(1.12 * pulse, lit), tint(0.72 * pulse, lit));
            self.menu_epic_sweep(x, y, w, h, shown * lit);
        }
        crate::poly::outline(
            &corners,
            ui.s.max(1.0),
            Color::new(1.0, 1.0, 1.0, mix(0.1, 0.75, lit) * shown),
        );
        let edge = mix(4.0, 7.0, lit);
        let bar = crate::poly::lerp_c(tint(1.0, 0.9), Color::new(1.0, 1.0, 1.0, shown), lit);
        ui.quad(
            [
                vec2(x + SLANT, y),
                vec2(x + SLANT + edge, y),
                vec2(x + edge, y + h),
                vec2(x, y + h),
            ],
            bar,
        );
        let ink = hex("#12051f");
        let label_color = crate::poly::lerp_c(
            Color::new(1.0, 1.0, 1.0, 0.92 * shown),
            Color { a: shown, ..ink },
            lit,
        );
        self.menu_icon(ICON_OF[item], x + 34.0, y + h * 0.5, label_color);
        let label = self.menu_tile_label(item);
        let size = self.fit_size(&label, mix(19.0, 21.0, lit), 13.0, TILE_W - 74.0);
        ui.text(
            &label,
            x + 56.0,
            y + h * 0.5 + size * 0.36,
            size,
            label_color,
            Align::Left,
            true,
        );
        if MENU[item].0 == "menu.player_card" {
            self.daily_badge(x + w - 64.0, y + h * 0.5 - 12.0, shown);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_has_its_own_tile_inside_the_panel() {
        let tiles: Vec<_> = (0..MENU.len()).map(tile_rect).collect();
        for (i, &(x, y)) in tiles.iter().enumerate() {
            assert!(x >= LIST_X && x + TILE_W <= LIST_X + LIST_W + 0.1);
            assert!(y + TILE_H <= VH - 40.0, "item {i} reaches the footer");
            assert!(!tiles[..i].contains(&(x, y)));
        }
    }

    #[test]
    fn sideways_moves_change_column_and_stay_on_real_items() {
        assert_eq!(step_right(1, 18), 10);
        assert_eq!(step_right(8, 18), 17);
        assert_eq!(step_right(12, 18), 12);
        assert_eq!(step_left(10), 1);
        assert_eq!(step_left(4), 4);
    }

    #[test]
    fn difficulty_cycles_through_every_level() {
        let mut level = 1;
        let seen: Vec<i32> = (0..8)
            .map(|_| {
                let next = next_difficulty(level);
                std::mem::replace(&mut level, next)
            })
            .collect();
        assert_eq!(seen, (1..=8).collect::<Vec<_>>());
        assert_eq!(level, 1);
    }
}

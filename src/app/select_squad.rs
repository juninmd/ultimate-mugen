use super::*;
use ume_engine::matchs::BOSS_SQUAD_MAX;

const LABELS: [&str; BOSS_SQUAD_MAX] = [
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17",
    "18", "19", "20",
];
const STRIP_W: f32 = 640.0;
const STRIP_H: f32 = 46.0;
const STRIP_Y: f32 = 598.0;
const NAMED_MAX: usize = 7;
const ROW_MAX: usize = 10;

pub(super) fn slot_label(k: usize) -> &'static str {
    LABELS[k.min(LABELS.len() - 1)]
}

pub(super) struct Slots {
    pub cols: usize,
    pub w: f32,
    pub h: f32,
    pub gap: f32,
    pub x0: f32,
    pub y0: f32,
}

pub(super) fn slots(n: usize) -> Slots {
    let n = n.max(1);
    let gap = if n > NAMED_MAX { 4.0 } else { 6.0 };
    let rows = n.div_ceil(ROW_MAX);
    let cols = n.div_ceil(rows);
    let w = ((STRIP_W - (cols as f32 - 1.0) * gap) / cols as f32).min(118.0);
    let h = (STRIP_H - (rows as f32 - 1.0) * 2.0) / rows as f32;
    Slots {
        cols,
        w,
        h,
        gap,
        x0: (VW - (cols as f32 * w + (cols as f32 - 1.0) * gap)) / 2.0,
        y0: STRIP_Y,
    }
}

impl Slots {
    pub fn at(&self, k: usize) -> (f32, f32) {
        (
            self.x0 + (k % self.cols) as f32 * (self.w + self.gap),
            self.y0 + (k / self.cols) as f32 * (self.h + 2.0),
        )
    }
}

impl App {
    pub(super) fn select_squad_strip(&mut self, pulse: f32) {
        let n = self.team_n;
        let grid = slots(n);
        let (sw, sh) = (grid.w, grid.h);
        if let Some(team) = self.team_rating(&self.team_pick) {
            self.rating_box(
                (grid.x0 - 58.0, grid.y0 + 6.0, 50.0, 34.0),
                team.overall(),
                1.0,
            );
        }
        for k in 0..n {
            let (x, y) = grid.at(k);
            crate::menu_art::glass(&self.ui, x, y, sw, sh, 1.0);
            let Some(i) = self.team_pick.get(k).copied() else {
                self.empty_squad_slot(k, (x, y, sw, sh), pulse);
                continue;
            };
            self.ui
                .rect(x, y, sw, sh, alpha(rgb(self.reg.chars[i].color), 0.5));
            let face = sh - 4.0;
            if n > NAMED_MAX {
                self.portrait_fit(i, x + (sw - face) / 2.0, y + 2.0, face, face);
                continue;
            }
            self.portrait_fit(i, x + 2.0, y + 2.0, face, face);
            self.ui.text(
                clip(
                    crate::registry::short_name(&self.names_up[i]),
                    if n > 5 { 5 } else { 7 },
                ),
                x + 46.0,
                y + 28.0,
                if n > 5 {
                    10.0
                } else if n > 4 {
                    11.0
                } else {
                    13.0
                },
                WHITE,
                Align::Left,
                true,
            );
        }
    }

    fn empty_squad_slot(&self, k: usize, (x, y, w, h): (f32, f32, f32, f32), pulse: f32) {
        let now = k == self.team_pick.len();
        if now {
            self.ui
                .rect(x, y, w, h, Color::new(1.0, 0.8, 0.2, 0.14 + 0.12 * pulse));
            self.ui.rect_lines(x, y, w, h, 2.0, hex("#ffcc33"));
        }
        let size = (h * 0.7).min(20.0);
        self.ui.text(
            slot_label(k),
            x + w / 2.0,
            y + h / 2.0 + size * 0.4,
            size,
            Color::new(1.0, 1.0, 1.0, if now { 0.9 } else { 0.3 }),
            Align::Center,
            true,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twenty_slots_stay_inside_the_strip_without_overlapping() {
        for n in 1..=BOSS_SQUAD_MAX {
            let grid = slots(n);
            let spots: Vec<(f32, f32)> = (0..n).map(|k| grid.at(k)).collect();
            for (k, &(x, y)) in spots.iter().enumerate() {
                assert!(
                    x >= (VW - STRIP_W) / 2.0 - 0.01 && x + grid.w <= (VW + STRIP_W) / 2.0 + 0.01,
                    "slot {k} of {n} leaves the strip"
                );
                assert!(
                    y >= STRIP_Y && y + grid.h <= STRIP_Y + STRIP_H + 0.01,
                    "slot {k} of {n} leaves the strip"
                );
                assert!(
                    spots[..k]
                        .iter()
                        .all(|&(a, b)| (a - x).abs() >= grid.w || (b - y).abs() >= grid.h),
                    "slot {k} of {n} overlaps"
                );
            }
        }
    }

    #[test]
    fn every_pick_of_a_full_boss_squad_shows_its_own_number() {
        let mut seen: Vec<&str> = (0..BOSS_SQUAD_MAX).map(slot_label).collect();
        seen.dedup();
        assert_eq!(seen.len(), BOSS_SQUAD_MAX);
    }
}

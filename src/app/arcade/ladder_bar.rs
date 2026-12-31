use crate::app::{App, Mode};
use crate::gfx::*;
use crate::i18n::tr3;
use crate::ui::*;
use crate::ui_back::BackChip;

const RAIL_W: f32 = 1200.0;
const RAIL_Y: f32 = 684.0;
const RUNG_H: f32 = 26.0;
const RUNG_GAP: f32 = 6.0;
const RUNGS_SHOWN: usize = 11;
const CHIP_GAP: f32 = 12.0;

pub(crate) struct ArcadeProgress {
    pub match_num: usize,
    pub total: usize,
    pub is_boss: bool,
}

pub(crate) fn arcade_progress(
    ladder: &[usize],
    idx: usize,
    boss: Option<usize>,
) -> Option<ArcadeProgress> {
    if ladder.is_empty() {
        return None;
    }
    let clamped = idx.min(ladder.len() - 1);
    let is_boss = boss.is_some_and(|b| ladder[clamped] == b);
    Some(ArcadeProgress {
        match_num: clamped + 1,
        total: ladder.len(),
        is_boss,
    })
}

fn rail(chip: Option<BackChip>) -> (f32, f32) {
    let left = (VW - RAIL_W) / 2.0;
    let right = left + RAIL_W;
    let start = chip
        .filter(|chip| chip.y < RAIL_Y + RUNG_H)
        .map_or(left, |chip| left.max(chip.x + chip.w + CHIP_GAP));
    (start, right - start)
}

impl App {
    pub(crate) fn draw_arcade_ladder_bar(&self, t: f32) {
        if self.mode != Mode::Arcade {
            return;
        }
        let Some(run) = self.arcade.as_ref() else {
            return;
        };
        let boss = self.boss_idx();
        let Some(prog) = arcade_progress(&run.ladder, run.index, boss) else {
            return;
        };
        let reveal = (t * 2.5).clamp(0.0, 1.0);
        let accent = if prog.is_boss {
            hex("#ff4d6d")
        } else {
            hex("#ffcc33")
        };
        let count = run.ladder.len().min(RUNGS_SHOWN);
        let first = (run.index + 1).saturating_sub(count);
        let (rail_x, rail_w) = rail(
            self.back_chip_visible()
                .then(|| crate::ui_back::layout(&self.ui)),
        );
        let step_w = (rail_w - RUNG_GAP * (count.saturating_sub(1) as f32)) / count.max(1) as f32;
        let ny = RAIL_Y + (1.0 - reveal) * 60.0;
        for (i, &char_idx) in run.ladder.iter().enumerate().skip(first).take(count) {
            let nx = rail_x + (i - first) as f32 * (step_w + RUNG_GAP);
            let cleared = i < run.index;
            let active = i == run.index;
            let rung_boss = boss == Some(char_idx);
            let bg = if active {
                accent
            } else if cleared {
                Color::new(0.12, 0.46, 0.30, 0.95)
            } else if rung_boss {
                Color::new(0.42, 0.10, 0.22, 0.95)
            } else {
                Color::new(0.12, 0.10, 0.22, 0.92)
            };
            let grow = if active { 3.0 } else { 0.0 };
            let shape = self.ui.pts(crate::poly::slanted(
                nx,
                ny - grow,
                step_w,
                RUNG_H + grow * 2.0,
                6.0,
            ));
            crate::poly::grad_v(&shape, bg, crate::poly::shade(bg, 0.62));
            crate::poly::outline(
                &shape,
                self.ui.s,
                Color::new(1.0, 1.0, 1.0, if active { 0.9 } else { 0.22 }),
            );
            let short_name = self
                .reg
                .chars
                .get(char_idx)
                .map(|c| crate::registry::short_name(&c.name))
                .unwrap_or("CPU")
                .to_uppercase();
            let label = if active && run.dreaming {
                tr3("SONHO", "DREAM", "SUEÑO").to_string()
            } else if rung_boss && !active {
                tr3("CHEFE", "BOSS", "JEFE").to_string()
            } else {
                short_name.chars().take(7).collect()
            };
            let fg = if active { hex("#12051f") } else { WHITE };
            self.ui.text(
                &label,
                nx + step_w * 0.5,
                ny + 18.0,
                12.0,
                fg,
                Align::Center,
                active || rung_boss,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arcade_progress_tracks_regular_and_boss_rungs() {
        assert!(arcade_progress(&[], 0, Some(9)).is_none());
        let ladder = vec![1, 2, 3, 9];
        let p0 = arcade_progress(&ladder, 0, Some(9)).unwrap();
        assert_eq!((p0.match_num, p0.total, p0.is_boss), (1, 4, false));
        let p3 = arcade_progress(&ladder, 3, Some(9)).unwrap();
        assert_eq!((p3.match_num, p3.total, p3.is_boss), (4, 4, true));
    }

    #[test]
    fn the_first_rival_starts_after_the_back_button() {
        let chip = BackChip {
            x: 10.0,
            y: 670.0,
            w: 116.0,
            h: 40.0,
        };
        let (x, w) = rail(Some(chip));
        assert!(x >= chip.x + chip.w);
        assert_eq!(x + w, 1240.0);
        assert_eq!(rail(None), (40.0, RAIL_W));
        assert_eq!(rail(Some(BackChip { x: -170.0, ..chip })), (40.0, RAIL_W));
    }
}

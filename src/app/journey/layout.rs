use crate::comic::panel::Panel;
use crate::gfx::Rect;

const GUTTER: f32 = 16.0;
const SIDE: f32 = 0.33;
const LEAN: f32 = 14.0;

fn column(area: Rect, rows: usize, lean: f32) -> Vec<Panel> {
    let tall = (area.h - GUTTER * (rows as f32 - 1.0)) / rows as f32;
    (0..rows)
        .map(|row| {
            let (top, bottom) = (
                area.y + row as f32 * (tall + GUTTER),
                area.y + row as f32 * (tall + GUTTER) + tall,
            );
            let above = if row == 0 { 0.0 } else { lean };
            let below = if row + 1 == rows { 0.0 } else { lean };
            Panel::new([
                (area.x, top + above),
                (area.x + area.w, top - above),
                (area.x + area.w, bottom - below),
                (area.x, bottom + below),
            ])
        })
        .collect()
}

pub(super) fn cover(area: Rect, moments: usize) -> (Panel, Vec<Panel>) {
    let side = area.w * SIDE;
    let (left, right) = (moments.div_ceil(2), moments / 2);
    let mut panels = Vec::with_capacity(moments);
    let mut middle = area;
    if left > 0 {
        panels.extend(column(
            Rect::new(area.x, area.y, side, area.h),
            left,
            LEAN * 0.5,
        ));
        middle.x += side + GUTTER;
        middle.w -= side + GUTTER;
    }
    if right > 0 {
        let at = Rect::new(area.x + area.w - side, area.y, side, area.h);
        panels.extend(column(at, right, -LEAN * 0.5));
        middle.w -= side + GUTTER;
    }
    let (x, y, w, h) = (middle.x, middle.y, middle.w, middle.h);
    (
        Panel::new([(x, y), (x + w, y), (x + w, y + h), (x, y + h)]),
        panels,
    )
}

pub(super) fn strip((x, y): (f32, f32), order: usize) -> Panel {
    let (x, y) = (
        x + (order % 4) as f32 * 172.0,
        y + (order / 4) as f32 * 102.0,
    );
    Panel::new([
        (x + 12.0, y),
        (x + 176.0, y),
        (x + 164.0, y + 92.0),
        (x, y + 92.0),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: Rect = Rect {
        x: 28.0,
        y: 58.0,
        w: 1224.0,
        h: 588.0,
    };

    #[test]
    fn every_moment_gets_its_own_panel_inside_the_page_and_none_covers_the_hero() {
        for moments in 0..=super::super::MOST_KEPT {
            let (hero, panels) = cover(PAGE, moments);
            assert_eq!(panels.len(), moments);
            assert!(
                hero.bounds().w >= PAGE.w * 0.3,
                "{moments} moments leave no room for the hero"
            );
            for panel in &panels {
                let area = panel.bounds();
                assert!(
                    area.h > 60.0
                        && area.x >= PAGE.x - 0.1
                        && area.x + area.w <= PAGE.x + PAGE.w + 0.1
                );
                assert!(area.y >= PAGE.y - 0.1 && area.y + area.h <= PAGE.y + PAGE.h + 0.1);
                assert!(
                    area.x + area.w <= hero.bounds().x
                        || area.x >= hero.bounds().x + hero.bounds().w
                );
            }
        }
    }
}

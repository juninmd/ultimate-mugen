use super::direction::{Beat, Effect, Shot};
use crate::comic::{hash, INK};
use crate::gfx::*;
use crate::ui::{Ui, VH, VW};
use std::cell::RefCell;

const SLASH_SECS: f32 = 0.42;
const SHATTER_SECS: f32 = 0.75;
const SLANT: f32 = 230.0;
const COLUMNS: usize = 4;
const ROWS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Cut {
    Fade,
    Slash(f32),
    Shatter(f32),
    Done,
}

#[derive(Clone)]
pub(super) struct Frame {
    pub shot: Shot,
    pub beat: Beat,
    pub t: f32,
}

#[derive(Default)]
struct Reel {
    now: Option<Frame>,
    before: Option<Frame>,
}

thread_local! {
    static REEL: RefCell<Reel> = RefCell::default();
}

fn follows(old: &Beat, new: &Beat) -> bool {
    old.kind == new.kind && old.page + 1 == new.page
}

pub(super) fn record(shot: &Shot, beat: &Beat, t: f32) -> Option<Frame> {
    REEL.with(|reel| {
        let mut reel = reel.borrow_mut();
        let same = reel.now.as_ref().is_some_and(|frame| {
            (frame.beat.kind, frame.beat.page) == (beat.kind, beat.page) && frame.t <= t
        });
        if same {
            if let Some(now) = reel.now.as_mut() {
                now.t = t;
            }
        } else {
            let last = reel.now.replace(Frame {
                shot: shot.clone(),
                beat: beat.clone(),
                t,
            });
            reel.before = last.filter(|last| follows(&last.beat, beat));
        }
        if t > SHATTER_SECS {
            reel.before = None;
        }
        reel.before.clone()
    })
}

pub(super) fn cut(shot: &Shot, joined: bool, t: f32) -> Cut {
    if !joined {
        return Cut::Fade;
    }
    let breaks = shot.effect == Effect::Shards || shot.effect == Effect::Awaken && shot.titled;
    let (secs, cut): (f32, fn(f32) -> Cut) = if breaks {
        (SHATTER_SECS, Cut::Shatter)
    } else {
        (SLASH_SECS, Cut::Slash)
    };
    if t >= secs {
        Cut::Done
    } else {
        cut(t / secs)
    }
}

pub(super) fn slash(ui: &Ui, k: f32, back: bool) -> [Vec2; 4] {
    let lead = (1.0 - (1.0 - k).powi(3)) * (VW + SLANT * 2.0) - SLANT;
    let corners = [
        (lead + SLANT * 0.5, 0.0),
        (lead - SLANT * 0.5, VH),
        (-SLANT * 2.0, VH),
        (-SLANT * 2.0, 0.0),
    ];
    corners.map(|(x, y)| vec2(ui.x(if back { VW - x } else { x }), ui.y(y)))
}

pub(super) fn slash_edge(ui: &Ui, shape: &[Vec2; 4], accent: Color) {
    let [top, bottom, ..] = *shape;
    for (width, color) in [(30.0, INK), (13.0, accent), (4.0, WHITE)] {
        draw_line(top.x, top.y, bottom.x, bottom.y, width * ui.s, color);
    }
}

fn joint(column: usize, row: usize) -> (f32, f32) {
    let seed = (column * 7 + row * 13) as f32;
    let inner = |at: usize, last: usize| if at == 0 || at == last { 0.0 } else { 1.0 };
    let dx = (hash(seed) - 0.5) * 190.0 * inner(column, COLUMNS);
    let dy = (hash(seed + 3.0) - 0.5) * 130.0 * inner(row, ROWS);
    (
        column as f32 * VW / COLUMNS as f32 + dx,
        row as f32 * VH / ROWS as f32 + dy,
    )
}

pub(super) struct Shard {
    pub corners: [(f32, f32); 3],
    pub shift: (f32, f32),
}

pub(super) fn shards(k: f32) -> Vec<Shard> {
    let mut pieces = Vec::with_capacity(COLUMNS * ROWS * 2);
    for column in 0..COLUMNS {
        for row in 0..ROWS {
            let [a, b, c, d] = [
                joint(column, row),
                joint(column + 1, row),
                joint(column + 1, row + 1),
                joint(column, row + 1),
            ];
            let halves = if (column + row) % 2 == 0 {
                [[a, b, c], [a, c, d]]
            } else {
                [[a, b, d], [b, c, d]]
            };
            for (half, corners) in halves.into_iter().enumerate() {
                let seed = (column * 5 + row * 11 + half * 17) as f32;
                let middle = corners
                    .iter()
                    .fold((0.0, 0.0), |sum, p| (sum.0 + p.0 / 3.0, sum.1 + p.1 / 3.0));
                let away = ((middle.0 - VW / 2.0) / VW, (middle.1 - VH / 2.0) / VH);
                let speed = 500.0 + 700.0 * hash(seed);
                let held = (k * 1.25 - 0.25).max(0.0);
                let shift = (
                    away.0 * speed * held * 1.7,
                    away.1 * speed * held + 980.0 * held * held,
                );
                let shrink = 1.0 - 0.45 * held;
                let corners = corners.map(|p| {
                    (
                        middle.0 + (p.0 - middle.0) * shrink,
                        middle.1 + (p.1 - middle.1) * shrink,
                    )
                });
                pieces.push(Shard { corners, shift });
            }
        }
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(corners: &[(f32, f32); 3]) -> f32 {
        let [a, b, c] = corners;
        ((b.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (b.1 - a.1)).abs() / 2.0
    }

    #[test]
    fn the_broken_glass_starts_as_the_whole_picture() {
        let covered: f32 = shards(0.0).iter().map(|shard| area(&shard.corners)).sum();
        assert!((covered - VW * VH).abs() < 1.0, "{covered}");
        assert!(shards(0.0).iter().all(|shard| shard.shift == (0.0, 0.0)));
    }

    #[test]
    fn only_the_next_page_of_the_same_scene_is_joined_by_a_cut() {
        let beat = |kind, page| Beat {
            kind,
            page,
            pages: 6,
            who: 0,
            turn: 0,
            ally: false,
            form: 1,
        };
        assert!(follows(&beat(3, 1), &beat(3, 2)));
        assert!(!follows(&beat(3, 1), &beat(4, 2)));
        assert!(!follows(&beat(3, 4), &beat(3, 0)));
    }
}

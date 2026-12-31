use super::art::{get, Piece};
use super::{PEARL, SAKURA};
use crate::boss_arena::glow::{additive, faded, wave};
use crate::boss_arena::view::{stamp, View};
use crate::gfx::*;
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Match, Tree, TREE_REST};

const SIZE: Vec2 = Vec2::new(142.0, 162.0);
const FEET: f32 = 9.0;
const CROWN: f32 = 112.0;
const SHAKE: f32 = 26.0;

pub(super) fn draw(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    for (k, tree) in ordeal.bloom.trees().iter().enumerate() {
        let half = 130.0 * view.scale;
        let x = view.x(tree.x);
        if view.shows(x - half, x + half) {
            stands(view, x, tree, wave(m, 0.07, k as f32 * 2.0));
        }
    }
}

fn stands(view: &View, x: f32, tree: &Tree, beat: f32) {
    let s = view.scale;
    let ready = tree.rest == 0;
    let since = (TREE_REST - tree.rest) as f32;
    let sway = if !ready && since < SHAKE {
        (since * 1.3).sin() * 3.0 * (1.0 - since / SHAKE)
    } else {
        0.0
    };
    let piece = if ready { Piece::Tree } else { Piece::TreeBare };
    if let Some(texture) = get(piece) {
        let scale = SIZE.y * s / Texture2D::height(&get(Piece::Tree).unwrap_or(texture.clone()));
        let (w, h) = (texture.width() * scale, texture.height() * scale);
        let left = x - w / 2.0 + sway * s;
        stamp(&texture, left, view.y(FEET) - h, w, h, None, false, WHITE);
    }
    let crown = view.y(FEET - CROWN);
    additive(|| {
        if ready {
            glow(
                x,
                crown,
                (88.0 + 8.0 * beat) * s,
                faded(SAKURA, 0.08 + 0.08 * beat),
            );
            glow(x, view.y(4.0), 62.0 * s, faded(PEARL, 0.06));
        } else {
            let back = since / TREE_REST as f32;
            glow(x, crown, 60.0 * s, faded(SAKURA, 0.22 * back * back));
        }
    });
}

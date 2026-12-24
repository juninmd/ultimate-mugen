pub(crate) mod art;
mod scenery;
mod sparks;

use crate::boss_arena::view::View;
use crate::boss_arena::{dress, floor, glow, preview_of, sky, slab};
use crate::gfx::*;
use crate::render::Gfx;
use crate::session::Session;
use crate::stages::StageKind;
use crate::ui::{hex, Ui};
use art::{get, Piece};
use ume_engine::matchs::Match;

const MAP_NAME: &str = "Reino do Vazio";
const ABYSS: Color = Color::new(0.016, 0.014, 0.05, 1.0);
pub(crate) const ENERGY: Color = Color::new(0.42, 0.92, 1.0, 1.0);

pub(crate) fn draw(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    let view = View::new(g, m, shx, shy);
    sky(&view, m.arena_half, get(Piece::Sky), hex("#1a1440"));
    sparks::distant_clashes(&view, m);
    scenery::orbs(&view, m);
    scenery::stands(&view, m);
    scenery::pillar(&view, m);
    scenery::rubble(&view);
    floor(
        &view,
        m.arena_half,
        get(Piece::Floor),
        get(Piece::FloorEdge),
        ABYSS,
    );
    scenery::rocks(&view, m);
    slabs(&view, m);
    glow::embers(&view, m, ENERGY);
    crate::power_arena_elixir::draw(g, m, shx, shy);
}

fn slabs(view: &View, m: &Match) {
    let layout = m.arena_layout();
    let period = layout.half_period * 2.0;
    let texture = get(Piece::Slab);
    let reach = m.view_w / 2.0 + layout.half_period;
    let first = ((m.camera.x - reach) / period).ceil() as i32;
    let last = ((m.camera.x + reach) / period).floor() as i32;
    for tile in first..=last {
        let shift = tile as f32 * period;
        for &(left, right, top) in layout.platforms {
            let (left, right) = (left + shift, right + shift);
            if left > -m.arena_half && right < m.arena_half {
                sparks::lift(view, m, (left, right, top));
                slab(view, &(left, right, top), texture.as_ref());
            }
        }
    }
}

pub(crate) fn take_over(sess: &mut Session) {
    dress(sess, MAP_NAME, StageKind::Spirit);
}

pub(crate) fn preview(ui: &Ui) -> bool {
    preview_of(ui, get(Piece::Sky))
}

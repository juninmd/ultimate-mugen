pub(crate) mod art;
mod guns;
pub(crate) mod perils;
mod scenery;

use crate::boss_arena::view::View;
use crate::boss_arena::{dress, floor, glow, sky};
use crate::caldera::skin;
use crate::gfx::*;
use crate::render::Gfx;
use crate::session::Session;
use crate::stages::StageKind;
use crate::storm_eye::globe;
use crate::ui::hex;
use crate::vfx::Weather;
use art::{get, Piece};
use ume_engine::matchs::Match;

const DEPTHS: Color = Color::new(0.012, 0.040, 0.060, 1.0);
pub(crate) const GHOST: Color = Color::new(0.30, 1.0, 0.76, 1.0);
pub(crate) const FOAM: Color = Color::new(0.86, 1.0, 0.95, 1.0);
pub(crate) const FLAME: Color = Color::new(1.0, 0.66, 0.24, 1.0);

pub(crate) fn draw(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    let view = View::new(g, m, shx, shy);
    sky(&view, m.arena_half, get(Piece::Sky), hex("#0a2a34"));
    scenery::gaze(&view, m);
    scenery::arms(&view, m);
    scenery::rigging(&view);
    floor(
        &view,
        m.arena_half,
        get(Piece::Floor),
        get(Piece::FloorEdge),
        DEPTHS,
    );
    guns::draw(&view, m);
    perils::warnings(&view, m);
    glow::embers(&view, m, GHOST);
}

pub(crate) fn front(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    let view = View::new(g, m, shx, shy);
    skin::draw(&view, m, GHOST, FOAM);
    perils::loose(&view, m);
    guns::shots(&view, m);
    globe::draw(&view, m, GHOST);
}

pub(crate) fn take_over(sess: &mut Session) {
    dress(
        sess,
        crate::stages::finale::GHOST_DECK.name,
        StageKind::Arena,
    );
    sess.vfx.weather = Weather::for_stage("");
}

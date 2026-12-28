pub(crate) mod art;
pub(crate) mod perils;
mod pillars;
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

const ABYSS: Color = Color::new(0.040, 0.014, 0.062, 1.0);
pub(crate) const CROWN: Color = Color::new(1.0, 0.74, 0.28, 1.0);
pub(crate) const STAR: Color = Color::new(1.0, 0.22, 0.34, 1.0);
pub(crate) const FLARE: Color = Color::new(1.0, 0.90, 0.84, 1.0);

pub(crate) fn draw(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    let view = View::new(g, m, shx, shy);
    sky(&view, m.arena_half, get(Piece::Sky), hex("#3a1450"));
    scenery::star(&view, m);
    scenery::debris(&view, m, scenery::FAR);
    scenery::ruins(&view, m);
    scenery::rush(&view, m);
    floor(
        &view,
        m.arena_half,
        get(Piece::Floor),
        get(Piece::FloorEdge),
        ABYSS,
    );
    pillars::draw(&view, m);
    perils::warnings(&view, m);
    glow::embers(&view, m, STAR);
}

pub(crate) fn front(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    let view = View::new(g, m, shx, shy);
    skin::draw(&view, m, CROWN, FLARE);
    pillars::shield(&view, m);
    perils::loose(&view, m);
    scenery::debris(&view, m, scenery::NEAR);
    globe::draw(&view, m, STAR);
}

pub(crate) fn take_over(sess: &mut Session) {
    dress(
        sess,
        crate::stages::finale::CROWN_FALL.name,
        StageKind::Arena,
    );
    sess.vfx.weather = Weather::for_stage("");
}

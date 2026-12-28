pub(crate) mod art;
pub(crate) mod perils;
mod scenery;
mod storm;
mod trees;
mod veil;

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

const ABYSS: Color = Color::new(0.020, 0.030, 0.070, 1.0);
pub(crate) const SAKURA: Color = Color::new(1.0, 0.56, 0.78, 1.0);
pub(crate) const PEARL: Color = Color::new(1.0, 0.90, 0.95, 1.0);
pub(crate) const INDIGO: Color = Color::new(0.46, 0.52, 1.0, 1.0);

pub(crate) fn draw(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    let view = View::new(g, m, shx, shy);
    sky(&view, m.arena_half, get(Piece::Sky), hex("#2a2858"));
    scenery::heart(&view, m);
    scenery::GROVE.draw(&view, get(Piece::Grove));
    floor(
        &view,
        m.arena_half,
        get(Piece::Floor),
        get(Piece::FloorEdge),
        ABYSS,
    );
    storm::shelter(&view, m);
    trees::draw(&view, m);
    perils::warnings(&view, m);
    glow::embers(&view, m, SAKURA);
}

pub(crate) fn front(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    let view = View::new(g, m, shx, shy);
    veil::draw(&view, m);
    skin::draw(&view, m, SAKURA, PEARL);
    perils::loose(&view, m);
    storm::rages(&view, m);
    globe::draw(&view, m, SAKURA);
}

pub(crate) fn take_over(sess: &mut Session) {
    dress(
        sess,
        crate::stages::finale::PETAL_EYE.name,
        StageKind::Arena,
    );
    sess.vfx.weather = Weather::for_stage("");
}

pub(crate) mod art;
mod bells;
mod duel;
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

const EARTH: Color = Color::new(0.050, 0.030, 0.026, 1.0);
pub(crate) const GOLD: Color = Color::new(1.0, 0.72, 0.30, 1.0);
pub(crate) const EMBER: Color = Color::new(1.0, 0.34, 0.14, 1.0);
pub(crate) const STEEL: Color = Color::new(0.66, 0.90, 1.0, 1.0);

pub(crate) fn draw(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    let view = View::new(g, m, shx, shy);
    sky(&view, m.arena_half, get(Piece::Sky), hex("#8a5a34"));
    scenery::low_sun(&view, m);
    scenery::FIELD.draw(&view, get(Piece::Field));
    floor(
        &view,
        m.arena_half,
        get(Piece::Floor),
        get(Piece::FloorEdge),
        EARTH,
    );
    duel::hush(&view, m);
    bells::draw(&view, m);
    perils::warnings(&view, m);
    glow::embers(&view, m, GOLD);
}

pub(crate) fn front(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    let view = View::new(g, m, shx, shy);
    skin::draw(&view, m, STEEL, GOLD);
    perils::loose(&view, m);
    duel::draw(&view, m);
    globe::draw(&view, m, GOLD);
}

pub(crate) fn take_over(sess: &mut Session) {
    dress(
        sess,
        crate::stages::finale::BELL_FIELD.name,
        StageKind::Arena,
    );
    sess.vfx.weather = Weather::for_stage("");
}

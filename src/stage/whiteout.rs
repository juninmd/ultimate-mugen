pub(crate) mod art;
mod body;
mod fires;
mod mantle;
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

const ABYSS: Color = Color::new(0.020, 0.050, 0.098, 1.0);
pub(crate) const ICE: Color = Color::new(0.50, 0.88, 1.0, 1.0);
pub(crate) const GLACIER: Color = Color::new(0.24, 0.50, 1.0, 1.0);
pub(crate) const FROST: Color = Color::new(0.90, 0.98, 1.0, 1.0);
pub(crate) const FIRE: Color = Color::new(1.0, 0.44, 0.12, 1.0);
pub(crate) const CORE: Color = Color::new(1.0, 0.88, 0.52, 1.0);

pub(crate) fn draw(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    let view = View::new(g, m, shx, shy);
    sky(&view, m.arena_half, get(Piece::Sky), hex("#12325a"));
    scenery::aurora(&view, m);
    scenery::snow(&view, m, scenery::FAR);
    scenery::RAMPART.draw(&view, get(Piece::Rampart));
    scenery::mist(&view, m);
    floor(
        &view,
        m.arena_half,
        get(Piece::Floor),
        get(Piece::FloorEdge),
        ABYSS,
    );
    fires::draw(&view, m);
    perils::warnings(&view, m);
    glow::embers(&view, m, ICE);
}

pub(crate) fn front(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    let view = View::new(g, m, shx, shy);
    skin::draw(&view, m, FIRE, CORE);
    mantle::draw(&view, m);
    body::draw(&view, m);
    perils::loose(&view, m);
    scenery::snow(&view, m, scenery::NEAR);
    globe::draw(&view, m, GLACIER);
}

pub(crate) fn take_over(sess: &mut Session) {
    dress(
        sess,
        crate::stages::finale::WHITE_COURT.name,
        StageKind::Arena,
    );
    sess.vfx.weather = Weather::for_stage("");
}

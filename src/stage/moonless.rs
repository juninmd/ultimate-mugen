pub(crate) mod art;
mod beams;
mod mirrors;
pub(crate) mod perils;
mod scenery;
mod shade;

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

const ABYSS: Color = Color::new(0.028, 0.018, 0.058, 1.0);
pub(crate) const MOON: Color = Color::new(0.80, 0.84, 1.0, 1.0);
pub(crate) const VIOLET: Color = Color::new(0.56, 0.34, 1.0, 1.0);
pub(crate) const BLOOD: Color = Color::new(1.0, 0.16, 0.26, 1.0);
pub(crate) const NIGHT: Color = Color::new(0.030, 0.012, 0.075, 1.0);

pub(crate) fn draw(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    let view = View::new(g, m, shx, shy);
    sky(&view, m.arena_half, get(Piece::Sky), hex("#1a0c30"));
    scenery::corona(&view, m);
    scenery::GROVE.draw(&view, get(Piece::Grove));
    floor(
        &view,
        m.arena_half,
        get(Piece::Floor),
        get(Piece::FloorEdge),
        ABYSS,
    );
    beams::darkness(&view, m);
    beams::shafts(&view, m);
    mirrors::draw(&view, m);
    perils::warnings(&view, m);
    glow::embers(&view, m, BLOOD);
}

pub(crate) fn front(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    let view = View::new(g, m, shx, shy);
    shade::draw(&view, m);
    skin::draw(&view, m, VIOLET, MOON);
    perils::loose(&view, m);
    beams::veil(&view, m);
    mirrors::glint(&view, m);
    globe::draw(&view, m, VIOLET);
}

pub(crate) fn take_over(sess: &mut Session) {
    dress(
        sess,
        crate::stages::finale::MOONLESS_SHRINE.name,
        StageKind::Arena,
    );
    sess.vfx.weather = Weather::for_stage("");
}

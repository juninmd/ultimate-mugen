pub(crate) mod art;
mod globe;
pub(crate) mod perils;
mod scenery;
mod strokes;

use crate::boss_arena::view::View;
use crate::boss_arena::{dress, floor, glow, sky};
use crate::gfx::*;
use crate::render::Gfx;
use crate::session::Session;
use crate::stages::StageKind;
use crate::ui::hex;
use crate::vfx::Weather;
use art::{get, Piece};
use ume_engine::matchs::Match;

const ABYSS: Color = Color::new(0.020, 0.045, 0.070, 1.0);
pub(crate) const WIND: Color = Color::new(0.56, 1.0, 0.92, 1.0);

pub(crate) fn draw(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    let view = View::new(g, m, shx, shy);
    sky(&view, m.arena_half, get(Piece::Sky), hex("#16302f"));
    scenery::far_lightning(&view, m);
    scenery::gates(&view, m);
    scenery::wreck(&view);
    scenery::rods(&view, m);
    floor(
        &view,
        m.arena_half,
        get(Piece::Floor),
        get(Piece::FloorEdge),
        ABYSS,
    );
    perils::warnings(&view, m);
    glow::embers(&view, m, WIND);
}

pub(crate) fn front(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    if m.storm.is_none() {
        return;
    }
    let view = View::new(g, m, shx, shy);
    perils::loose(&view, m);
    globe::draw(&view, m);
}

pub(crate) fn take_over(sess: &mut Session) {
    let name = crate::stages::finale::STORM_EYE.name;
    dress(sess, name, StageKind::Spirit);
    sess.vfx.weather = Weather::Wind;
    sess.m.objects = Default::default();
}

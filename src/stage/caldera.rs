pub(crate) mod art;
pub(crate) mod perils;
mod scenery;
pub(crate) mod skin;

use crate::boss_arena::view::View;
use crate::boss_arena::{dress, floor, glow, sky};
use crate::gfx::*;
use crate::render::Gfx;
use crate::session::Session;
use crate::stages::StageKind;
use crate::storm_eye::globe;
use crate::ui::hex;
use crate::vfx::Weather;
use art::{get, Piece};
use ume_engine::matchs::Match;

const ABYSS: Color = Color::new(0.060, 0.016, 0.022, 1.0);
pub(crate) const LAVA: Color = Color::new(1.0, 0.44, 0.10, 1.0);
pub(crate) const EMBER: Color = Color::new(1.0, 0.72, 0.28, 1.0);

pub(crate) fn draw(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    let view = View::new(g, m, shx, shy);
    sky(&view, m.arena_half, get(Piece::Sky), hex("#5a1c10"));
    scenery::heartbeat(&view, m);
    scenery::spires(&view);
    scenery::shackles(&view);
    floor(
        &view,
        m.arena_half,
        get(Piece::Floor),
        get(Piece::FloorEdge),
        ABYSS,
    );
    scenery::vents(&view, m);
    perils::warnings(&view, m);
    glow::embers(&view, m, LAVA);
}

pub(crate) fn front(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    let view = View::new(g, m, shx, shy);
    skin::draw(&view, m, LAVA, EMBER);
    perils::loose(&view, m);
    globe::draw(&view, m, LAVA);
}

pub(crate) fn take_over(sess: &mut Session) {
    dress(
        sess,
        crate::stages::finale::CALDERA.name,
        StageKind::Volcano,
    );
    sess.vfx.weather = Weather::for_stage("");
}

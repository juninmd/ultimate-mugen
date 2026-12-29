pub(crate) mod art;
mod chandeliers;
pub(crate) mod perils;
mod scenery;
mod throne;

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

const CELLAR: Color = Color::new(0.026, 0.022, 0.036, 1.0);
pub(crate) const FLAME: Color = Color::new(1.0, 0.62, 0.24, 1.0);
pub(crate) const BLOOD: Color = Color::new(1.0, 0.20, 0.26, 1.0);

pub(crate) fn draw(g: &mut Gfx, m: &Match, shx: f32, shy: f32) {
    let view = View::new(g, m, shx, shy);
    sky(&view, m.arena_half, get(Piece::Sky), hex("#241c30"));
    scenery::star(&view, m);
    throne::draw(g, &view, m, [shx, shy]);
    scenery::ARCADE.draw(&view, get(Piece::Arcade));
    scenery::torches(&view, m);
    floor(
        &view,
        m.arena_half,
        get(Piece::Floor),
        get(Piece::FloorEdge),
        CELLAR,
    );
    chandeliers::draw(&view, m);
    perils::warnings(&view, m);
    glow::embers(&view, m, FLAME);
}

pub(crate) fn front(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    let view = View::new(g, m, shx, shy);
    chandeliers::falling(&view, m);
    perils::loose(&view, m);
}

pub(crate) fn take_over(sess: &mut Session) {
    dress(
        sess,
        crate::stages::finale::IRON_COURT.name,
        StageKind::Arena,
    );
    sess.vfx.weather = Weather::for_stage("");
}

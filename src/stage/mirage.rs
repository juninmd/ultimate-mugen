pub(crate) mod art;
mod images;
mod lanterns;
pub(crate) mod perils;
pub(crate) mod petal;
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
use ume_engine::fighter::Fighter;
use ume_engine::matchs::{Match, Rite};

const ABYSS: Color = Color::new(0.020, 0.052, 0.080, 1.0);
const GLOSS: (f32, f32) = (0.80, 1.5);
pub(crate) const ROSE: Color = Color::new(1.0, 0.42, 0.62, 1.0);
pub(crate) const BLUSH: Color = Color::new(1.0, 0.84, 0.88, 1.0);
pub(crate) const AQUA: Color = Color::new(0.42, 0.94, 0.96, 1.0);
pub(crate) const LAMP: Color = Color::new(1.0, 0.68, 0.34, 1.0);

pub(crate) fn draw(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    let view = View::new(g, m, shx, shy);
    sky(&view, m.arena_half, get(Piece::Sky), hex("#7a4a78"));
    scenery::dawn(&view, m);
    scenery::GARDEN.draw(&view, get(Piece::Garden));
    floor(
        &view,
        m.arena_half,
        get(Piece::Floor),
        get(Piece::FloorEdge),
        ABYSS,
    );
    scenery::ripples(&view, m);
    lanterns::draw(&view, m);
    perils::warnings(&view, m);
    glow::embers(&view, m, BLUSH);
}

pub(crate) fn front(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    let view = View::new(g, m, shx, shy);
    images::draw(&view, m);
    skin::draw(&view, m, ROSE, BLUSH);
    perils::loose(&view, m);
    scenery::blossoms(&view, m);
    globe::draw(&view, m, ROSE);
}

pub(crate) fn take_over(sess: &mut Session) {
    dress(
        sess,
        crate::stages::finale::MIRROR_GARDEN.name,
        StageKind::Arena,
    );
    sess.vfx.weather = Weather::for_stage("");
}

fn hidden(m: &Match) -> Option<u32> {
    m.ordeal
        .as_ref()
        .filter(|ordeal| ordeal.rite == Rite::Mirage && ordeal.crack == 0)
        .map(|ordeal| ordeal.id)
}

pub(crate) fn masks(m: &Match, f: &Fighter) -> bool {
    hidden(m) == Some(f.id)
}

pub(crate) fn gloss(m: &Match) -> Option<(f32, f32)> {
    m.ordeal
        .as_ref()
        .filter(|ordeal| ordeal.rite == Rite::Mirage)
        .map(|_| GLOSS)
}

pub(crate) fn gaps<'a>(m: &'a Match, f: &Fighter) -> impl Iterator<Item = f32> + 'a {
    let id = f.id;
    m.ordeal
        .iter()
        .filter(move |ordeal| ordeal.id == id)
        .flat_map(|ordeal| ordeal.mirage.gaps())
}

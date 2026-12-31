pub(crate) mod art;
mod floor;
pub(crate) mod glow;
mod slabs;
pub(crate) mod view;

pub(crate) use floor::floor;
pub(crate) use slabs::slab;

use crate::gfx::*;
use crate::render::Gfx;
use crate::session::Session;
use crate::stagefx::StageReact;
use crate::stages::StageKind;
use crate::ui::{hex, Ui, VH, VW};
use crate::vfx::Weather;
use art::{get, Piece};
use slabs::chains;
use ume_engine::matchs::Match;
use view::{stamp, View, COLOSSI, RUINS};

const SKY_CROP: f32 = 0.92;
const SKY_LIFT: f32 = 0.0009;
const MAP_NAME: &str = "Santuário do Eclipse";
const PREVIEW_TONE: Color = Color::new(0.42, 0.38, 0.46, 1.0);
const ABYSS: Color = Color::new(0.03, 0.017, 0.035, 1.0);

pub(crate) fn draw(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    let view = View::new(g, m, shx, shy);
    sky(&view, m.arena_half, get(Piece::Sky), hex("#2a1030"));
    glow::eclipse(&view, m);
    COLOSSI.draw(&view, get(Piece::Colossi));
    glow::eyes(&view, m);
    RUINS.draw(&view, get(Piece::Ruins));
    glow::braziers(&view, m);
    floor(
        &view,
        m.arena_half,
        get(Piece::Floor),
        get(Piece::FloorEdge),
        ABYSS,
    );
    let texture = get(Piece::Slab);
    let platforms = m.arena_layout().platforms;
    platforms
        .iter()
        .for_each(|platform| chains(&view, platform));
    platforms
        .iter()
        .for_each(|platform| slab(&view, platform, texture.as_ref()));
    glow::embers(&view, m, glow::FIRE);
    crate::power_arena_elixir::draw(g, m, shx, shy);
}

pub(crate) fn take_over(sess: &mut Session) {
    dress(sess, MAP_NAME, StageKind::Volcano);
}

pub(crate) fn dress(sess: &mut Session, name: &str, kind: StageKind) {
    sess.stage.info.name = name.into();
    sess.stage.kind = kind;
    sess.r.fx = StageReact::new(StageKind::Custom);
    sess.vfx.weather = Weather::for_stage(name);
}

pub(crate) fn preview(ui: &Ui) -> bool {
    preview_of(ui, get(Piece::Sky))
}

pub(crate) fn preview_of(ui: &Ui, texture: Option<Texture2D>) -> bool {
    let Some(texture) = texture else {
        return false;
    };
    clear_background(BLACK);
    stamp(
        &texture,
        ui.x(0.0),
        ui.y(0.0),
        VW * ui.s,
        VH * ui.s,
        None,
        false,
        PREVIEW_TONE,
    );
    true
}

pub(crate) fn sky_window(view: &View, half: f32) -> Rect {
    let slack = 1.0 - SKY_CROP;
    let across = (0.5 + 0.5 * view.camera_x / half).clamp(0.0, 1.0);
    let climbed = ((view.ground - view.rest) / view.scale).max(0.0);
    Rect::new(
        slack * across,
        (slack - climbed * SKY_LIFT).clamp(0.0, slack),
        SKY_CROP,
        SKY_CROP,
    )
}

pub(crate) fn sky(view: &View, half: f32, texture: Option<Texture2D>, plain: Color) {
    let Some(texture) = texture else {
        draw_rectangle(view.left, view.top, view.width, view.height, plain);
        return;
    };
    let source = sky_window(view, half);
    let (w, h) = (texture.width(), texture.height());
    stamp(
        &texture,
        view.left,
        view.top,
        view.width,
        view.height,
        Some(Rect::new(
            source.x * w,
            source.y * h,
            source.w * w,
            source.h * h,
        )),
        false,
        WHITE,
    );
}

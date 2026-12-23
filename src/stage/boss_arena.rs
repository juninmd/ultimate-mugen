pub(crate) mod art;
mod glow;
mod slabs;
mod view;

use crate::gfx::*;
use crate::power_arena::draw_platform;
use crate::render::Gfx;
use crate::session::Session;
use crate::stagefx::StageReact;
use crate::stages::StageKind;
use crate::ui::{hex, Ui, VH, VW};
use crate::vfx::Weather;
use art::{get, Piece};
use slabs::{chains, slab};
use ume_engine::matchs::Match;
use view::{stamp, View, COLOSSI, RUINS, TEXELS};

const FLOOR_LIP: f32 = 14.0;
const FLOOR_TILE: f32 = 554.0;
const FLOOR_DEEP: f32 = 128.0;
const EDGE_WIDTH: f32 = 140.0;
const EDGE_SOLID: f32 = 110.0;
const SKY_CROP: f32 = 0.92;
const SKY_LIFT: f32 = 0.0009;
const MAP_NAME: &str = "Santuário do Eclipse";
const PREVIEW_TONE: Color = Color::new(0.42, 0.38, 0.46, 1.0);
const ABYSS: Color = Color::new(0.03, 0.017, 0.035, 1.0);

pub(crate) fn draw(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    let view = View::new(g, m, shx, shy);
    sky(&view, m);
    glow::eclipse(&view, m);
    COLOSSI.draw(&view);
    glow::eyes(&view, m);
    RUINS.draw(&view);
    glow::braziers(&view, m);
    floor(&view, m.arena_half);
    let platforms = m.arena_layout().platforms;
    platforms
        .iter()
        .for_each(|platform| chains(&view, platform));
    platforms.iter().for_each(|platform| slab(&view, platform));
    glow::embers(&view, m);
    crate::power_arena_elixir::draw(g, m, shx, shy);
}

pub(crate) fn take_over(sess: &mut Session) {
    sess.stage.info.name = MAP_NAME.into();
    sess.stage.kind = StageKind::Volcano;
    sess.r.fx = StageReact::new(StageKind::Custom);
    sess.vfx.weather = Weather::for_stage(MAP_NAME);
}

pub(crate) fn preview(ui: &Ui) -> bool {
    let Some(texture) = get(Piece::Sky) else {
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

fn sky(view: &View, m: &Match) {
    let Some(texture) = get(Piece::Sky) else {
        draw_rectangle(view.left, view.top, view.width, view.height, hex("#2a1030"));
        return;
    };
    let source = sky_window(view, m.arena_half);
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

fn floor(view: &View, half: f32) {
    let (start, end) = (EDGE_SOLID - half, half - EDGE_SOLID);
    let top = view.y(-FLOOR_LIP);
    let under = view.y(FLOOR_DEEP - FLOOR_LIP);
    let (Some(tile), Some(edge)) = (get(Piece::Floor), get(Piece::FloorEdge)) else {
        draw_platform(
            None,
            view.x(-half),
            view.ground,
            half * 2.0 * view.scale,
            FLOOR_DEEP * view.scale,
        );
        return;
    };
    let deep = FLOOR_DEEP * view.scale;
    let mut left = start;
    while left < end {
        let width = FLOOR_TILE.min(end - left);
        if view.shows(view.x(left), view.x(left + width)) {
            let source = Rect::new(0.0, 0.0, width * TEXELS, FLOOR_DEEP * TEXELS);
            stamp(
                &tile,
                view.x(left),
                top,
                width * view.scale,
                deep,
                Some(source),
                false,
                WHITE,
            );
        }
        left += width;
    }
    for (x, flip) in [(end, false), (start - EDGE_WIDTH, true)] {
        if view.shows(view.x(x), view.x(x + EDGE_WIDTH)) {
            stamp(
                &edge,
                view.x(x),
                top,
                EDGE_WIDTH * view.scale,
                deep,
                None,
                flip,
                WHITE,
            );
        }
    }
    let bottom = view.top + view.height;
    if under < bottom {
        draw_rectangle(
            view.x(start),
            under,
            (end - start) * view.scale,
            bottom - under,
            ABYSS,
        );
    }
}

use super::art::{get, Piece};
use crate::gfx::*;
use crate::render::Gfx;
use ume_engine::matchs::Match;

const BASE_W: f32 = 426.0;
const FLOOR_REST: f32 = 34.0;
pub(super) const TEXELS: f32 = 2.0;

pub(crate) struct Backdrop {
    piece: Piece,
    height: f32,
    zoom_share: f32,
    drift: f32,
    lift: f32,
    sink: f32,
}

pub(crate) const COLOSSI: Backdrop = Backdrop {
    piece: Piece::Colossi,
    height: 205.0,
    zoom_share: 0.35,
    drift: 0.26,
    lift: 0.55,
    sink: 4.0,
};
pub(crate) const RUINS: Backdrop = Backdrop {
    piece: Piece::Ruins,
    height: 215.0,
    zoom_share: 0.72,
    drift: 0.62,
    lift: 1.0,
    sink: -8.0,
};

pub(crate) struct View {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    pub scale: f32,
    pub ground: f32,
    pub rest: f32,
    middle: f32,
    zoom: f32,
    pub camera_x: f32,
}

impl View {
    pub fn new(g: &Gfx, m: &Match, shx: f32, shy: f32) -> Self {
        let scale = g.view_scale;
        View {
            left: g.ox,
            top: g.oy,
            width: m.view_w * scale,
            height: m.view_h * scale,
            scale,
            ground: g.oy + (m.stage.zoffset - m.camera.y + shy) * scale,
            rest: g.oy + (m.view_h - FLOOR_REST) * scale,
            middle: g.ox + (m.view_w / 2.0 + shx) * scale,
            zoom: m.view_w / BASE_W,
            camera_x: m.camera.x,
        }
    }

    pub fn x(&self, world: f32) -> f32 {
        self.middle + (world - self.camera_x) * self.scale
    }

    pub fn y(&self, world: f32) -> f32 {
        self.ground + world * self.scale
    }

    pub fn shows(&self, left: f32, right: f32) -> bool {
        right >= self.left && left <= self.left + self.width
    }
}

impl Backdrop {
    pub(crate) fn each_tile(
        &self,
        view: &View,
        aspect: f32,
        mut visit: impl FnMut(f32, f32, f32, f32),
    ) {
        let scale = view.scale * view.zoom / (1.0 + (view.zoom - 1.0) * self.zoom_share);
        let (width, height) = (self.height * aspect * scale, self.height * scale);
        let bottom = view.rest + (view.ground - view.rest) * self.lift + self.sink * scale;
        let origin = view.middle - width / 2.0 - view.camera_x * self.drift * scale;
        let mut left = view.left + (origin - view.left).rem_euclid(width) - width;
        while left < view.left + view.width {
            visit(left, bottom - height, width, height);
            left += width;
        }
    }

    pub(super) fn draw(&self, view: &View) {
        let Some(texture) = get(self.piece) else {
            return;
        };
        self.each_tile(view, texture.width() / texture.height(), |x, y, w, h| {
            if view.shows(x, x + w) {
                stamp(&texture, x, y, w, h, None, false, WHITE);
            }
        });
    }
}

pub(super) fn stamp(
    texture: &Texture2D,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    source: Option<Rect>,
    flip_x: bool,
    tone: Color,
) {
    draw_texture_ex(
        texture,
        x,
        y,
        tone,
        DrawTextureParams {
            dest_size: Some(vec2(w, h)),
            source,
            flip_x,
            linear: true,
            ..Default::default()
        },
    );
}

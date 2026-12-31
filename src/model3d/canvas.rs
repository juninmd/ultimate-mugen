use super::bindings::Binding;
use crate::gfx::*;
use std::cell::RefCell;
use std::collections::HashMap;
use ume_model3d::{Facing, Raster, Triangle, View};

const EDGE: usize = 448;
const CLOSE_EDGE: usize = 640;
const CLOSE_SLOT: usize = 1000;
const FEET: f32 = 0.84;
const FILL: f32 = 0.5;
const CLOSE_COVER: f32 = 1.15;

struct Canvas {
    edge: usize,
    raster: Raster,
    samples: usize,
    pixels: Vec<u8>,
    texture: Option<Texture2D>,
    shown: Vec<Triangle>,
}

impl Canvas {
    fn picture(&mut self, b: &mut Binding) -> Texture2D {
        if let Some(texture) = self
            .texture
            .as_ref()
            .filter(|t| t.is_resident() && self.shown == b.triangles)
        {
            return texture.clone();
        }
        self.raster.draw(&b.triangles, &b.model.images);
        self.raster.resolve(&mut self.pixels);
        let Some(texture) = self.texture.clone() else {
            let edge = self.edge as u16;
            return self
                .texture
                .insert(Texture2D::from_rgba8(edge, edge, &self.pixels))
                .clone();
        };
        texture.rewrite(&self.pixels);
        self.shown.clear();
        if texture.is_resident() {
            std::mem::swap(&mut self.shown, &mut b.triangles);
        }
        texture
    }
}

pub(super) struct Placement {
    pub facing: Facing,
    pub screen_scale: f32,
    pub feet: [f32; 2],
    pub samples: usize,
    pub yaw: f32,
    pub pitch: f32,
    pub lens: f32,
    pub aim: f32,
}

thread_local! {
    static CANVASES: RefCell<HashMap<(String, bool, usize), Canvas>> = RefCell::new(HashMap::new());
}

pub(super) struct Drawn {
    pub texture: Texture2D,
    pub corner: [f32; 2],
    pub size: f32,
    view: View,
    ratio: f32,
}

impl Drawn {
    pub fn screen(&self, p: [f32; 3]) -> [f32; 2] {
        let [x, y] = self.view.point(p);
        [
            self.corner[0] + x * self.ratio,
            self.corner[1] + y * self.ratio,
        ]
    }

    pub fn draw(&self, offset: [f32; 2], tint: Color) {
        draw_texture_ex(
            &self.texture,
            self.corner[0] + offset[0],
            self.corner[1] + offset[1],
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(self.size, self.size)),
                ..Default::default()
            },
        );
    }
}

fn close_scale(screen_scale: f32, screen_height: f32) -> f32 {
    let reach = CLOSE_COVER * screen_height;
    screen_scale * (CLOSE_EDGE as f32 / reach.max(1.0)).min(1.0)
}

pub(super) fn present(b: &mut Binding, key: (&str, bool, usize), at: Placement) -> Drawn {
    let close = at.aim > 0.0;
    let edge = if close { CLOSE_EDGE } else { EDGE };
    let render_scale = if close {
        close_scale(at.screen_scale, screen_height())
    } else {
        at.screen_scale.min(EDGE as f32 * FILL / b.height)
    };
    let mut camera = b.camera;
    camera.pixels_per_unit *= render_scale;
    camera.yaw_offset += at.yaw;
    camera.pitch = at.pitch;
    camera.lens = at.lens;
    let origin = if close {
        [
            edge as f32 / 2.0,
            edge as f32 / 2.0 + at.aim * b.height * render_scale,
        ]
    } else {
        [edge as f32 / 2.0, edge as f32 * FEET]
    };
    b.model
        .project(&b.posed, &camera, at.facing, origin, &mut b.triangles);
    let slot = key.2 + if close { CLOSE_SLOT } else { 0 };
    CANVASES.with(|cache| {
        let mut cache = cache.borrow_mut();
        let samples = if crate::lite::scale() < 1.0 {
            1
        } else {
            at.samples
        };
        let canvas = cache
            .entry((key.0.to_string(), key.1, slot))
            .or_insert_with(|| Canvas {
                edge,
                raster: Raster::new(edge, edge, samples),
                samples,
                pixels: vec![0; edge * edge * 4],
                texture: None,
                shown: Vec::new(),
            });
        if canvas.samples != samples {
            canvas.raster = Raster::new(edge, edge, samples);
            canvas.samples = samples;
            canvas.pixels.fill(0);
            canvas.shown.clear();
        }
        let texture = canvas.picture(b);
        let dest = canvas.edge as f32 * at.screen_scale / render_scale;
        let ratio = dest / canvas.edge as f32;
        Drawn {
            texture,
            corner: [
                at.feet[0] - origin[0] * ratio,
                at.feet[1] - origin[1] * ratio,
            ],
            size: dest,
            view: View::new(camera, at.facing, origin),
            ratio,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_close_up_covers_the_whole_screen_height_so_the_body_is_never_cut_in_view() {
        for height in [360.0, 720.0, 1080.0, 2160.0] {
            let screen_scale = 5.0;
            let drawn = CLOSE_EDGE as f32 * screen_scale / close_scale(screen_scale, height);
            assert!(drawn >= height * 1.1, "{drawn}px for a {height}px screen");
        }
        assert_eq!(
            close_scale(3.0, 360.0),
            3.0,
            "small screens keep one texel per pixel"
        );
    }
}

use super::*;
use crate::stages::floor_scroll::{bands, copies, row_span, RowFrame};

pub(super) struct FloorView {
    pub rect: (f32, f32, f32, f32),
    pub floor: f32,
    pub cam_px: f32,
    pub reach_px: f32,
    pub clip: (f32, f32),
}

impl Gfx {
    pub(super) fn draw_floor_scroll(
        &mut self,
        image: &Arc<ImageData>,
        frames: &[Arc<ImageData>],
        time: usize,
        view: &FloorView,
    ) {
        if view.floor <= 0.0 {
            return;
        }
        let (idx_a, idx_b, mix) = crate::stages::looping::loop_sample(time, frames.len());
        self.draw_floor_layer(frames.get(idx_a).unwrap_or(image), view, 1.0);
        if mix > 0.01 && idx_a != idx_b {
            if let Some(next) = frames.get(idx_b) {
                self.draw_floor_layer(next, view, mix);
            }
        }
    }

    fn draw_floor_layer(&mut self, image: &Arc<ImageData>, view: &FloorView, alpha: f32) {
        if image.w > 2048 || image.h == 0 {
            return;
        }
        let texture = self.texture(image, true);
        let (bx, by, bw, bh) = view.rect;
        let frame = RowFrame {
            center: bx + bw * 0.5,
            base_w: bw,
            clip: view.clip,
            reach: view.reach_px,
            cam: view.cam_px,
        };
        let rows = if crate::vfx::quality::level() == 0 {
            4
        } else {
            2
        };
        let tint = Color::new(1.0, 1.0, 1.0, alpha.clamp(0.0, 1.0));
        let src_h = image.h as f32;
        for band in bands(view.floor, image.h, rows) {
            let y = by + band.v0 * bh;
            let h = (band.v1 - band.v0) * bh;
            let source = Rect::new(
                0.0,
                band.v0 * src_h,
                image.w as f32,
                (band.v1 - band.v0) * src_h,
            );
            let (left, width) = row_span(band.delta, &frame);
            for (x, flip_x) in copies(left, width, view.clip) {
                draw_texture_ex(
                    &texture,
                    x,
                    y,
                    tint,
                    DrawTextureParams {
                        dest_size: Some(vec2(width, h)),
                        source: Some(source),
                        flip_x,
                        ..Default::default()
                    },
                );
            }
        }
    }
}

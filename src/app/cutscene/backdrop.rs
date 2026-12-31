use super::direction::View;
use super::fate::{ANSWER, PROVOKED, RESPECTED, SEIZED, SILENT, SPARED, VERDICT};
use super::App;
use crate::gfx::*;
use crate::ui::{VH, VW};
use std::sync::Arc;
use ume_engine::chardef::ImageData;

const RIVAL_SCENE: u8 = 10;

fn cut(view: &View, (w, h): (f32, f32)) -> (Rect, f32) {
    let tall = (w * VH / VW).min(h);
    let k = tall / VH;
    let (left, top) = ((w - VW * k) / 2.0, h - tall);
    let (x, y) = (view.x - VW / 2.0 / view.zoom, view.y - VH / 2.0 / view.zoom);
    let shown = (VH / view.zoom).min(VH - y);
    (
        Rect::new(left + x * k, top + y * k, VW * k / view.zoom, shown * k),
        shown * view.zoom,
    )
}

impl App {
    pub(crate) fn leaves_the_ground(&mut self) {
        let here = self.sel.2;
        if let Some(run) = self.arcade.as_mut() {
            run.fate.ground = Some(here);
        }
    }

    fn scene_stage(&self, kind: u8) -> Option<usize> {
        match kind {
            VERDICT | SPARED | SEIZED => self.arcade.as_ref()?.fate.ground,
            RIVAL_SCENE | ANSWER | PROVOKED | RESPECTED | SILENT => Some(self.sel.2),
            _ => None,
        }
    }

    pub(super) fn scene_ground(&self, kind: u8) -> Option<Arc<ImageData>> {
        let id = &self.reg.stages.get(self.scene_stage(kind)?)?.id;
        let scene = id.strip_prefix("native:").unwrap_or(id);
        crate::stages::scenery::want(scene);
        crate::stages::scenery::still(scene).or_else(|| crate::stages::illustration_preview(scene))
    }

    pub(super) fn draw_ground(&mut self, image: &Arc<ImageData>, view: &View) {
        let (source, tall) = cut(view, (image.w as f32, image.h as f32));
        let texture = self.g.texture(image, true);
        let params = DrawTextureParams {
            source: Some(source),
            dest_size: Some(vec2(VW * self.ui.s, tall * self.ui.s)),
            linear: true,
            ..Default::default()
        };
        draw_texture_ex(&texture, self.ui.x(0.0), self.ui.y(0.0), WHITE, params);
    }
}

#[cfg(test)]
mod tests {
    use super::super::stagecraft::framing;
    use super::*;

    #[test]
    fn the_camera_never_leaves_the_picture_of_the_arena() {
        for size in [(1280.0, 720.0), (2400.0, 1000.0), (900.0, 1200.0)] {
            for (x, y) in [(-500.0, -500.0), (640.0, 360.0), (3000.0, 3000.0)] {
                for zoom in [1.0, 1.5] {
                    let (source, tall) = cut(&framing([View { x, y, zoom }; 2], 0.5), size);
                    assert!(source.x >= -0.01 && source.y >= -0.01, "{size:?}");
                    assert!(
                        source.x + source.w <= size.0 + 0.01
                            && source.y + source.h <= size.1 + 0.01,
                        "{size:?}"
                    );
                    assert!(tall > 0.0 && tall <= VH + 0.01);
                }
            }
        }
    }
}

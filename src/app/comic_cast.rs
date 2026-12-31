use super::*;
use crate::comic::{panel::Focus, panel::Panel, INK};

const CONTOUR: f32 = 3.5;
const STANDING: i32 = 0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Look {
    Inked(Color),
    Shadow(Color),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Figure {
    pub who: usize,
    pub pose: i32,
    pub x: f32,
    pub bottom: f32,
    pub tall: f32,
    pub mirror: bool,
    pub look: Look,
}

fn drawable(def: &CharDef, pose: i32) -> i32 {
    let ready = def.anims.get(&pose).is_some_and(|anim| {
        !anim.frames.is_empty()
            && anim
                .frames
                .iter()
                .all(|frame| def.sprites.contains_key(&(frame.group, frame.index)))
    });
    if ready {
        pose
    } else {
        STANDING
    }
}

fn reach(def: &CharDef, pose: i32) -> f32 {
    let frames = def.anims.get(&pose).map_or(&[][..], |anim| &anim.frames);
    frames
        .iter()
        .filter_map(|frame| def.sprites.get(&(frame.group, frame.index)))
        .map(|sprite| sprite.axis_y * sprite.scale)
        .fold(0.0, f32::max)
}

impl App {
    pub(super) fn comic_growth(&self, who: usize, pose: i32) -> f32 {
        let Some(def) = self.comic_fighter(who, pose) else {
            return 1.0;
        };
        let standing = reach(&def, STANDING).max(1.0);
        (reach(&def, drawable(&def, pose)) / standing).max(1.0)
    }

    pub(super) fn comic_fighter(&self, who: usize, pose: i32) -> Option<Arc<CharDef>> {
        let entry = &self.reg.chars[who];
        let pal = if who == self.sel.0 {
            self.side_pal(0)
        } else {
            1
        };
        let acting = pose != STANDING && cfg!(not(target_arch = "wasm32"));
        let full = if acting { entry.stream_full(pal) } else { None };
        full.or_else(|| entry.peek(pal))
            .or_else(|| entry.load_preview(pal).ok())
    }

    pub(super) fn comic_figure(&mut self, figure: &Figure, t: f32) {
        let Some(def) = self.comic_fighter(figure.who, figure.pose) else {
            return;
        };
        let pose = drawable(&def, figure.pose);
        let (ui_x, ui_y) = (self.ui.x(figure.x), self.ui.y(figure.bottom));
        if crate::model3d::draw_fit(
            &def.id,
            pose,
            (t * 60.0) as i32,
            ui_x,
            ui_y,
            figure.tall * self.ui.s,
            figure.mirror,
        ) {
            return;
        }
        let (x, y, k) = self.fit_char(
            &def,
            figure.x,
            figure.bottom,
            (f32::MAX, figure.tall),
            figure.mirror,
        );
        let Some(sprite) = self.place_char_k(&def, pose, t, x, y, k, figure.mirror) else {
            return;
        };
        let width = CONTOUR * self.ui.s;
        match figure.look {
            Look::Inked(tint) => {
                sprite.contour(width, INK);
                sprite.draw(tint);
            }
            Look::Shadow(rim) => {
                sprite.silhouette(-width * 0.8, -width * 0.5, rim);
                sprite.silhouette(width * 0.8, -width * 0.5, rim);
                sprite.silhouette(0.0, 0.0, INK);
            }
        }
    }

    pub(super) fn comic_place(
        &mut self,
        panel: &Panel,
        scene: &str,
        focus: Focus,
        tint: Color,
    ) -> bool {
        crate::stages::scenery::want(scene);
        let Some(image) = crate::stages::scenery::still(scene)
            .or_else(|| crate::stages::illustration_preview(scene))
        else {
            return false;
        };
        self.comic_backdrop(panel, &image, focus, tint);
        true
    }

    pub(super) fn comic_thumb(
        &mut self,
        panel: &Panel,
        scene: &str,
        focus: Focus,
        tint: Color,
    ) -> bool {
        let Some(image) = crate::stages::illustration_preview(scene) else {
            return false;
        };
        self.comic_backdrop(panel, &image, focus, tint);
        true
    }

    fn comic_backdrop(
        &mut self,
        panel: &Panel,
        image: &Arc<ume_engine::chardef::ImageData>,
        focus: Focus,
        tint: Color,
    ) {
        let (w, h) = (image.w as f32, image.h as f32);
        let wide = (h * VW / VH).min(w);
        let tall = (wide * VH / VW).min(h);
        let texture = self.g.texture(image, true);
        let lens = panel.open(&mut self.ui, focus);
        let params = DrawTextureParams {
            source: Some(Rect::new((w - wide) / 2.0, (h - tall) * 0.7, wide, tall)),
            dest_size: Some(vec2(VW * self.ui.s, VH * self.ui.s)),
            linear: true,
            ..Default::default()
        };
        draw_texture_ex(&texture, self.ui.x(0.0), self.ui.y(0.0), tint, params);
        Panel::close(lens, &mut self.ui);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pose_whose_art_has_not_arrived_falls_back_to_standing() {
        let def = CharDef::empty("ghost");
        assert_eq!(drawable(&def, 1000), STANDING);
    }
}

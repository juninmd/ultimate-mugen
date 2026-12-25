use super::*;
use ume_engine::chardef::{CharDef, Sprite};

const LOADING_AFTER_SECS: f32 = 0.35;
const PORTRAIT_ZOOM: f32 = 4.0;

pub(super) enum HeroArt {
    Pose(Arc<CharDef>),
    Portrait(Sprite),
    Loading,
    Nothing,
}

fn has_pose(d: &CharDef) -> bool {
    let Some(idle) = d.anims.get(&0) else {
        return false;
    };
    idle.frames.iter().any(|frame| {
        let key = (frame.group, frame.index);
        let painted = d.sprites.get(&key).is_some_and(|s| s.image.is_some());
        painted || d.indexed.contains_key(&key)
    })
}

impl App {
    pub(super) fn hero_art(&self, index: usize, pal: i32) -> HeroArt {
        let entry = &self.reg.chars[index];
        let ready = entry.peek(pal);
        if let Some(d) = &ready {
            if has_pose(d) || crate::model3d::is_3d(&d.id) {
                return HeroArt::Pose(d.clone());
            }
        }
        if ready.is_some() || entry.broken.get() {
            let portrait = entry.cached_tile_portrait(1).flatten();
            return portrait.map_or(HeroArt::Nothing, HeroArt::Portrait);
        }
        if self.sel_dwell > LOADING_AFTER_SECS {
            HeroArt::Loading
        } else {
            HeroArt::Nothing
        }
    }

    pub(super) fn hero_portrait(&mut self, portrait: &Sprite, x: f32, feet: f32, fit: Vec2) {
        let Some(image) = &portrait.image else {
            return;
        };
        let (w, h) = (portrait.width, portrait.height);
        let zoom = (fit.x / w).min(fit.y / h).min(PORTRAIT_ZOOM);
        let texture = self.g.texture(image, true);
        let (w, h) = (w * zoom, h * zoom);
        draw_texture_ex(
            &texture,
            self.ui.x(x - w / 2.0),
            self.ui.y(feet - h),
            self.char_tint,
            DrawTextureParams {
                dest_size: Some(vec2(w * self.ui.s, h * self.ui.s)),
                ..Default::default()
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ume_engine::chardef::IndexedSprite;

    #[test]
    fn a_fighter_drawn_only_by_its_helpers_has_no_pose_to_show() {
        let mut d = CharDef::empty("probe");
        assert!(!has_pose(&d));
        d.anims = ume_formats::air::parse_air("[Begin Action 0]\n-1,-1,0,0,5\n");
        assert!(!has_pose(&d));
        let pixels = Arc::new(vec![1; 4]);
        let sheet = IndexedSprite::new(2, 2, pixels, (1, 1), None);
        d.indexed.insert((-1, -1), sheet);
        assert!(has_pose(&d));
    }
}

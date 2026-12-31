use super::placement::{Placement, Pose};
use super::{projector, Gfx, MatchRenderer, PlacedSprite};
use crate::comic::ink::Ink;
use crate::gfx::*;
use crate::ui::Ui;
use ume_engine::fighter::Fighter;
use ume_engine::matchs::Match;

const OUTLINE: f32 = 4.0;

pub(super) struct Page<'a> {
    pub ink: Ink,
    pub view: Rect,
    pub blow: (f32, f32),
    pub at: f32,
    pub ui: &'a Ui,
}

fn figure(g: &mut Gfx, m: &Match, f: &Fighter, shake: [f32; 2]) -> Option<PlacedSprite> {
    let mut frame = projector::shown_frame(m, f)?;
    let def = f.sprite_def();
    if f.form > 0 && frame.group == 1 {
        let group = 1 + i32::from(f.form);
        frame.group = [group, 2, 1]
            .into_iter()
            .find(|&group| def.sprites.contains_key(&(group, frame.index)))?;
    }
    let key = (frame.group, frame.index);
    let sprite = def.sprites.get(&key)?;
    let pose = Pose {
        x: f.pos.x + f.draw_offset.x * f.facing,
        y: f.pos.y + f.lane,
        facing: f.facing,
        lscl: f.lscl,
        scale: f.sprite_scale(),
        vflip: false,
        explod: false,
    };
    let place = Placement::new(m, def, sprite, &frame, &pose, shake);
    let tex = g.sprite_tex(def, key, &f.remap)?;
    let at = vec2(
        g.ox + place.left * g.view_scale,
        g.oy + place.top * g.view_scale,
    );
    Some(PlacedSprite {
        tex,
        at,
        size: vec2(place.w, place.h) * g.view_scale,
        flip: place.flip,
    })
}

impl MatchRenderer {
    pub(super) fn draw_inked(&self, g: &mut Gfx, m: &Match, page: &Page, shake: [f32; 2]) {
        let Rect { x, y, w, h } = page.view;
        let blow = page.ui.to_virtual(vec2(page.blow.0, page.blow.1));
        set_clip(Some(&[
            vec2(x, y),
            vec2(x + w, y),
            vec2(x + w, y + h),
            vec2(x, y + h),
        ]));
        draw_rectangle(x, y, w, h, page.ink.ground);
        page.ink.focus(page.ui, (blow.x, blow.y));
        let far = |f: &Fighter| (f.pos.x - page.at).abs();
        let beaten = m
            .roots()
            .filter(|f| !f.alive)
            .min_by(|a, b| far(a).total_cmp(&far(b)))
            .map(|f| f.id);
        let lying = |f: &Fighter| !f.alive && f.state_type == 'L' && Some(f.id) != beaten;
        let shown = |f: &&Fighter| {
            !f.destroyed && !lying(f) && !f.has_assert(ume_engine::flags::asf::INVISIBLE)
        };
        for f in m
            .fighters
            .iter()
            .filter(|f| !f.is_helper || f.helper_player)
            .filter(shown)
        {
            if let Some(sprite) = figure(g, m, f, shake) {
                sprite.contour(OUTLINE * page.ui.s, page.ink.ground);
                sprite.silhouette(0.0, 0.0, page.ink.figures);
            } else {
                crate::model3d::draw(g, m, f, shake[0], shake[1]);
            }
        }
        set_clip(None);
    }
}

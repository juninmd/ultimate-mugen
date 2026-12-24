use super::direction::{ease, Actor, Beat, Role, Shot, Spot, View, SLASH, STRIKE};
use super::{effects, plates};
use crate::app::App;
use crate::gfx::*;
use crate::ui::{VH, VW};
use std::sync::Arc;
use ume_engine::chardef::CharDef;

pub(super) const LETTERBOX: f32 = 54.0;
const FADE_IN: f32 = 0.35;
const MORPH_START: f32 = 0.7;
const MORPH_SECS: f32 = 2.2;
const DIMMED: Color = Color::new(0.52, 0.5, 0.58, 1.0);
const SILHOUETTE: Color = Color::new(0.03, 0.01, 0.05, 1.0);

pub(super) struct Cast {
    pub hero: Option<Arc<CharDef>>,
    pub boss: Option<Arc<CharDef>>,
    pub ally: Option<Arc<CharDef>>,
}

pub(super) fn light(c: Color) -> Color {
    let lift = |v: f32| v + (1.0 - v) * 0.4;
    Color::new(lift(c.r), lift(c.g), lift(c.b), 1.0)
}

fn mix(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}

pub(super) fn framing([from, to]: [View; 2], k: f32) -> View {
    let zoom = mix(from.zoom, to.zoom, k).max(1.0);
    let (half_w, half_h) = (VW / 2.0 / zoom, VH / 2.0 / zoom);
    View { x: mix(from.x, to.x, k).clamp(half_w, VW - half_w), y: mix(from.y, to.y, k).clamp(half_h, VH - half_h + LETTERBOX / zoom), zoom }
}

pub(super) fn position(actor: &Actor, t: f32) -> (i32, Spot, f32) {
    match actor.travel {
        Some((pose, start, secs)) if t < secs => {
            let k = t / secs;
            let at = Spot { x: mix(start.x, actor.at.x, k), y: mix(start.y, actor.at.y, k), h: mix(start.h, actor.at.h, k) };
            (pose, at, t)
        }
        Some((_, _, secs)) => (actor.pose, actor.at, t - secs),
        None => (actor.pose, actor.at, t),
    }
}

fn one_shot_clock(fighter: &CharDef, pose: i32, t: f32) -> f32 {
    let total = fighter.anims.get(&pose).map_or(1, |anim| anim.total_time.max(1));
    t.min((total - 1) as f32 / 60.0)
}

impl App {
    pub(super) fn play_shot(&mut self, shot: &Shot, beat: &Beat, cast: &Cast, t: f32) {
        let calm = crate::tweaks::current().reduce_motion;
        let mut view = framing(shot.view, if calm { 1.0 } else { ease(t / shot.secs) });
        if !calm {
            let (dx, dy) = effects::tremor(shot.effect, t);
            view = framing([View { x: view.x + dx, y: view.y + dy, zoom: view.zoom.max(1.03) }; 2], 1.0);
        }
        self.ui.rect(0.0, 0.0, VW, VH, BLACK);
        let morph = if calm { 1.0 } else { ease((t - MORPH_START) / MORPH_SECS) };
        let shown = self.draw_plate(shot.plate, &view, 1.0);
        if !shown {
            crate::screen_art::ScreenArt::Cutscene.draw(&self.ui, 0.6);
        }
        if let Some(next) = shot.becomes {
            self.draw_plate(next, &view, morph);
        }
        effects::behind(self, shot, &view, t);
        for actor in &shot.cast {
            self.draw_actor(actor, beat, cast, &view, t);
        }
        self.char_tint = WHITE;
        effects::in_front(self, shot, &view, t);
        let veil = 1.0 - (t / FADE_IN).min(1.0);
        if veil > 0.0 && !calm {
            self.ui.rect(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, veil));
        }
    }

    fn draw_plate(&self, file: &'static str, view: &View, opacity: f32) -> bool {
        let Some(plate) = plates::get(file) else { return false };
        let k = plate.width() / VW;
        let (w, h) = (VW / view.zoom, VH / view.zoom);
        let top = view.y - h / 2.0;
        let tall = h.min(VH - top);
        let source = Rect::new((view.x - w / 2.0) * k, top * k, w * k, tall * k);
        let params = DrawTextureParams { source: Some(source), dest_size: Some(vec2(VW * self.ui.s, tall * view.zoom * self.ui.s)), linear: true, ..Default::default() };
        draw_texture_ex(&plate, self.ui.x(0.0), self.ui.y(0.0), Color::new(1.0, 1.0, 1.0, opacity), params);
        true
    }

    fn draw_actor(&mut self, actor: &Actor, beat: &Beat, cast: &Cast, view: &View, t: f32) {
        let (fighter, speaker) = match actor.role {
            Role::Hero => (&cast.hero, 1),
            Role::Boss => (&cast.boss, 2),
            Role::Ally => (&cast.ally, 3),
        };
        let Some(fighter) = fighter else { return };
        let (pose, at, clock) = position(actor, t);
        let clock = if actor.hold { one_shot_clock(fighter, pose, clock) } else { clock };
        let slash = pose == STRIKE && (beat.form == 2 && actor.role == Role::Boss || !fighter.anims.contains_key(&STRIKE));
        let pose = if slash { SLASH } else { pose };
        let pose = match (actor.role, beat.form) {
            (Role::Boss, form @ 2..) => -1000 * (form as i32 - 1) - pose,
            _ => pose,
        };
        self.char_tint = if actor.shadow {
            SILHOUETTE
        } else if beat.who == 0 || beat.who == speaker || shot_is_solo(beat) {
            WHITE
        } else {
            DIMMED
        };
        let (x, y) = effects::project(view, at.x, at.y);
        let [top, bottom, ..] = self.char_extent(fighter);
        let size = at.h * view.zoom / (bottom - top).max(1.0);
        self.draw_char_k(fighter, pose, clock, x, y - bottom * size, size, actor.flip);
    }
}

fn shot_is_solo(beat: &Beat) -> bool {
    beat.kind == 7 && beat.page == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_camera_stays_inside_the_plate_at_any_zoom() {
        for zoom in [1.0, 1.3, 2.0] {
            for (x, y) in [(-500.0, -500.0), (640.0, 360.0), (3000.0, 3000.0)] {
                let v = framing([View { x, y, zoom }; 2], 0.5);
                assert!(v.x - VW / 2.0 / zoom >= -0.01 && v.x + VW / 2.0 / zoom <= VW + 0.01);
                assert!(v.y - VH / 2.0 / zoom >= -0.01 && v.y + VH / 2.0 / zoom <= VH + LETTERBOX / zoom + 0.01);
            }
        }
    }

    #[test]
    fn a_walking_actor_arrives_and_then_takes_the_final_pose() {
        let far = Spot { x: 0.0, y: 600.0, h: 100.0 };
        let near = Spot { x: 200.0, y: 640.0, h: 300.0 };
        let actor = Actor { role: Role::Hero, pose: 0, travel: Some((20, far, 2.0)), at: near, flip: false, hold: false, shadow: false };
        let (pose, at, _) = position(&actor, 1.0);
        assert_eq!((pose, at.x, at.h), (20, 100.0, 200.0));
        let (pose, at, clock) = position(&actor, 2.5);
        assert_eq!((pose, at.x, at.h, clock), (0, 200.0, 300.0, 0.5));
    }
}

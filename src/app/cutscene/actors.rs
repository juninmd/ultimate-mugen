use super::direction::{Actor, Beat, Role, Spot, View, SLASH, STRIKE};
use super::stagecraft::mix;
use super::weather::Climate;
use super::{effects, lights};
use crate::app::App;
use crate::gfx::*;
use crate::render::PlacedSprite;
use std::sync::Arc;
use ume_engine::chardef::CharDef;

const DRAWN_FORMS: usize = 3;
const DIMMED: Color = Color::new(0.52, 0.5, 0.58, 1.0);
const SILHOUETTE: Color = Color::new(0.03, 0.01, 0.05, 1.0);

pub(super) struct Cast {
    pub hero: Option<Arc<CharDef>>,
    pub boss: Option<Arc<CharDef>>,
    pub ally: Option<Arc<CharDef>>,
}

pub(super) struct Placed {
    pub sprite: PlacedSprite,
    pub feet: (f32, f32),
    pub tint: Color,
}

pub(super) enum Paint {
    Lit(Climate),
    Flat(Color),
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
    pub(super) fn place_actor(&mut self, actor: &Actor, beat: &Beat, cast: &Cast, view: &View, t: f32) -> Option<Placed> {
        let (fighter, speaker) = match actor.role {
            Role::Hero => (&cast.hero, 1),
            Role::Boss => (&cast.boss, 2),
            Role::Ally => (&cast.ally, 3),
        };
        let fighter = fighter.as_ref()?;
        let (pose, at, clock) = position(actor, t);
        let clock = if actor.hold { one_shot_clock(fighter, pose, clock) } else { clock };
        let slash = pose == STRIKE && (beat.form == 2 && actor.role == Role::Boss || !fighter.anims.contains_key(&STRIKE));
        let pose = if slash { SLASH } else { pose };
        let pose = match (actor.role, beat.form) {
            (Role::Boss, form @ 2..) => -1000 * (form.min(DRAWN_FORMS) as i32 - 1) - pose,
            _ => pose,
        };
        let tint = if actor.shadow {
            SILHOUETTE
        } else if beat.who == 0 || beat.who == speaker || shot_is_solo(beat) {
            WHITE
        } else {
            DIMMED
        };
        let feet = effects::project(view, at.x, at.y);
        let [top, bottom, ..] = self.char_extent(fighter);
        let size = at.h * view.zoom / (bottom - top).max(1.0);
        let sprite = self.place_char_k(fighter, pose, clock, feet.0, feet.1 - bottom * size, size, actor.flip)?;
        Some(Placed { sprite, feet, tint })
    }

    pub(super) fn draw_actor(&mut self, actor: &Actor, beat: &Beat, cast: &Cast, view: &View, t: f32, paint: &Paint) {
        let Some(Placed { sprite, feet, tint }) = self.place_actor(actor, beat, cast, view, t) else { return };
        let climate = match paint {
            Paint::Flat(color) => return sprite.silhouette(0.0, 0.0, *color),
            Paint::Lit(climate) => climate,
        };
        lights::shadow(self, feet, actor.at.h * view.zoom);
        if climate.glossy && self.scene_clip.is_empty() {
            lights::reflection(&sprite, self.ui.y(feet.1), tint);
        }
        lights::rim(&sprite, climate, 1.6 * view.zoom * self.ui.s, if actor.shadow { 0.95 } else { 0.6 });
        sprite.draw(tint);
    }
}

fn shot_is_solo(beat: &Beat) -> bool {
    beat.kind == 7 && beat.page == 0
}

#[cfg(test)]
mod tests {
    use super::*;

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

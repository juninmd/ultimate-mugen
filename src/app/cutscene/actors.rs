use super::direction::{Actor, Beat, Role, Shot, Spot, View, SLASH, STRIKE};
use super::interlude::{RIVAL, SHADE};
use super::stagecraft::mix;
use super::weather::Climate;
use super::{effects, lights};
use crate::app::{alpha, App};
use crate::gfx::*;
use crate::render::PlacedSprite;
use std::sync::Arc;
use ume_engine::chardef::CharDef;

const DRAWN_FORMS: usize = 3;
const DIMMED: Color = Color::new(0.52, 0.5, 0.58, 1.0);
const STOLEN: Color = Color::new(0.66, 0.5, 0.95, 1.0);
const POSSESSED_VEIL: Color = Color::new(0.22, 0.05, 0.5, 0.5);
const SILHOUETTE: Color = Color::new(0.03, 0.01, 0.05, 1.0);

pub(super) struct Cast {
    pub hero: Option<Arc<CharDef>>,
    pub boss: Option<Arc<CharDef>>,
    pub ally: Option<Arc<CharDef>>,
    pub rival: Option<Arc<CharDef>>,
    pub shade: Option<Arc<CharDef>>,
}

impl Cast {
    fn of(&self, role: Role) -> Option<&Arc<CharDef>> {
        match role {
            Role::Hero => &self.hero,
            Role::Boss => &self.boss,
            Role::Ally => &self.ally,
            Role::Rival => &self.rival,
            Role::Shade => &self.shade,
        }
        .as_ref()
    }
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

pub(super) fn speaks_as(role: Role) -> u8 {
    match role {
        Role::Hero => 1,
        Role::Boss => 2,
        Role::Ally => 3,
        Role::Rival => RIVAL,
        Role::Shade => SHADE,
    }
}

pub(super) fn veil(shot: &Shot, who: u8) -> Color {
    let hidden = shot
        .cast
        .iter()
        .any(|actor| actor.shadow && speaks_as(actor.role) == who);
    match who {
        _ if hidden => alpha(SILHOUETTE, 0.8),
        SHADE => POSSESSED_VEIL,
        _ => alpha(WHITE, 0.0),
    }
}

pub(super) fn position(actor: &Actor, t: f32) -> (i32, Spot, f32) {
    match actor.travel {
        Some((pose, start, secs)) if t < secs => {
            let k = t / secs;
            let at = Spot {
                x: mix(start.x, actor.at.x, k),
                y: mix(start.y, actor.at.y, k),
                h: mix(start.h, actor.at.h, k),
            };
            (pose, at, t)
        }
        Some((_, _, secs)) => (actor.pose, actor.at, t - secs),
        None => (actor.pose, actor.at, t),
    }
}

fn tint_of(actor: &Actor, beat: &Beat) -> Color {
    let tint = if actor.shadow {
        SILHOUETTE
    } else if beat.who == 0 || beat.who == speaks_as(actor.role) || shot_is_solo(beat) {
        WHITE
    } else {
        DIMMED
    };
    if actor.role == Role::Shade && !actor.shadow {
        Color::new(tint.r * STOLEN.r, tint.g * STOLEN.g, tint.b * STOLEN.b, 1.0)
    } else {
        tint
    }
}

fn one_shot_clock(fighter: &CharDef, pose: i32, t: f32) -> f32 {
    let total = fighter
        .anims
        .get(&pose)
        .map_or(1, |anim| anim.total_time.max(1));
    t.min((total - 1) as f32 / 60.0)
}

impl App {
    pub(super) fn place_actor(
        &mut self,
        actor: &Actor,
        beat: &Beat,
        cast: &Cast,
        view: &View,
        t: f32,
    ) -> Option<Placed> {
        let fighter = cast.of(actor.role)?;
        let (pose, at, clock) = position(actor, t);
        let clock = if actor.hold {
            one_shot_clock(fighter, pose, clock)
        } else {
            clock
        };
        let slash = pose == STRIKE
            && (beat.form == 2 && actor.role == Role::Boss || !fighter.anims.contains_key(&STRIKE));
        let pose = if slash { SLASH } else { pose };
        let pose = match (actor.role, beat.form) {
            (Role::Boss, form @ 2..) => -1000 * (form.min(DRAWN_FORMS) as i32 - 1) - pose,
            _ => pose,
        };
        let tint = tint_of(actor, beat);
        let feet = effects::project(view, at.x, at.y);
        let [top, bottom, ..] = self.char_extent(fighter);
        let size = at.h * view.zoom / (bottom - top).max(1.0);
        let sprite = self.place_char_k(
            fighter,
            pose,
            clock,
            feet.0,
            feet.1 - bottom * size,
            size,
            actor.flip,
        )?;
        Some(Placed { sprite, feet, tint })
    }

    fn draw_modeled(
        &mut self,
        actor: &Actor,
        beat: &Beat,
        cast: &Cast,
        view: &View,
        t: f32,
        paint: &Paint,
    ) -> bool {
        let Some(id) = cast
            .of(actor.role)
            .map(|fighter| fighter.id.clone())
            .filter(|id| crate::model3d::is_3d(id))
        else {
            return false;
        };
        let (pose, at, clock) = position(actor, t);
        let (x, y) = effects::project(view, at.x, at.y);
        let tint = match paint {
            Paint::Flat(color) => *color,
            Paint::Lit(_) => tint_of(actor, beat),
        };
        lights::shadow(self, (x, y), at.h * view.zoom);
        crate::model3d::draw_tinted(
            &id,
            pose,
            (clock * 60.0) as i32,
            [self.ui.x(x), self.ui.y(y), at.h * view.zoom * self.ui.s],
            actor.flip,
            tint,
        )
    }

    pub(super) fn draw_actor(
        &mut self,
        actor: &Actor,
        beat: &Beat,
        cast: &Cast,
        view: &View,
        t: f32,
        paint: &Paint,
    ) {
        if self.draw_modeled(actor, beat, cast, view, t, paint) {
            return;
        }
        let Some(Placed { sprite, feet, tint }) = self.place_actor(actor, beat, cast, view, t)
        else {
            return;
        };
        let climate = match paint {
            Paint::Flat(color) => return sprite.silhouette(0.0, 0.0, *color),
            Paint::Lit(climate) => climate,
        };
        lights::shadow(self, feet, actor.at.h * view.zoom);
        if climate.glossy && self.scene_clip.is_empty() {
            lights::reflection(&sprite, self.ui.y(feet.1), tint);
        }
        lights::rim(
            &sprite,
            climate,
            1.6 * view.zoom * self.ui.s,
            if actor.shadow { 0.95 } else { 0.6 },
        );
        sprite.draw(tint);
    }
}

fn shot_is_solo(beat: &Beat) -> bool {
    beat.kind == 7 && beat.page == 0
}

#[cfg(test)]
mod tests {
    use super::super::{direction, interlude, plates, possession};
    use super::*;

    fn every_line(check: impl Fn(u8, usize, u8, &Shot)) {
        let interludes = interlude::Names {
            hero: "A",
            boss: "B",
            rival: "C",
        };
        let stolen = possession::Names {
            hero_id: "kfm",
            hero: "A",
            boss: "B",
            puppet: "C",
            eclipse: true,
        };
        for boss in crate::boss::FINAL_BOSSES {
            let scenes = (interlude::WATCH..=interlude::AFTER)
                .chain([interlude::DAWN])
                .map(|kind| (kind, interlude::script(kind, &interludes, boss, "")));
            let arc = [
                possession::POSSESSION,
                possession::CHALLENGER,
                possession::TOGETHER,
                possession::FREED,
            ]
            .map(|kind| (kind, possession::script(kind, &stolen)));
            for (kind, pages) in scenes.chain(arc) {
                for (page, said) in pages.iter().enumerate().filter(|(_, said)| said.who != 0) {
                    let beat = Beat {
                        kind,
                        page,
                        pages: pages.len(),
                        who: said.who,
                        turn: 0,
                        ally: false,
                        form: 1,
                    };
                    check(
                        kind,
                        page,
                        said.who,
                        &direction::direct(&beat, plates::set(boss)),
                    );
                }
            }
        }
    }

    #[test]
    fn whoever_speaks_in_an_interlude_or_in_the_possession_is_in_the_picture() {
        every_line(|kind, page, who, shot| {
            assert!(
                shot.cast.iter().any(|actor| speaks_as(actor.role) == who),
                "scene {kind} page {page}"
            );
        });
    }

    #[test]
    fn a_portrait_never_shows_a_face_the_scene_still_hides() {
        every_line(|kind, page, who, shot| {
            let hidden = shot
                .cast
                .iter()
                .any(|actor| actor.shadow && speaks_as(actor.role) == who);
            assert_eq!(veil(shot, who).a > 0.7, hidden, "scene {kind} page {page}");
        });
    }

    #[test]
    fn a_walking_actor_arrives_and_then_takes_the_final_pose() {
        let far = Spot {
            x: 0.0,
            y: 600.0,
            h: 100.0,
        };
        let near = Spot {
            x: 200.0,
            y: 640.0,
            h: 300.0,
        };
        let actor = Actor {
            role: Role::Hero,
            pose: 0,
            travel: Some((20, far, 2.0)),
            at: near,
            flip: false,
            hold: false,
            shadow: false,
        };
        let (pose, at, _) = position(&actor, 1.0);
        assert_eq!((pose, at.x, at.h), (20, 100.0, 200.0));
        let (pose, at, clock) = position(&actor, 2.5);
        assert_eq!((pose, at.x, at.h, clock), (0, 200.0, 300.0, 0.5));
    }
}

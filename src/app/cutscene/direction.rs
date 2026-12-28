use super::interlude::{AFTER, WATCH};
use super::plates::Set;
use super::possession::{FREED, POSSESSION, TOGETHER};

#[path = "scenes.rs"]
mod scenes;
#[path = "interlude_scenes.rs"]
mod interlude_scenes;
#[path = "possession_scenes.rs"]
mod possession_scenes;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Role {
    Hero,
    Boss,
    Ally,
    Rival,
    Shade,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Effect {
    Calm,
    Rush,
    Clash,
    Strike,
    Awaken,
    Shards,
    Dawn,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct View {
    pub x: f32,
    pub y: f32,
    pub zoom: f32,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Spot {
    pub x: f32,
    pub y: f32,
    pub h: f32,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Actor {
    pub role: Role,
    pub pose: i32,
    pub travel: Option<(i32, Spot, f32)>,
    pub at: Spot,
    pub flip: bool,
    pub hold: bool,
    pub shadow: bool,
}

#[derive(Clone)]
pub(super) struct Shot {
    pub plate: &'static str,
    pub becomes: Option<&'static str>,
    pub view: [View; 2],
    pub secs: f32,
    pub cast: Vec<Actor>,
    pub effect: Effect,
    pub titled: bool,
}

#[derive(Clone)]
pub(super) struct Beat {
    pub kind: u8,
    pub page: usize,
    pub pages: usize,
    pub who: u8,
    pub turn: usize,
    pub ally: bool,
    pub form: usize,
}

pub(super) const IDLE: i32 = 0;
pub(super) const WALK: i32 = 20;
const DASH: i32 = 100;
const KNEEL: i32 = 170;
const WIN: i32 = 181;
const INTRO: i32 = 190;
const TAUNT: i32 = 195;
const POWER: i32 = 196;
const REACH: i32 = 200;
pub(super) const STRIKE: i32 = 1000;
pub(super) const SLASH: i32 = 210;
const REEL: i32 = 5002;
const FLOOR: f32 = 566.0;
const GROUND: f32 = 640.0;

const fn view(x: f32, y: f32, zoom: f32) -> View {
    View { x, y, zoom }
}

const fn spot(x: f32, y: f32, h: f32) -> Spot {
    Spot { x, y, h }
}

fn actor(role: Role, pose: i32, at: Spot) -> Actor {
    Actor { role, pose, travel: None, at, flip: matches!(role, Role::Boss | Role::Shade), hold: false, shadow: false }
}

impl Actor {
    fn from(mut self, pose: i32, start: Spot, secs: f32) -> Self {
        self.travel = Some((pose, start, secs));
        self
    }

    fn held(mut self) -> Self {
        self.hold = true;
        self
    }

    fn turned(mut self) -> Self {
        self.flip = !self.flip;
        self
    }

    fn shadowed(mut self) -> Self {
        self.shadow = true;
        self
    }
}

fn shot(plate: &'static str, from: View, to: View, secs: f32, cast: Vec<Actor>) -> Shot {
    Shot { plate, becomes: None, view: [from, to], secs, cast, effect: Effect::Calm, titled: false }
}

impl Shot {
    fn with(mut self, effect: Effect) -> Self {
        self.effect = effect;
        self
    }

    fn titled(mut self) -> Self {
        self.titled = true;
        self
    }

    fn into(mut self, plate: &'static str) -> Self {
        self.becomes = Some(plate);
        self
    }
}

pub(super) fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub(super) fn boss_form(boss: &str, kind: u8, page: usize) -> usize {
    let total = crate::boss::phases(boss).max(1);
    match (kind, page) {
        (0..=2, _) | (6..=9, _) | (TOGETHER, 0) => 1,
        (TOGETHER | FREED, _) => 2.min(total),
        (3, 0..=2) => 1,
        (3, _) => 2.min(total),
        (4, 0..=3) => 2.min(total),
        (4, _) => 3.min(total),
        (21, 0..=2) => (total - 1).max(1),
        (5, 0..=1) | (21, _) => total,
        _ => 1,
    }
}

fn with_ally(mut cast: Vec<Actor>, beat: &Beat, at: Spot) -> Vec<Actor> {
    if beat.ally {
        cast.insert(0, actor(Role::Ally, IDLE, at));
    }
    cast
}

fn hero_close(plate: &'static str, pose: i32) -> Shot {
    shot(plate, view(560.0, 330.0, 1.45), view(520.0, 330.0, 1.62), 7.0, vec![actor(Role::Hero, pose, spot(410.0, 612.0, 420.0))])
}

fn boss_close(plate: &'static str, pose: i32) -> Shot {
    shot(plate, view(720.0, 330.0, 1.45), view(760.0, 330.0, 1.62), 7.0, vec![actor(Role::Boss, pose, spot(870.0, 616.0, 440.0))])
}

fn face_off(plate: &'static str, boss_pose: i32, beat: &Beat) -> Shot {
    let cast = vec![actor(Role::Boss, boss_pose, spot(910.0, FLOOR, 350.0)), actor(Role::Hero, IDLE, spot(400.0, FLOOR, 330.0))];
    shot(plate, view(640.0, 380.0, 1.28), view(640.0, 360.0, 1.0), 5.0, with_ally(cast, beat, spot(205.0, FLOOR - 10.0, 315.0)))
}

pub(super) fn direct(beat: &Beat, set: &Set) -> Shot {
    match beat.kind {
        0 => scenes::prologue(beat, set),
        1 => scenes::before_the_boss(beat, set),
        3 => scenes::first_awakening(beat, set),
        4 => scenes::last_awakening(beat, set),
        5 => scenes::downfall(beat, set),
        7 => scenes::reinforcement(beat, set),
        10 => scenes::rival(beat, set),
        WATCH..=AFTER => interlude_scenes::interlude(beat, set),
        POSSESSION..=FREED => possession_scenes::possession(beat, set),
        21 => scenes::last_trial(beat, set),
        _ => scenes::ending(beat, set),
    }
}

#[cfg(test)]
mod tests {
    use super::super::plates;
    use super::*;

    fn every_shot(check: impl Fn(u8, usize, &Shot)) {
        for boss in crate::boss::FINAL_BOSSES {
            for (kind, pages) in [(0, 4), (1, 6), (2, 5), (3, 6), (4, 6), (5, 6), (7, 3), (11, 4), (12, 5), (13, 5), (14, 4), (15, 3), (16, 5), (18, 3), (19, 5), (20, 3), (21, 7)] {
                for page in 0..pages {
                    for (who, turn) in [(0, 0), (1, 0), (2, 0), (2, 1), (3, 0)] {
                        for ally in [false, true] {
                            check(kind, page, &direct(&Beat { kind, page, pages, who, turn, ally, form: 1 }, plates::set(boss)));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_camera_never_shows_past_the_edge_of_a_plate_and_always_moves() {
        every_shot(|kind, page, shot| {
            assert!(shot.view.iter().all(|v| (1.0..=2.2).contains(&v.zoom)), "scene {kind} page {page}");
            let [a, b] = shot.view;
            assert!((a.zoom, a.x, a.y) != (b.zoom, b.x, b.y), "scene {kind} page {page} is a still frame");
        });
    }

    #[test]
    fn the_ally_only_acts_when_one_was_picked() {
        every_shot(|_, _, shot| assert!(shot.cast.iter().filter(|a| a.role == Role::Ally).count() <= 1));
        let beat = |ally| Beat { kind: 1, page: 5, pages: 6, who: 2, turn: 2, ally, form: 1 };
        let seen = |ally| direct(&beat(ally), plates::set("oboro")).cast.iter().any(|a| a.role == Role::Ally);
        assert!(!seen(false) && seen(true));
    }

    #[test]
    fn each_boss_is_drawn_in_the_form_his_line_announces() {
        let forms = |boss| [(1, 1), (3, 0), (3, 3), (4, 3), (4, 4), (5, 0), (5, 5), (21, 2), (21, 3)].map(|(kind, page)| boss_form(boss, kind, page));
        assert_eq!(forms("oboro"), [1, 1, 2, 2, 3, 4, 1, 3, 4]);
        assert_eq!(forms("garan"), [1, 1, 2, 2, 3, 3, 1, 2, 3]);
        assert_eq!(forms("marlow"), [1, 1, 2, 2, 3, 3, 1, 2, 3]);
        assert_eq!(forms("suzume"), [1, 1, 2, 2, 3, 3, 1, 2, 3]);
        assert_eq!(forms("sylene"), [1, 1, 2, 2, 2, 2, 1, 1, 2]);
    }
}

use super::{catalog, hero, words, Kind, StreetEvents, Thing};
use crate::story::objects;
use ume_engine::matchs::Match;
use ume_engine::stage_objects::{Course, Danger};

const FIRST_VOLLEY: i32 = 70;
const TRAFFIC_EVERY: i32 = 165;
pub(super) const ROLL_WARNING: i32 = 62;
const FALL_WARNING: i32 = 58;
const EDGE_ROOM: f32 = 6.0;
const DARKNESS: f32 = 0.9;
const LIGHTS_BACK_EVERY: i32 = 330;
const FLICKER: i32 = 34;

pub(super) fn darkness(clock: i32) -> f32 {
    let falling = (clock as f32 / 50.0).min(1.0) * DARKNESS;
    let phase = clock % LIGHTS_BACK_EVERY;
    if clock > LIGHTS_BACK_EVERY && phase < FLICKER {
        return if (phase / 5) % 2 == 0 {
            DARKNESS * 0.25
        } else {
            DARKNESS
        };
    }
    falling
}

pub(super) fn danger(
    index: u16,
    thing: &Thing,
    course: Course,
    x: f32,
    lane: f32,
    warn: i32,
) -> Danger {
    let mut danger = Danger::new(index, course, x, lane, warn);
    danger.half_width = thing.half_width;
    danger.height = thing.height;
    danger.depth = thing.depth;
    danger.harm = thing.harm;
    danger.launch = thing.launch;
    danger.gentle = thing.gentle;
    danger.quiet = thing.quiet;
    danger.grit = thing.grit;
    danger.altitude = thing.altitude;
    danger
}

pub(super) fn open_lane(m: &Match, lane: f32) -> f32 {
    lane.clamp(m.lanes.far + EDGE_ROOM, m.lanes.near - EDGE_ROOM)
}

impl StreetEvents {
    fn volley_due(&mut self, every: i32) -> bool {
        if self.clock < FIRST_VOLLEY + self.volleys * every {
            return false;
        }
        self.volleys += 1;
        true
    }

    pub(super) fn traffic(&mut self, m: &mut Match, pace: f32, sounds: &mut Vec<&'static str>) {
        if !self.volley_due(TRAFFIC_EVERY) {
            return;
        }
        let Some((index, target)) = catalog().rolling(self.setup.arena).zip(hero(m)) else {
            return;
        };
        let Some(thing) = catalog().thing(index) else {
            return;
        };
        let lane = open_lane(m, m.fighters[target].lane);
        let from_left = self.dice.next() % 2 == 0;
        let way = if from_left { 1.0 } else { -1.0 };
        let reach = m.view_w * 0.5 + thing.half_width + 30.0;
        let center = m.stage.start_x;
        let course = Course::Rolls {
            speed: thing.speed * pace * way,
            until: center + reach * way,
        };
        m.objects.threaten(danger(
            index,
            thing,
            course,
            center - reach * way,
            lane,
            ROLL_WARNING,
        ));
        sounds.push("danger");
    }

    pub(super) fn barrage(
        &mut self,
        m: &mut Match,
        pieces: usize,
        every: i32,
        sounds: &mut Vec<&'static str>,
    ) {
        if !self.volley_due(every) {
            return;
        }
        let Some((index, target)) = catalog().falling(self.setup.arena).zip(hero(m)) else {
            return;
        };
        let Some(thing) = catalog().thing(index) else {
            return;
        };
        let (left, right) = (
            m.stage.start_x - m.view_w * 0.42,
            m.stage.start_x + m.view_w * 0.42,
        );
        for piece in 0..pieces {
            let (x, lane) = if piece == 0 {
                (m.fighters[target].pos.x, m.fighters[target].lane)
            } else {
                (
                    self.dice.between(left, right),
                    self.dice.between(m.lanes.far, m.lanes.near),
                )
            };
            let warn = FALL_WARNING + piece as i32 * 9;
            m.objects.threaten(danger(
                index,
                thing,
                Course::Falls,
                x,
                open_lane(m, lane),
                warn,
            ));
        }
        sounds.push("danger");
    }

    pub(super) fn place(&mut self, kind: Kind, m: &mut Match) {
        let center = m.stage.start_x;
        let middle = (m.lanes.far + m.lanes.near) * 0.5;
        match kind {
            Kind::Bomb => {
                self.object = objects::add(
                    m,
                    "bomb",
                    center + self.dice.between(-36.0, 36.0),
                    middle,
                    Some("gem"),
                )
            }
            Kind::Captive => {
                self.object = objects::add(m, "cage", center + 118.0, m.lanes.far + EDGE_ROOM, None)
            }
            Kind::Drums => {
                for (x, part) in [(-96.0, 0.75), (20.0, 0.3), (104.0, 0.85)] {
                    objects::add(
                        m,
                        "powder",
                        center + x,
                        m.lanes.far + (m.lanes.near - m.lanes.far) * part,
                        None,
                    );
                }
            }
            _ => {}
        }
    }

    pub(super) fn bomb(&mut self, m: &mut Match) {
        let went_off = self
            .object
            .and_then(|i| m.objects.breakables.get(i))
            .is_some_and(|b| b.broken && b.fuse == 0);
        if went_off && !self.joined {
            self.joined = true;
            self.tell(words::label(Kind::Bomb), words::exploded().to_string());
        }
    }
}

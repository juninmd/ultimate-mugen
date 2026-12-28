use super::super::catalog::{Thing, Walker};
use super::super::threats::{danger, open_lane, ROLL_WARNING};
use super::super::{catalog, hero};
use super::{words, Say, StreetLife, Trouble, Weather};
use crate::story::objects;
use ume_engine::matchs::Match;
use ume_engine::stage_objects::{Course, Danger};

const OFFSTAGE: f32 = 34.0;
const COMES_INTO_VIEW: f32 = 74.0;
const DRINKS: [(i32, f32); 2] = [(90, -0.24), (420, 0.22)];

pub(super) fn moving_at(d: &Danger) -> f32 {
    match d.course {
        Course::Rolls { speed, .. } => speed,
        Course::Falls => 0.0,
    }
}

pub(super) fn hurry(d: &mut Danger, times: f32) {
    if let Course::Rolls { speed, .. } = &mut d.course {
        *speed *= times;
    }
}

impl StreetLife {
    fn cast_name<'a>(&self, walker: &'a Walker) -> &'a str {
        let home = catalog().arena(self.arena);
        match (walker.thing.as_str(), home) {
            ("vendor", Some(home)) => &home.vendor,
            ("bird", Some(home)) => &home.bird,
            (name, _) => name,
        }
    }

    pub(super) fn begin(
        &mut self,
        trouble: Trouble,
        m: &mut Match,
        sounds: &mut Vec<&'static str>,
    ) {
        let way = if self.dice.next() % 2 == 0 { 1.0 } else { -1.0 };
        match trouble {
            Trouble::Rain => self.sky.turn(Weather::Rain, m),
            Trouble::Heat => self.sky.turn(Weather::Heat, m),
            Trouble::Wind => self.sky.turn(Weather::Wind { way }, m),
            _ => {}
        }
        if trouble.crosses_the_road() {
            sounds.push("danger");
        }
        let Some((parade, hero)) = catalog().life.get(trouble.key()).zip(hero(m)) else {
            return;
        };
        let snack = m.objects.pickups.first().map(|p| p.lane);
        let steals = matches!(trouble, Trouble::Dog | Trouble::Cat | Trouble::Monkey);
        let lane = snack.filter(|_| steals).unwrap_or(m.fighters[hero].lane);
        for walker in &parade.cast {
            let name = self.cast_name(walker);
            let Some(kind) = catalog().index(name) else {
                continue;
            };
            let Some(thing) = catalog().thing(kind) else {
                continue;
            };
            let reach = m.view_w * 0.5 + thing.half_width + OFFSTAGE;
            let center = m.stage.start_x;
            let course = Course::Rolls {
                speed: thing.speed * way,
                until: center + reach * way,
            };
            let lane = open_lane(m, lane + walker.lane);
            let warn = ROLL_WARNING + walker.after;
            let mut one = danger(kind, thing, course, center - reach * way, lane, warn);
            one.gentle |= walker.gentle;
            m.objects.threaten(one);
        }
    }

    pub(super) fn voices(&mut self, m: &Match, sounds: &mut Vec<&'static str>) {
        let edge = m.view_w * 0.5;
        for d in m
            .objects
            .dangers
            .iter()
            .filter(|d| d.warn == 0 && d.is_standing())
        {
            let Some(thing) = catalog().thing(d.kind) else {
                continue;
            };
            if (d.x - m.stage.start_x).abs() > edge {
                continue;
            }
            if thing.every > 0 && d.age % thing.every == 1 {
                if let Some(sound) = words::sound(&thing.sound) {
                    sounds.push(sound);
                }
            }
            let walked = d.age as f32 * moving_at(d).abs();
            let seen = COMES_INTO_VIEW + thing.half_width;
            if walked >= seen && walked - moving_at(d).abs() < seen && d.hold == 0 {
                self.cry(d, thing);
            }
        }
    }

    fn cry(&mut self, d: &Danger, thing: &Thing) {
        if let Some(text) = words::cry(catalog().name(d.kind)) {
            self.speech.add(Say {
                text,
                loud: true,
                x: d.x,
                lane: d.lane,
                tall: thing.height + d.altitude,
                age: 0,
                who: Some(d.kind),
            });
        }
    }

    pub(super) fn talk(&mut self, text: &'static str, kind: u16, x: f32, lane: f32) {
        let tall = catalog()
            .thing(kind)
            .map_or(80.0, |t| t.height + t.altitude);
        self.speech.add(Say {
            text,
            loud: false,
            x,
            lane,
            tall,
            age: 0,
            who: Some(kind),
        });
    }

    pub(super) fn carry_on(&mut self, m: &mut Match, sounds: &mut Vec<&'static str>) {
        match self.now {
            Some(Trouble::Vendor) => self.sell(m, sounds),
            Some(Trouble::Dog | Trouble::Cat | Trouble::Monkey) => self.snatch(m, sounds),
            Some(Trouble::Birds) => self.bombard(m),
            Some(Trouble::Quake) => self.rumble(m, sounds),
            Some(Trouble::Heat) => {
                for (at, across) in DRINKS {
                    if self.since == at {
                        let x = m.stage.start_x + across * m.view_w;
                        let lane = (m.lanes.far + m.lanes.near) * 0.5;
                        objects::drop_food(m, "coconut", x, lane);
                    }
                }
            }
            _ => {}
        }
    }
}

pub(super) fn kind_is(kind: u16, name: &str) -> bool {
    catalog().name(kind) == name
}

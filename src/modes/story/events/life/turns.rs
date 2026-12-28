use super::super::threats::{danger, ROLL_WARNING};
use super::super::{catalog, hero};
use super::acts::{hurry, kind_is, moving_at};
use super::{words, Say, StreetLife};
use crate::story::objects;
use ume_engine::matchs::Match;
use ume_engine::stage_objects::Course;

const STOP_TICKS: i32 = 270;
const SERVES_AT: i32 = 200;
const DROP_EVERY: i32 = 34;
const DROP_LEAD: f32 = 26.0;
const DROP_WARNING: i32 = 40;
const REACH: f32 = 20.0;
const QUAKES: [i32; 3] = [130, 330, 530];
const QUAKE_CUE: i32 = 34;
const QUAKE_HARM: f32 = 0.05;
const QUAKE_LIFT: f32 = 4.6;

impl StreetLife {
    pub(super) fn sell(&mut self, m: &mut Match, sounds: &mut Vec<&'static str>) {
        let Some(home) = catalog().arena(self.arena) else {
            return;
        };
        let Some(kind) = catalog().index(&home.vendor) else {
            return;
        };
        let center = m.stage.start_x;
        let Some(cart) = m.objects.dangers.iter_mut().find(|d| d.kind == kind) else {
            return;
        };
        let way = moving_at(cart).signum();
        let (x, lane) = (cart.x, cart.lane);
        if !self.acted && cart.sore == 0 && (x - center) * way > -70.0 {
            cart.hold = STOP_TICKS;
            self.acted = true;
            self.talk(words::pitch(&home.vendor), kind, x, lane);
            sounds.push("bell");
        } else if cart.hold == SERVES_AT {
            objects::drop_food(m, &home.treat, x + way * 62.0, lane);
            sounds.push("confirm");
        }
    }

    pub(super) fn snatch(&mut self, m: &mut Match, sounds: &mut Vec<&'static str>) {
        if self.pocket.is_some() {
            return;
        }
        let Some(kind) = self.now.and_then(|t| catalog().index(t.key())) else {
            return;
        };
        let objects = &mut m.objects;
        let Some(beast) = objects
            .dangers
            .iter_mut()
            .find(|d| d.kind == kind && d.warn == 0 && d.is_standing())
        else {
            return;
        };
        let Some(at) = objects
            .pickups
            .iter()
            .position(|p| (p.pos.x - beast.x).abs() < REACH && (p.lane - beast.lane).abs() < REACH)
        else {
            return;
        };
        self.pocket = Some(objects.pickups.remove(at).spec);
        hurry(beast, 1.35);
        let (x, lane) = (beast.x, beast.lane);
        self.talk(words::caught(kind_is(kind, "monkey")), kind, x, lane);
        sounds.push("tick");
    }

    pub(super) fn bombard(&mut self, m: &mut Match) {
        if self.since < ROLL_WARNING || self.since % DROP_EVERY != 0 {
            return;
        }
        let home = catalog().arena(self.arena);
        let Some(bird) = home.and_then(|a| catalog().index(&a.bird)) else {
            return;
        };
        let Some(kind) = catalog().index("dropping") else {
            return;
        };
        let Some(thing) = catalog().thing(kind) else {
            return;
        };
        let edge = m.view_w * 0.46;
        let center = m.stage.start_x;
        let flying: Vec<(f32, f32)> = m
            .objects
            .dangers
            .iter()
            .filter(|d| d.kind == bird && d.warn == 0)
            .map(|d| (d.x + moving_at(d) * DROP_LEAD, d.lane))
            .filter(|(x, _)| (x - center).abs() < edge)
            .collect();
        if flying.is_empty() {
            return;
        }
        let (x, lane) = flying[self.dice.next() as usize % flying.len()];
        let mark = danger(kind, thing, Course::Falls, x, lane, DROP_WARNING);
        m.objects.threaten(mark);
    }

    pub(super) fn rumble(&mut self, m: &mut Match, sounds: &mut Vec<&'static str>) {
        for at in QUAKES {
            if self.since == at - QUAKE_CUE {
                let Some(hero) = hero(m).map(|i| &m.fighters[i]) else {
                    return;
                };
                self.speech.add(Say {
                    text: words::jump(),
                    loud: true,
                    x: hero.pos.x,
                    lane: hero.lane,
                    tall: 96.0,
                    age: 0,
                    who: None,
                });
                sounds.push("quake");
            }
            if self.since == at {
                m.quake(QUAKE_HARM, QUAKE_LIFT);
            }
        }
    }
}

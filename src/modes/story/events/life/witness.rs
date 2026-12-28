use super::super::catalog;
use super::acts::{hurry, kind_is};
use super::{words, Say, StreetLife};
use crate::story::objects;
use ume_engine::matchs::Match;
use ume_engine::stage_objects::ObjectEvent;

const HURRY: f32 = 3.0;
const LUCK: f32 = 0.15;
const DISGUST: f32 = 0.03;

impl StreetLife {
    pub(super) fn witness(&mut self, m: &mut Match, sounds: &mut Vec<&'static str>) {
        for at in 0..m.objects.events.len() {
            match m.objects.events[at] {
                ObjectEvent::DangerStruck {
                    kind,
                    x,
                    lane,
                    downed,
                    ..
                } => self.struck(m, kind, (x, lane), downed),
                ObjectEvent::DangerHit { kind, fighter, .. } if kind_is(kind, "dropping") => {
                    self.splat(m, fighter);
                    sounds.push("splat");
                }
                _ => {}
            }
        }
    }

    fn struck(&mut self, m: &mut Match, kind: u16, (x, lane): (f32, f32), downed: bool) {
        let Some(thing) = catalog().thing(kind) else {
            return;
        };
        if let Some(text) = words::complaint(catalog().name(kind), downed) {
            self.talk(text, kind, x, lane);
        }
        if !downed {
            self.acted = true;
            if let Some(d) = m.objects.dangers.iter_mut().find(|d| d.kind == kind) {
                hurry(d, HURRY);
            }
            return;
        }
        for (k, food) in thing.drops.iter().enumerate() {
            let spread = (k as f32 - (thing.drops.len() - 1) as f32 * 0.5) * 30.0;
            objects::drop_food(m, food, x + spread, lane);
        }
        if let Some(spec) = self.pocket.take().filter(|_| kind_is(kind, "monkey")) {
            objects::drop_spec(m, spec, x + 20.0, lane);
        }
    }

    fn splat(&mut self, m: &mut Match, fighter: u32) {
        let Some(f) = m.fighters.iter_mut().find(|f| f.id == fighter) else {
            return;
        };
        let (text, x, lane) = if f.side == 0 {
            f.add_power_local(f.power_max * LUCK);
            (words::lucky(), f.pos.x, f.lane)
        } else {
            f.life = (f.life - f.life_max * DISGUST).max(1.0);
            f.hit_shake = f.hit_shake.max(24);
            (words::disgusted(), f.pos.x, f.lane)
        };
        self.speech.add(Say {
            text,
            loud: true,
            x,
            lane,
            tall: 92.0,
            age: 0,
            who: None,
        });
    }
}

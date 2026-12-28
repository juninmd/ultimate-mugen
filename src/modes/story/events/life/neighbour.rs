use super::super::{catalog, hero, threats::danger};
use super::{words, Say, StreetLife, Trouble};
use crate::story::objects;
use ume_engine::matchs::Match;
use ume_engine::stage_objects::{Course, Danger};

const NEIGHBOUR: &str = "neighbour";
const SEAT: f32 = 0.33;
const BEHIND_THE_ROAD: f32 = 3.0;
const CLOSE: f32 = 78.0;
const HURT: f32 = 0.75;
const STAYS: i32 = i32::MAX / 2;
const TALL: f32 = 104.0;

fn seated(m: &Match) -> Option<&Danger> {
    let kind = catalog().index(NEIGHBOUR)?;
    let half = m.view_w * 0.5;
    m.objects
        .dangers
        .iter()
        .find(|d| d.kind == kind && (d.x - m.camera.x).abs() < half)
}

impl StreetLife {
    pub(super) fn welcome(&mut self, m: &mut Match) {
        let Some(kind) = catalog().index(NEIGHBOUR) else {
            return;
        };
        m.objects.dangers.retain(|d| d.kind != kind);
        let Some(thing) = catalog().thing(kind).filter(|_| self.hosts) else {
            return;
        };
        let x = m.stage.start_x + m.view_w * SEAT;
        let course = Course::Rolls {
            speed: 1.0,
            until: x + 1.0,
        };
        let lane = m.lanes.far - BEHIND_THE_ROAD;
        let mut guest = danger(kind, thing, course, x, lane, 1);
        guest.hold = STAYS;
        m.objects.threaten(guest);
    }

    fn neighbour_says(&mut self, m: &Match, text: &'static str) {
        let Some(friend) = seated(m) else { return };
        self.speech.add(Say {
            text,
            loud: false,
            x: friend.x,
            lane: friend.lane,
            tall: TALL,
            age: 0,
            who: Some(friend.kind),
        });
    }

    pub(super) fn forecast(&mut self, trouble: Trouble, m: &Match) {
        self.neighbour_says(m, words::forecast(trouble));
    }

    pub(super) fn visit(&mut self, m: &mut Match, sounds: &mut Vec<&'static str>) {
        if self.shared {
            return;
        }
        let Some((x, lane)) = seated(m).map(|d| (d.x, d.lane)) else {
            return;
        };
        let Some(hero) = hero(m).map(|i| &m.fighters[i]) else {
            return;
        };
        let middle = (m.lanes.far + m.lanes.near) * 0.5;
        let near = (hero.pos.x - x).abs() < CLOSE && hero.lane < middle && hero.pos.y == 0.0;
        if !near || hero.life > hero.life_max * HURT {
            return;
        }
        self.shared = true;
        objects::drop_food(m, "coffee", x - CLOSE * 0.6, lane + 10.0);
        self.neighbour_says(m, words::shares());
        sounds.push("confirm");
    }
}

use super::{hero, words, Kind, StreetEvents};
use crate::session::Pilot;
use crate::story::objects;
use std::sync::Arc;
use ume_engine::ai::Ai;
use ume_engine::chardef::CharDef;
use ume_engine::fighter::V2;
use ume_engine::matchs::Match;

const CROWD: usize = 5;
const AMBUSH_CLOCK: i32 = 80;
const BACKUP_SOONEST: i32 = 90;
const BACKUP_LATEST: i32 = 420;
const RIVAL_CLOCK: i32 = 110;
const ROOF: f32 = -124.0;
const EXTRA_LIFE: f32 = 0.8;
const RIVAL_LIFE: f32 = 0.5;
const RIVAL_FLEES: f32 = 0.45;
const ALLY_LIFE: f32 = 0.45;
const ALLY_LEVEL: i32 = 5;

struct Entrance {
    side: usize,
    level: i32,
    palette: i32,
    x: f32,
    y: f32,
    lane: f32,
    life: f32,
}

fn enter(m: &mut Match, pilots: &mut Vec<Pilot>, def: Arc<CharDef>, at: Entrance) -> u32 {
    let index = m.add_player(def.clone(), at.side, at.level, at.palette);
    pilots.push(Pilot::Cpu(Ai::new(at.level, 71 + index as u32)));
    let f = &mut m.fighters[index];
    f.pos = V2 { x: at.x, y: at.y };
    f.vel = V2::default();
    f.facing = if at.side == 0 { 1.0 } else { -1.0 };
    f.lane = at.lane;
    f.life_max = at.life.max(1.0);
    f.life = f.life_max;
    f.alive = true;
    m.team_simul = true;
    m.change_state(index, if at.y < 0.0 { 50 } else { 0 }, def);
    m.fighters[index].ctrl = true;
    m.fighters[index].id
}

fn standing_foes(m: &Match) -> usize {
    m.roots().filter(|f| f.side == 1 && f.alive).count()
}

impl StreetEvents {
    fn call(&mut self, m: &mut Match, pilots: &mut Vec<Pilot>, spots: &[(f32, f32)]) -> usize {
        let models: Vec<(Arc<CharDef>, f32)> = m
            .roots()
            .filter(|f| f.side == 1 && Some(f.id) != self.guest_id)
            .map(|f| (f.def.clone(), f.life_max))
            .collect();
        let room = CROWD.saturating_sub(standing_foes(m)).min(spots.len());
        for (k, &(x, y)) in spots.iter().take(room).enumerate() {
            let Some((def, life)) = models.get(k % models.len().max(1)).cloned() else {
                return k;
            };
            let lane =
                m.lanes.far + (m.lanes.near - m.lanes.far) * if k % 2 == 0 { 0.2 } else { 0.8 };
            let level = (self.setup.level - 1).max(1);
            enter(
                m,
                pilots,
                def,
                Entrance {
                    side: 1,
                    level,
                    palette: 2,
                    x,
                    y,
                    lane,
                    life: life * EXTRA_LIFE,
                },
            );
        }
        room
    }

    pub(super) fn ambush(
        &mut self,
        m: &mut Match,
        pilots: &mut Vec<Pilot>,
        sounds: &mut Vec<&'static str>,
    ) {
        let Some(hero) = hero(m).filter(|_| !self.joined && self.clock >= AMBUSH_CLOCK) else {
            return;
        };
        self.joined = true;
        let x = m.fighters[hero].pos.x;
        if self.call(m, pilots, &[(x - 70.0, ROOF), (x + 62.0, ROOF - 34.0)]) > 0 {
            self.tell(words::label(Kind::Ambush), words::dropped_in().to_string());
            sounds.push("guardbreak");
        }
    }

    pub(super) fn reinforce(
        &mut self,
        m: &mut Match,
        pilots: &mut Vec<Pilot>,
        sounds: &mut Vec<&'static str>,
    ) {
        let due =
            self.clock >= BACKUP_SOONEST && (standing_foes(m) <= 1 || self.clock > BACKUP_LATEST);
        if self.joined || !due {
            return;
        }
        self.joined = true;
        let edge = m.stage.start_x + m.view_w * 0.5;
        if self.call(m, pilots, &[(edge + 30.0, 0.0), (edge + 66.0, 0.0)]) > 0 {
            self.tell(words::label(Kind::Reinforce), words::backup().to_string());
            sounds.push("guardbreak");
        }
    }

    fn invite(&mut self, m: &mut Match, pilots: &mut Vec<Pilot>, at: Entrance) {
        let Some(guest) = self.setup.guest.clone() else {
            return;
        };
        self.guest_id = Some(enter(m, pilots, guest.def, at));
    }

    pub(super) fn captive(
        &mut self,
        m: &mut Match,
        pilots: &mut Vec<Pilot>,
        sounds: &mut Vec<&'static str>,
    ) {
        if !self.joined || self.guest_id.is_some() {
            return;
        }
        let Some((x, lane)) = self
            .object
            .and_then(|i| m.objects.breakables.get(i))
            .map(|b| (b.x, b.lane))
        else {
            return;
        };
        let life = hero(m).map_or(1000.0, |i| m.fighters[i].life_max) * ALLY_LIFE;
        self.invite(
            m,
            pilots,
            Entrance {
                side: 0,
                level: ALLY_LEVEL,
                palette: 1,
                x,
                y: 0.0,
                lane,
                life,
            },
        );
        self.tell(
            words::label(Kind::Captive),
            words::helped(self.guest_name()),
        );
        sounds.push("win");
    }

    pub(super) fn rival(
        &mut self,
        m: &mut Match,
        pilots: &mut Vec<Pilot>,
        sounds: &mut Vec<&'static str>,
    ) {
        let Some(id) = self.guest_id else {
            if self.clock >= RIVAL_CLOCK {
                let x = m.stage.start_x + m.view_w * 0.3;
                let life = hero(m).map_or(1000.0, |i| m.fighters[i].life_max) * RIVAL_LIFE;
                let lane = (m.lanes.far + m.lanes.near) * 0.5;
                let level = self.setup.level;
                self.invite(
                    m,
                    pilots,
                    Entrance {
                        side: 1,
                        level,
                        palette: 1,
                        x,
                        y: ROOF,
                        lane,
                        life,
                    },
                );
                self.tell(words::label(Kind::Rival), words::arrived(self.guest_name()));
                sounds.push("guardbreak");
            }
            return;
        };
        let Some(i) = m.idx(id).filter(|_| !self.joined) else {
            return;
        };
        let f = &mut m.fighters[i];
        if f.life > f.life_max * RIVAL_FLEES {
            return;
        }
        self.joined = true;
        f.life = 0.0;
        f.alive = false;
        f.destroyed = true;
        f.ikemen.standby = true;
        f.hitdef_active = false;
        let (x, lane) = (f.pos.x, f.lane);
        m.explods.retain(|e| e.owner != id);
        objects::drop_food(m, "roast", x, lane);
        self.tell(words::label(Kind::Rival), words::fled(self.guest_name()));
        sounds.push("perfect");
    }

    pub(super) fn keep_the_ally_honest(&mut self, m: &mut Match) {
        let fallen = hero(m).is_some_and(|i| !m.fighters[i].alive || m.fighters[i].life <= 0.0);
        let Some(i) = self.guest_id.filter(|_| fallen).and_then(|id| m.idx(id)) else {
            return;
        };
        if m.fighters[i].side == 0 {
            m.fighters[i].life = 0.0;
            m.fighters[i].alive = false;
        }
    }

    pub fn dismiss(&mut self, m: &mut Match, pilots: &mut [Pilot]) {
        if let Some(slot) = pilots.iter().position(|p| matches!(p, Pilot::Human(0))) {
            pilots.swap(0, slot);
        }
        if let Some(id) = self.guest_id.take() {
            m.fighters.retain(|f| f.id != id && f.root != id);
        }
    }
}

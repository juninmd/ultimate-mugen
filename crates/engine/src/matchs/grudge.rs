use super::*;
use crate::stage_objects::MAX_DANGERS;

pub const ENGINE_STATE_GRUDGE: i32 = 19905;
pub const GRUDGE_WINDUP: i32 = 48;
pub const GRUDGE_LEVELS: u8 = 5;
const FIRST_WAIT: i32 = 200;
const WAIT: i32 = 460;
const WAIT_LESS_PER_LEVEL: i32 = 45;
const RETRY: i32 = 40;
const LAST_BREATH_LIFE: f32 = 0.3;
const STEP_MIN_DISTANCE: f32 = 76.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Technique {
    Wave,
    ShadowStep,
    Rain,
    LastBreath,
}

pub const TECHNIQUES: [Technique; 4] = [
    Technique::Wave,
    Technique::ShadowStep,
    Technique::Rain,
    Technique::LastBreath,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GrudgeRule {
    pub first: u8,
    pub level: u8,
}

impl GrudgeRule {
    pub fn new(first: u8, level: u8) -> GrudgeRule {
        GrudgeRule {
            first: first % TECHNIQUES.len() as u8,
            level: level.clamp(1, GRUDGE_LEVELS),
        }
    }

    pub fn technique(&self, order: usize) -> Technique {
        TECHNIQUES[(self.first as usize + order) % TECHNIQUES.len()]
    }

    pub fn known(&self) -> usize {
        (self.level as usize).min(TECHNIQUES.len())
    }

    pub fn knows(&self, technique: Technique) -> bool {
        (0..self.known()).any(|order| self.technique(order) == technique)
    }

    pub fn attack(&self) -> f32 {
        1.05 + 0.05 * self.level as f32
    }

    pub fn life(&self) -> f32 {
        1.1 + 0.08 * self.level as f32
    }

    fn wait(&self) -> i32 {
        WAIT - WAIT_LESS_PER_LEVEL * self.level as i32
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grudge {
    pub id: u32,
    pub rule: GrudgeRule,
    pub winding: Option<Technique>,
    pub age: i32,
    wait: i32,
    turn: usize,
    breathed: bool,
}

impl Match {
    pub fn bear_grudge(&mut self, i: usize, rule: GrudgeRule) {
        let Some(f) = self.fighters.get_mut(i) else {
            return;
        };
        f.attack_mul *= rule.attack();
        f.life_max *= rule.life();
        f.life *= rule.life();
        f.ikemen.red_life = f.life;
        self.objects.dangers.reserve(MAX_DANGERS);
        self.grudge = Some(Grudge {
            id: f.id,
            rule,
            winding: None,
            age: 0,
            wait: FIRST_WAIT,
            turn: 0,
            breathed: false,
        });
    }

    pub fn grudge_index(&self) -> Option<usize> {
        self.grudge.and_then(|grudge| self.idx(grudge.id))
    }

    pub(super) fn grudge_step(&mut self) {
        let Some(mut grudge) = self.grudge else {
            return;
        };
        let Some(i) = self.idx(grudge.id) else { return };
        if self.pause.is_some() {
            return;
        }
        grudge.age = grudge.age.saturating_add(1);
        self.grudge = Some(grudge);
        let f = &self.fighters[i];
        let fit = self.round_state == 2 && f.alive && f.life > 0.0;
        if let Some(technique) = grudge.winding {
            if !fit || f.state_no != ENGINE_STATE_GRUDGE {
                grudge.winding = None;
                grudge.wait = grudge.rule.wait();
                self.grudge = Some(grudge);
                if fit {
                    self.events.push(Event::Grudge {
                        fighter: grudge.id,
                        technique,
                        moment: GrudgeMoment::Broken,
                    });
                } else if self.fighters[i].state_no == ENGINE_STATE_GRUDGE {
                    self.stand_free(i);
                }
            } else if f.state_time >= GRUDGE_WINDUP {
                grudge.winding = None;
                grudge.wait = grudge.rule.wait();
                self.grudge = Some(grudge);
                self.stand_free(i);
                self.unleash_grudge(i, technique, grudge.rule);
                self.events.push(Event::Grudge {
                    fighter: grudge.id,
                    technique,
                    moment: GrudgeMoment::Loosed,
                });
            }
            return;
        }
        if !fit {
            return;
        }
        grudge.wait -= 1;
        let ready = f.ctrl && f.state_type == 'S' && f.move_type == 'I' && f.pos.y >= 0.0;
        let dying = f.life <= f.life_max * LAST_BREATH_LIFE
            && !grudge.breathed
            && grudge.rule.knows(Technique::LastBreath);
        if ready && (dying || grudge.wait <= 0) {
            match self.next_grudge(i, &mut grudge, dying) {
                Some(technique) => {
                    grudge.winding = Some(technique);
                    grudge.breathed |= technique == Technique::LastBreath;
                    self.wind_up(i);
                    self.events.push(Event::Grudge {
                        fighter: grudge.id,
                        technique,
                        moment: GrudgeMoment::Winding,
                    });
                }
                None => grudge.wait = RETRY,
            }
        }
        self.grudge = Some(grudge);
    }

    fn next_grudge(&self, i: usize, grudge: &mut Grudge, dying: bool) -> Option<Technique> {
        if dying {
            return Some(Technique::LastBreath);
        }
        let away = self
            .grudge_target(i)
            .map(|t| (self.fighters[t].pos.x - self.fighters[i].pos.x).abs())?;
        for _ in 0..grudge.rule.known() {
            let technique = grudge.rule.technique(grudge.turn % grudge.rule.known());
            grudge.turn += 1;
            let fits = match technique {
                Technique::LastBreath => false,
                Technique::ShadowStep => away >= STEP_MIN_DISTANCE,
                Technique::Wave | Technique::Rain => true,
            };
            if fits {
                return Some(technique);
            }
        }
        None
    }

    pub(super) fn grudge_target(&self, i: usize) -> Option<usize> {
        let (x, side) = (self.fighters[i].pos.x, self.fighters[i].side);
        let away = |f: &Fighter| (f.pos.x - x).abs();
        let rivals = self.fighters.iter().enumerate().filter(|(_, f)| {
            !f.is_helper && !f.destroyed && !f.ikemen.standby && f.alive && f.side != side
        });
        rivals
            .min_by(|(_, a), (_, b)| away(a).total_cmp(&away(b)))
            .map(|(at, _)| at)
    }

    fn wind_up(&mut self, i: usize) {
        if let Some(target) = self.grudge_target(i) {
            let toward = self.fighters[target].pos.x - self.fighters[i].pos.x;
            self.fighters[i].facing = if toward < 0.0 { -1.0 } else { 1.0 };
        }
        self.change_engine_state(i, ENGINE_STATE_GRUDGE);
        let f = &mut self.fighters[i];
        f.ctrl = false;
        f.vel = V2::default();
    }

    fn stand_free(&mut self, i: usize) {
        let own = self.fighters[i].def.clone();
        self.change_state(i, 0, own);
        self.fighters[i].ctrl = true;
    }
}

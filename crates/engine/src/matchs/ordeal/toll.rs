use super::*;

pub const MAX_BELLS: usize = 3;
pub const BELL_STEP: f32 = super::ARENA_HALF_WIDTH;
pub const BELL_REST: i32 = 480;
pub const PARRY_TICKS: i32 = 16;
pub const TOLL_REST: i32 = 720;
pub const WAKE_TICKS: i32 = 40;
const FIRST_TOLL: i32 = 540;
const BELL_REACH: f32 = 70.0;
const DRAW_TICKS: i32 = 84;
const DRAW_WAVER: f32 = 56.0;
const BREATH: i32 = 90;
const MAX_BODIES: usize = 8;
const LOOSE: i32 = -1;
const HARM: f32 = 0.12;
const GRAZE: f32 = 0.04;
const THROW: [f32; 2] = [5.2, -6.4];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bell {
    pub x: f32,
    pub rest: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Duel {
    pub left: i32,
    pub ticks: i32,
    grips: [i32; MAX_BODIES],
}

impl Duel {
    pub fn drawn(&self) -> f32 {
        1.0 - self.left as f32 / self.ticks.max(1) as f32
    }

    pub fn spent(&self, slot: usize) -> bool {
        self.grips
            .get(slot)
            .is_some_and(|&grip| grip == LOOSE || grip > PARRY_TICKS)
    }

    fn feel(&mut self, slot: usize, held: bool) {
        let Some(grip) = self.grips.get_mut(slot) else {
            return;
        };
        *grip = match *grip {
            0 if held => self.left,
            0 => 0,
            _ if !held => LOOSE,
            at => at,
        };
    }

    fn parries(&self, slot: usize) -> bool {
        self.grips
            .get(slot)
            .is_some_and(|grip| (1..=PARRY_TICKS).contains(grip))
    }

    fn braced(&self, slot: usize) -> bool {
        self.grips.get(slot).is_some_and(|&grip| grip > PARRY_TICKS)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Toll {
    bells: [Bell; MAX_BELLS],
    pub duel: Option<Duel>,
    pub wake: i32,
    rest: i32,
    hung: bool,
}

impl Toll {
    pub(super) fn of(rite: Rite) -> Self {
        let mut toll = Toll {
            hung: rite == Rite::Toll,
            rest: FIRST_TOLL,
            ..Toll::default()
        };
        for (slot, bell) in toll.bells.iter_mut().enumerate() {
            bell.x = (slot as f32 - (MAX_BELLS - 1) as f32 / 2.0) * BELL_STEP;
        }
        toll
    }

    pub fn bells(&self) -> &[Bell] {
        if self.hung {
            &self.bells
        } else {
            &[]
        }
    }
}

impl Match {
    pub(super) fn step_toll(&mut self, ordeal: &mut Ordeal, villain: usize) {
        if !ordeal.toll.hung || self.round_state != 2 {
            return;
        }
        ordeal.toll.wake = (ordeal.toll.wake - 1).max(0);
        for bell in ordeal.toll.bells.iter_mut() {
            bell.rest = (bell.rest - 1).max(0);
        }
        if ordeal.crack > 0 || ordeal.recoil > 0 || !self.fighters[villain].alive {
            ordeal.toll.duel = None;
            ordeal.toll.rest = ordeal.toll.rest.max(TOLL_REST / 2);
            return;
        }
        match ordeal.toll.duel.take() {
            Some(duel) => self.step_duel(ordeal, duel, villain),
            None => self.await_toll(ordeal, villain),
        }
    }

    fn await_toll(&mut self, ordeal: &mut Ordeal, villain: usize) {
        ordeal.toll.rest -= 1;
        let struck =
            ordeal.toll.bells.iter().position(|bell| {
                bell.rest == 0 && self.strikes_beside(bell.x, BELL_REACH, villain)
            });
        let x = match struck {
            Some(slot) => {
                ordeal.toll.bells[slot].rest = BELL_REST;
                ordeal.toll.bells[slot].x
            }
            None if ordeal.toll.rest <= 0 && self.fighters[villain].ctrl => {
                self.fighters[villain].pos.x
            }
            None => return,
        };
        let ticks = DRAW_TICKS + (self.random() * DRAW_WAVER) as i32;
        ordeal.perils = Default::default();
        ordeal.toll.rest = TOLL_REST;
        ordeal.toll.duel = Some(Duel {
            left: ticks,
            ticks,
            grips: [0; MAX_BODIES],
        });
        self.regain_control(villain);
        self.events.push(Event::Ordeal(OrdealEvent::Rung { x }));
    }

    fn step_duel(&mut self, ordeal: &mut Ordeal, mut duel: Duel, villain: usize) {
        for i in 0..self.fighters.len().min(MAX_BODIES) {
            let held = self.wants_guard(i, self.has_command(i, "holdback"));
            duel.feel(i, held);
        }
        duel.left -= 1;
        if duel.left > 0 {
            ordeal.toll.duel = Some(duel);
            return;
        }
        ordeal.rest = ordeal.rest.max(BREATH);
        ordeal.toll.wake = WAKE_TICKS;
        let x = self.fighters[villain].pos.x;
        self.events.push(Event::Ordeal(OrdealEvent::Cut { x }));
        self.shake_with_dir(12, 10.0, 3.0, 0.0, 0);
        let mut turned = false;
        for i in 0..self.fighters.len() {
            if self.stands_against(i, villain) {
                turned |= self.meet_cut(&duel, i, x);
            }
        }
        if turned {
            self.crack_open(ordeal, villain);
        }
    }

    fn meet_cut(&mut self, duel: &Duel, i: usize, from: f32) -> bool {
        let f = &self.fighters[i];
        let (fighter, x) = (f.id, f.pos.x);
        if duel.parries(i) {
            self.events
                .push(Event::Ordeal(OrdealEvent::Parried { fighter, x }));
            return true;
        }
        if f.unhittable > 0 || f.move_type == 'H' || f.state_type == 'L' {
            return false;
        }
        let braced = duel.braced(i);
        let f = &mut self.fighters[i];
        let harm = if braced { GRAZE } else { HARM };
        f.life = (f.life - f.life_max * harm).max(f.life.min(1.0));
        if !braced {
            f.bind = None;
            let push = if x < from { -f.facing } else { f.facing };
            self.launch_fighter(i, push * THROW[0], THROW[1]);
        }
        self.events
            .push(Event::Ordeal(OrdealEvent::Slashed { fighter, x, braced }));
        false
    }

    pub(crate) fn awaits_cut(&self, i: usize) -> bool {
        self.ordeal
            .as_ref()
            .is_some_and(|ordeal| ordeal.toll.duel.is_some() && ordeal.id != self.fighters[i].id)
    }
}

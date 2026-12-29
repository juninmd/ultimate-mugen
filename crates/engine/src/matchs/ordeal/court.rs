use super::*;

mod chandelier;
mod horde;
mod unfazed;

pub use chandelier::{Chandelier, CHANDELIER_FALL, CHANDELIER_REST, CHANDELIER_STEP};
pub use horde::ORDER_TICKS;

pub const MAX_GUARDS: usize = 8;
pub const MAX_CHANDELIERS: usize = 4;
const WAVES: [[u8; 3]; 2] = [[3, 4, 5], [4, 5, 6]];
const HEAVY_FROM: u8 = 2;
const CORPSE_TICKS: i32 = 84;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Post {
    #[default]
    Benched,
    Fighting,
    Down(i32),
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Guard {
    id: u32,
    heavy: bool,
    post: Post,
    attack: i32,
    breath: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Court {
    guards: [Guard; MAX_GUARDS],
    count: usize,
    chandeliers: [Chandelier; MAX_CHANDELIERS],
    pub wave: u8,
    pub order: i32,
    pub fallen: u32,
    sizes: [u8; 3],
    owed: u8,
    gate: i32,
}

impl Court {
    fn roll(&self) -> &[Guard] {
        &self.guards[..self.count]
    }

    pub fn sits(&self) -> bool {
        self.count > 0
    }

    pub fn total(&self) -> u32 {
        self.sizes.iter().map(|&size| u32::from(size)).sum()
    }

    pub fn left(&self) -> u32 {
        self.total() - self.fallen
    }

    pub fn waves(&self) -> u8 {
        self.sizes.len() as u8
    }

    pub fn fighting(&self) -> usize {
        let fighting = |guard: &&Guard| guard.post == Post::Fighting;
        self.roll().iter().filter(fighting).count()
    }

    pub fn chandeliers(&self) -> &[Chandelier] {
        if self.sits() {
            &self.chandeliers
        } else {
            &[]
        }
    }

    pub fn fields(&self, id: u32) -> bool {
        let same = |guard: &Guard| guard.id == id && guard.post == Post::Fighting;
        self.roll().iter().any(same)
    }

    pub(crate) fn holds_back(&self, id: u32) -> Option<usize> {
        let slot = self.roll().iter().position(|guard| guard.id == id)?;
        (self.guards[slot].attack == 0).then_some(slot)
    }

    pub fn waits(&self, id: u32) -> bool {
        self.holds_back(id).is_some()
    }

    fn recruit(&self) -> Option<usize> {
        let free = |heavy: bool| {
            let wanted = move |guard: &Guard| guard.post == Post::Benched && guard.heavy == heavy;
            self.roll().iter().position(wanted)
        };
        let closes_the_wave = self.owed == 1 && self.wave >= HEAVY_FROM;
        let light_guards = self.roll().iter().any(|guard| !guard.heavy);
        if closes_the_wave || !light_guards {
            free(true).or_else(|| free(false))
        } else {
            free(false)
        }
    }
}

impl Match {
    pub fn holds_court(&self) -> bool {
        let court = |ordeal: &Ordeal| ordeal.rite == Rite::Court;
        self.ordeal.as_ref().is_some_and(court)
    }

    pub(super) fn guards_of(&self, villain: usize) -> impl Iterator<Item = usize> + '_ {
        let side = self.fighters[villain].side;
        (0..self.fighters.len()).filter(move |&i| {
            let f = &self.fighters[i];
            i != villain && !f.is_helper && f.side == side
        })
    }

    pub(super) fn muster_court(&mut self) {
        let Some(villain) = self
            .ordeal
            .as_ref()
            .filter(|ordeal| ordeal.rite == Rite::Court)
            .and_then(|ordeal| self.idx(ordeal.id))
        else {
            return;
        };
        let mut court = Court {
            sizes: WAVES[(self.round_no.max(1) as usize - 1).min(WAVES.len() - 1)],
            ..Court::default()
        };
        for i in self.guards_of(villain).take(MAX_GUARDS) {
            court.guards[court.count].id = self.fighters[i].id;
            court.count += 1;
        }
        if court.count > 1 {
            court.guards[court.count - 1].heavy = true;
        }
        for (slot, chandelier) in court.chandeliers.iter_mut().enumerate() {
            chandelier.x = (slot as f32 - (MAX_CHANDELIERS - 1) as f32 / 2.0) * CHANDELIER_STEP;
        }
        for guard in court.roll() {
            if let Some(i) = self.idx(guard.id) {
                self.fighters[i].life_bars = 1;
            }
        }
        if let Some(ordeal) = self.ordeal.as_mut() {
            ordeal.court = court;
        }
        if let Some(ordeal) = self.ordeal.take() {
            self.seat_court(&ordeal, villain);
            self.ordeal = Some(ordeal);
        }
    }

    pub(super) fn seat_court(&mut self, ordeal: &Ordeal, villain: usize) {
        if !ordeal.court.sits() {
            return;
        }
        self.bench(villain);
        let throne = &mut self.fighters[villain];
        throne.pos = V2::default();
        for guard in ordeal.court.roll() {
            if let Some(i) = self.idx(guard.id).filter(|_| guard.post == Post::Benched) {
                self.bench(i);
            }
        }
    }

    fn bench(&mut self, i: usize) {
        let f = &mut self.fighters[i];
        f.ikemen.standby = true;
        f.asserts |= asf::INVISIBLE | asf::NOSHADOW | asf::NOINPUT;
        f.vel = V2::default();
        f.hitdef_active = false;
    }

    pub(super) fn step_court(&mut self, ordeal: &mut Ordeal, villain: usize) {
        if !ordeal.court.sits() || self.round_state != 2 || !self.fighters[villain].alive {
            return;
        }
        self.count_the_fallen(ordeal, villain);
        if ordeal.court.left() == 0 {
            self.fighters[villain].life = 0.0;
            for i in 0..ordeal.court.count {
                if let Some(i) = self.idx(ordeal.court.guards[i].id) {
                    self.fighters[i].life = 0.0;
                }
            }
            return;
        }
        self.send_waves(&mut ordeal.court);
        self.pick_attackers(&mut ordeal.court, villain);
        self.drop_chandeliers(&mut ordeal.court, villain);
    }

    fn count_the_fallen(&mut self, ordeal: &mut Ordeal, villain: usize) {
        let court = &mut ordeal.court;
        for slot in 0..court.count {
            let Some(i) = self.idx(court.guards[slot].id) else {
                continue;
            };
            let f = &mut self.fighters[i];
            f.power = 0.0;
            match court.guards[slot].post {
                Post::Fighting if f.life <= 0.0 || !f.alive => {
                    f.life = 0.0;
                    let x = f.pos.x;
                    court.guards[slot].post = Post::Down(CORPSE_TICKS);
                    court.fallen += 1;
                    let left = court.left();
                    self.events
                        .push(Event::Ordeal(OrdealEvent::Felled { x, left }));
                }
                Post::Down(0) => court.guards[slot].post = Post::Benched,
                Post::Down(ticks) => court.guards[slot].post = Post::Down(ticks - 1),
                _ => {}
            }
        }
        let share = court.left() as f32 / court.total().max(1) as f32;
        let f = &mut self.fighters[villain];
        ordeal.life = (f.life_max * share).round().max(1.0);
        f.life = ordeal.life;
    }
}

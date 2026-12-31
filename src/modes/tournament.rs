pub const ENTRANTS: usize = 8;
pub const ROUNDS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Eliminated,
    Champion,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bracket {
    pub rounds: Vec<Vec<Option<usize>>>,
    pub stages: Vec<usize>,
    pub round: usize,
    pub phase: Phase,
    pub base_ai: i32,
    alive: bool,
    power: Vec<f32>,
    seed: u64,
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0.max(1);
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn unit(&mut self) -> f32 {
        (self.next() % 10_000) as f32 / 10_000.0
    }
}

impl Bracket {
    pub fn new(
        player: usize,
        pool: &[usize],
        stage_count: usize,
        base_ai: i32,
        seed: u64,
        power: impl Fn(usize) -> f32,
    ) -> Self {
        let mut rng = Rng(seed ^ 0x2545_f491_4f6c_dd1d);
        let mut others: Vec<usize> = pool.iter().copied().filter(|&i| i != player).collect();
        if others.is_empty() {
            others.push(player);
        }
        for i in (1..others.len()).rev() {
            others.swap(i, (rng.next() as usize) % (i + 1));
        }
        let mut entrants = vec![player];
        entrants.extend((0..ENTRANTS - 1).map(|k| others[k % others.len()]));
        let top = entrants.iter().copied().max().unwrap_or(0);
        let mut strength = vec![1.0; top + 1];
        for &i in &entrants {
            strength[i] = power(i).max(0.1);
        }
        let stages = (0..ROUNDS)
            .map(|_| (rng.next() as usize) % stage_count.max(1))
            .collect();
        let mut rounds = vec![entrants.into_iter().map(Some).collect::<Vec<_>>()];
        for r in 1..=ROUNDS {
            rounds.push(vec![None; ENTRANTS >> r]);
        }
        Self {
            rounds,
            stages,
            round: 0,
            phase: Phase::Ready,
            base_ai,
            alive: true,
            power: strength,
            seed: rng.0,
        }
    }

    pub fn player(&self) -> usize {
        self.rounds[0][0].unwrap_or(0)
    }

    pub fn foe(&self) -> Option<usize> {
        self.rounds.get(self.round)?.get(1).copied().flatten()
    }

    pub fn stage(&self) -> usize {
        self.stages.get(self.round).copied().unwrap_or(0)
    }

    pub fn ai_level(&self) -> i32 {
        (self.base_ai - 1 + self.round as i32 * 2).clamp(1, 8)
    }

    pub fn round_name(&self) -> usize {
        ROUNDS - 1 - self.round.min(ROUNDS - 1)
    }

    pub fn champion(&self) -> Option<usize> {
        self.rounds[ROUNDS][0]
    }

    pub fn won_round(&mut self) {
        self.settle_round(true);
        if self.round + 1 >= ROUNDS {
            self.phase = Phase::Champion;
        } else {
            self.round += 1;
        }
    }

    pub fn lost_round(&mut self) {
        let out = self.round;
        self.settle_round(false);
        while self.round + 1 < ROUNDS {
            self.round += 1;
            self.settle_round(false);
        }
        self.round = out;
        self.phase = Phase::Eliminated;
    }

    fn settle_round(&mut self, player_wins: bool) {
        let fighters = self.rounds[self.round].clone();
        let mut next = Vec::with_capacity(fighters.len() / 2);
        for (k, pair) in fighters.chunks(2).enumerate() {
            let (a, b) = (pair[0].unwrap_or(0), pair[1].unwrap_or(0));
            let player_pair = k == 0 && self.alive;
            let a_wins = if player_pair {
                player_wins
            } else {
                self.sim_a_wins(a, b)
            };
            if player_pair && !player_wins {
                self.alive = false;
            }
            next.push(Some(if a_wins { a } else { b }));
        }
        self.rounds[self.round + 1] = next;
    }

    fn sim_a_wins(&mut self, a: usize, b: usize) -> bool {
        let mut rng = Rng(self.seed ^ ((a as u64) << 20) ^ ((b as u64) << 8) ^ self.round as u64);
        self.seed = rng.next();
        let (pa, pb) = (self.power[a], self.power[b]);
        rng.unit() < pa / (pa + pb)
    }
}

#[cfg(test)]
#[path = "tournament/tests.rs"]
mod tests;

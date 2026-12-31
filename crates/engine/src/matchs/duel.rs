use super::Match;

const MAX_DUELS: usize = 20;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Duels {
    pairs: [(usize, usize); MAX_DUELS],
    len: usize,
}

impl Duels {
    fn holds(&self, i: usize) -> bool {
        self.pairs[..self.len]
            .iter()
            .any(|&(p, f)| p == i || f == i)
    }

    fn partner(&self, i: usize) -> Option<usize> {
        self.pairs[..self.len].iter().find_map(|&(p, f)| {
            if p == i {
                Some(f)
            } else if f == i {
                Some(p)
            } else {
                None
            }
        })
    }
}

impl Match {
    fn pair_duels(&self) -> Duels {
        let mut duels = Duels::default();
        if !self.power_arena || self.swarm.is_none() || self.arena_teams() > 2 {
            return duels;
        }
        let in_play = |m: &Match, i: usize| {
            let f = &m.fighters[i];
            !f.is_helper
                && f.alive
                && !f.destroyed
                && f.life > 0.0
                && f.state_no != super::ENGINE_STATE_ARENA_EXIT
        };
        for p in 0..self.fighters.len() {
            let f = &self.fighters[p];
            let Some(foe) = f
                .aim
                .foe
                .filter(|_| f.side == 0)
                .and_then(|id| self.idx(id))
            else {
                continue;
            };
            if duels.len < MAX_DUELS && in_play(self, p) && in_play(self, foe) && !duels.holds(foe)
            {
                duels.pairs[duels.len] = (p, foe);
                duels.len += 1;
            }
        }
        while duels.len < MAX_DUELS {
            let mut best: Option<(f32, usize, usize)> = None;
            for p in (0..self.fighters.len())
                .filter(|&p| self.fighters[p].side == 0 && in_play(self, p) && !duels.holds(p))
            {
                for f in (0..self.fighters.len())
                    .filter(|&f| self.fighters[f].side == 1 && in_play(self, f) && !duels.holds(f))
                {
                    let gap = (self.fighters[p].pos.x - self.fighters[f].pos.x).abs();
                    if best.is_none_or(|(b, _, _)| gap < b) {
                        best = Some((gap, p, f));
                    }
                }
            }
            let Some((_, p, f)) = best else { break };
            duels.pairs[duels.len] = (p, f);
            duels.len += 1;
        }
        duels
    }

    pub(super) fn refresh_duels(&mut self) {
        let duels = self.pair_duels();
        if let Some(swarm) = self.swarm.as_mut() {
            swarm.duels = duels;
        }
    }

    fn duels(&self) -> Duels {
        self.swarm.as_ref().map(|s| s.duels).unwrap_or_default()
    }

    pub fn duel_partner(&self, i: usize) -> Option<usize> {
        self.duels().partner(i)
    }

    pub fn arena_wait_band(&self, i: usize) -> Option<usize> {
        let swarm = self.swarm.as_ref()?;
        self.arena_waits(i).then(|| swarm.band(i))
    }

    pub fn arena_waits(&self, i: usize) -> bool {
        let f = &self.fighters[i];
        if f.side != 1 || f.is_helper || !self.power_arena || self.swarm.is_none() {
            return false;
        }
        let duels = self.duels();
        duels.len > 0 && !duels.holds(i)
    }
}

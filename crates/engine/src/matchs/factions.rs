use super::Match;

pub const ARENA_MAX_TEAMS: usize = 4;

impl Match {
    pub fn enable_factions(&mut self, teams: usize) {
        let teams = teams.clamp(2, ARENA_MAX_TEAMS);
        let Some(swarm) = self.swarm.as_mut() else {
            return;
        };
        swarm.teams = teams;
        let rivals = teams - 1;
        let foes: Vec<usize> = self
            .root_indices()
            .into_iter()
            .filter(|&i| self.fighters[i].side == 1)
            .collect();
        for (k, &i) in foes.iter().enumerate() {
            self.fighters[i].faction = 1 + k % rivals;
        }
        for i in 0..self.fighters.len() {
            if self.fighters[i].is_helper {
                if let Some(r) = self.idx(self.fighters[i].root) {
                    self.fighters[i].faction = self.fighters[r].faction;
                }
            }
        }
        self.refresh_duels();
    }

    pub fn arena_teams(&self) -> usize {
        self.swarm.as_ref().map_or(2, |s| s.teams)
    }

    pub fn team_standing(&self) -> [usize; ARENA_MAX_TEAMS] {
        let mut standing = [0; ARENA_MAX_TEAMS];
        for f in self
            .roots()
            .filter(|f| f.alive && !f.destroyed && f.life > 0.0)
        {
            standing[f.faction.min(ARENA_MAX_TEAMS - 1)] += 1;
        }
        standing
    }
}

use super::{Explod, Match, MAX_EXPLODS, MAX_PROJECTILES};

pub const MAX_HELPERS: usize = 96;
const CROWD_HELPERS_RESERVED: usize = 32;
const CROWD_EXPLODS_RESERVED: usize = 64;
const CROWD_PROJECTILES_RESERVED: usize = 64;

impl Match {
    fn priority_spawner(&self, i: usize) -> bool {
        self.fighters
            .get(i)
            .is_some_and(|f| f.side == 0 || f.piloted)
    }

    fn crowd_room(&self, i: usize, used: usize, max: usize, reserved: usize) -> bool {
        let limit = if self.crowded() && !self.priority_spawner(i) {
            max.saturating_sub(reserved)
        } else {
            max
        };
        used < limit
    }

    pub(super) fn helper_room(&self, i: usize) -> bool {
        let helpers = self.fighters.iter().filter(|f| f.is_helper).count();
        self.crowd_room(i, helpers, MAX_HELPERS, CROWD_HELPERS_RESERVED)
    }

    pub(super) fn explod_room(&self, i: usize) -> bool {
        self.crowd_room(i, self.explods.len(), MAX_EXPLODS, CROWD_EXPLODS_RESERVED)
    }

    pub(super) fn projectile_room(&self, i: usize) -> bool {
        self.crowd_room(
            i,
            self.projectiles.len(),
            MAX_PROJECTILES,
            CROWD_PROJECTILES_RESERVED,
        )
    }

    pub(super) fn push_explod(&mut self, e: Explod, i: usize) {
        if self.explod_room(i) {
            self.explods.push(e);
        }
    }
}

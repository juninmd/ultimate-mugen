pub const MAX_ITEMS: usize = 24;
const SETTLE_RATE: f32 = 16.0;
const KICK_DECAY: f32 = 1.9;

pub struct MenuFocus {
    levels: [f32; MAX_ITEMS],
    last: usize,
    kick: f32,
}

impl Default for MenuFocus {
    fn default() -> Self {
        MenuFocus {
            levels: [0.0; MAX_ITEMS],
            last: 0,
            kick: 0.0,
        }
    }
}

impl MenuFocus {
    pub fn settle(&mut self, focused: usize, dt: f32) {
        if focused != self.last {
            self.last = focused;
            self.kick = 1.0;
        }
        self.kick = (self.kick - dt.max(0.0) * KICK_DECAY).max(0.0);
        let blend = 1.0 - (-SETTLE_RATE * dt.max(0.0)).exp();
        for (i, level) in self.levels.iter_mut().enumerate() {
            let target = if i == focused { 1.0 } else { 0.0 };
            *level += (target - *level) * blend;
        }
    }

    pub fn kick(&self) -> f32 {
        self.kick
    }

    pub fn level(&self, item: usize) -> f32 {
        let raw = self.levels.get(item).copied().unwrap_or(0.0);
        raw * raw * (3.0 - 2.0 * raw)
    }
}

pub fn mix(from: f32, to: f32, k: f32) -> f32 {
    from + (to - from) * k
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_outside_the_table_are_never_focused() {
        let mut focus = MenuFocus::default();
        focus.settle(MAX_ITEMS + 3, 0.5);
        assert_eq!(focus.level(MAX_ITEMS + 3), 0.0);
        assert_eq!(mix(22.0, 24.0, 0.5), 23.0);
    }
}

use super::quality;
use super::Vfx;
use std::f32::consts::PI;
use ume_engine::matchs::Match;

const DAWN: [f32; 3] = [0.5, 0.95, 0.78];
const GOLD: [f32; 3] = [1.0, 0.85, 0.4];

impl Vfx {
    pub(super) fn on_oath(&mut self, fighter: u32, m: &Match) {
        let Some(f) = m.fighters.iter().find(|f| f.id == fighter) else {
            return;
        };
        let (x, y, _) = Self::chest_of(f);
        let feet = f.pos.y + f.lane;
        self.ring(x, y, 170.0, 0.6, 3.0, DAWN);
        self.ring(x, y, 90.0, 0.4, 2.0, GOLD);
        self.pillar(f.pos.x, feet, DAWN, quality::count(22));
        self.spark_burst(x, y, f.facing, quality::count(26), 8.0, GOLD, PI);
        self.light(x, y, 260.0, 0.8, DAWN);
        self.trauma = (self.trauma + 0.35).min(0.9);
        self.sfx.push("transform");
    }
}

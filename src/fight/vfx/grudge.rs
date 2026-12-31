use super::quality;
use super::Vfx;
use crate::nemesis::lines;
use std::f32::consts::PI;
use ume_engine::matchs::{GrudgeMoment, Match, Technique};

pub(crate) const HATE: [f32; 3] = [1.0, 0.16, 0.22];
const HEAL: [f32; 3] = [0.5, 1.0, 0.55];
const RELIEF: [f32; 3] = [0.55, 0.95, 1.0];

impl Vfx {
    pub(super) fn on_grudge(
        &mut self,
        fighter: u32,
        technique: Technique,
        moment: GrudgeMoment,
        m: &Match,
    ) {
        let Some(f) = m.fighters.iter().find(|f| f.id == fighter) else {
            return;
        };
        let (x, y, _) = Self::chest_of(f);
        let feet = f.pos.y + f.lane;
        let col = if technique == Technique::LastBreath {
            HEAL
        } else {
            HATE
        };
        match moment {
            GrudgeMoment::Winding => {
                self.ring(f.pos.x, feet - 1.0, 70.0, 0.7, 2.2, col);
                self.pillar(f.pos.x, feet, col, quality::count(18));
                self.light(x, y, 150.0, 0.8, col);
                self.sfx.push("danger");
            }
            GrudgeMoment::Loosed => {
                self.ring(x, y, 130.0, 0.45, 2.6, col);
                self.spark_burst(
                    x,
                    y,
                    f.facing,
                    quality::count(22),
                    7.0,
                    col,
                    if technique == Technique::Wave {
                        0.7
                    } else {
                        PI
                    },
                );
                self.light(x, y, 220.0, 0.6, col);
                self.trauma = (self.trauma + 0.3).min(0.9);
                self.sfx.push(if technique == Technique::LastBreath {
                    "transform"
                } else {
                    "burst"
                });
            }
            GrudgeMoment::Broken => {
                self.ring(x, y, 60.0, 0.3, 1.8, RELIEF);
                self.tag(x, y - 26.0, lines::broken(), RELIEF);
                self.sfx.push("counter");
            }
        }
    }
}

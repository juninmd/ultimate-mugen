use super::*;

pub const OATH_LIFE: f32 = 0.3;
pub const OATH_SHIELD: i32 = 110;
const OATH_REACH: f32 = 200.0;
const OATH_SHOVE: [f32; 2] = [7.5, -5.5];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Edge {
    pub attack: i8,
    pub life: i8,
    pub guard: i8,
    pub charged: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FateRule {
    pub oaths: u8,
    pub hero: Edge,
    pub rival: Edge,
    pub shade: bool,
    pub nightmare: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Oaths {
    pub left: u8,
    pub kept: u8,
    pub kept_at: i64,
}

fn gain(percent: i8) -> f32 {
    1.0 + f32::from(percent.max(-90)) / 100.0
}

impl Edge {
    fn give(self, f: &mut Fighter) {
        f.attack_mul *= gain(self.attack);
        f.defence_mul *= gain(self.guard);
        f.life_max *= gain(self.life);
        f.life = f.life_max;
        f.ikemen.red_life = f.life_max;
        if self.charged {
            f.power = f.power_max;
        }
    }
}

impl Match {
    pub fn seal_fate(&mut self, rule: FateRule) {
        for (side, edge) in [(0, rule.hero), (1, rule.rival)]
            .into_iter()
            .filter(|(_, edge)| *edge != Edge::default())
        {
            if let Some(f) = self
                .fighters
                .iter_mut()
                .find(|f| !f.is_helper && f.side == side)
            {
                edge.give(f);
            }
        }
        if rule.nightmare {
            self.grant_arcade_boss_life();
        }
        if rule.shade || rule.nightmare {
            self.possess(0, 1.0);
        }
        self.oaths = Oaths {
            left: rule.oaths,
            ..Oaths::default()
        };
    }

    pub(super) fn keep_an_oath(&mut self) {
        if self.oaths.left == 0 || !self.final_boss {
            return;
        }
        let Some(hero) = self
            .fighters
            .iter()
            .position(|f| !f.is_helper && f.side == 0)
        else {
            return;
        };
        if self.fighters[hero].life > 0.0 {
            return;
        }
        let f = &mut self.fighters[hero];
        f.alive = true;
        f.life = (f.life_max * OATH_LIFE).max(1.0);
        f.ikemen.red_life = f.life;
        self.regain_control(hero);
        self.fighters[hero].unhittable = OATH_SHIELD;
        self.clear_the_way(hero);
        self.oaths = Oaths {
            left: self.oaths.left - 1,
            kept: self.oaths.kept + 1,
            kept_at: self.game_time,
        };
        self.events.push(Event::Oath {
            fighter: self.fighters[hero].id,
        });
    }

    fn clear_the_way(&mut self, hero: usize) {
        let (x, faction) = (self.fighters[hero].pos.x, self.fighters[hero].faction);
        let scripted = self.ordeal.is_some();
        for i in 0..self.fighters.len() {
            let f = &mut self.fighters[i];
            let away = f.pos.x - x;
            if f.is_helper
                || !f.alive
                || f.faction == faction
                || f.ikemen.standby
                || away.abs() > OATH_REACH
                || scripted && f.life_bars > 1
            {
                continue;
            }
            let side = if away < 0.0 { -1.0 } else { 1.0 };
            f.bind = None;
            f.facing = -side;
            self.launch_fighter(i, -OATH_SHOVE[0], OATH_SHOVE[1]);
        }
        self.shake_with_dir(14, 7.0, 3.0, 0.0, 0);
    }
}

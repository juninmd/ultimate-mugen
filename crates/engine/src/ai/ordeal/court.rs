use super::*;

const CROWD: usize = 2;
const UNDER: f32 = 100.0;
const ROPE_NEAR: f32 = 170.0;
const ROPE_ARM: f32 = 40.0;
const CIRCLE_NEAR: f32 = 120.0;
const CIRCLE_FAR: f32 = 190.0;
const CIRCLE_STEP: f32 = 18.0;

impl Ai {
    pub(super) fn waits_for_an_order(
        &mut self,
        m: &Match,
        me: usize,
        ordeal: &Ordeal,
    ) -> Option<u32> {
        let f = &m.fighters[me];
        let slot = ordeal.court.holds_back(f.id)?;
        self.queue.clear();
        self.hold = 0;
        self.hold_ticks = 0;
        let foe = &m.fighters[m.enemy(me, 0)?];
        if !f.ctrl || f.state_type == 'A' {
            return Some(0);
        }
        let gap = foe.pos.x - f.pos.x;
        let (toward, away) = if gap > 0.0 {
            (k::R, k::L)
        } else {
            (k::L, k::R)
        };
        let back = slot as f32 * CIRCLE_STEP;
        Some(match gap.abs() {
            d if d < CIRCLE_NEAR + back => away,
            d if d > CIRCLE_FAR + back => toward,
            _ => 0,
        })
    }

    pub(super) fn thins_the_horde(&mut self, m: &Match, me: usize, ordeal: &Ordeal) -> Option<u32> {
        let f = &m.fighters[me];
        dodge(ordeal, f, |_| true)
            .or_else(|| self.cuts_a_rope(m, me, ordeal))
            .or_else(|| {
                let foe = m
                    .enemy(me, 0)
                    .filter(|&foe| !m.fighters[foe].ikemen.standby)?;
                self.brawls(m, me, m.fighters[foe].id)
            })
    }

    fn cuts_a_rope(&mut self, m: &Match, me: usize, ordeal: &Ordeal) -> Option<u32> {
        let f = &m.fighters[me];
        if !f.ctrl || f.state_type == 'A' {
            return None;
        }
        let crowd = |x: f32| {
            let under = |foe: &&Fighter| {
                !foe.is_helper
                    && !foe.ikemen.standby
                    && foe.alive
                    && foe.faction != f.faction
                    && (foe.pos.x - x).abs() < UNDER
            };
            m.fighters.iter().filter(under).count()
        };
        let rope = ordeal.court.chandeliers().iter().find(|chandelier| {
            chandelier.rest == 0
                && chandelier.falling == 0
                && (chandelier.x - f.pos.x).abs() < ROPE_NEAR
                && crowd(chandelier.x) >= CROWD
        })?;
        let gap = rope.x - f.pos.x;
        if gap.abs() > ROPE_ARM {
            return Some(if gap > 0.0 { k::R } else { k::L });
        }
        self.queue.clear();
        self.cooldown = (self.cooldown - 1).max(0);
        if self.cooldown > 0 {
            return Some(0);
        }
        self.cooldown = BLOW_REST;
        Some(BLOWS[0])
    }
}

use super::*;

pub const CRACK_TICKS: i32 = 360;
const STAGGER_TICKS: i32 = 130;
const VENT_ROOF: f32 = 120.0;
const BAR: f32 = 1.0 / ARCADE_BOSS_BARS as f32;

impl Match {
    pub(super) fn crack_open(&mut self, ordeal: &mut Ordeal, i: usize) {
        let f = &self.fighters[i];
        if ordeal.crack > 0 || ordeal.recoil > 0 || !f.alive || f.unhittable > 0 {
            return;
        }
        let (fighter, x) = (f.id, f.pos.x);
        ordeal.crack = CRACK_TICKS;
        let floor = ordeal.life - BAR * f.life_max;
        ordeal.floor = if floor < 1.0 { 0.0 } else { floor };
        ordeal.unpaid += 1;
        self.hold_boss_stunned(i);
        self.shake_with_dir(14, 9.0, 3.2, 0.0, 0);
        self.events
            .push(Event::Ordeal(OrdealEvent::Opened { fighter, x }));
    }

    pub(super) fn vent_cracks(&mut self, ordeal: &mut Ordeal, peril: &Peril, i: usize) {
        let geyser = ordeal.rite == Rite::Caldera && peril.kind == PerilKind::Bolt;
        let f = &self.fighters[i];
        let over = (f.pos.x - peril.x).abs() <= peril.nature.half && f.pos.y > -VENT_ROOF;
        if geyser && peril.bites() && over {
            self.crack_open(ordeal, i);
        }
    }

    pub(super) fn step_crack(&mut self, ordeal: &mut Ordeal, i: usize) {
        if ordeal.crack == 0 || ordeal.recoil > 0 {
            return;
        }
        let f = &self.fighters[i];
        ordeal.crack -= 1;
        let dizzy = f.state_no == ENGINE_STATE_BOSS_STUN;
        if dizzy && ordeal.crack <= CRACK_TICKS - STAGGER_TICKS {
            self.release_boss(i);
        }
        let spent = ordeal.floor > 0.0 && ordeal.life <= ordeal.floor;
        if ordeal.crack == 0 || spent {
            ordeal.recoil = globe::RECOIL_TICKS;
        }
    }
}

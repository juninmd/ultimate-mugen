use super::elixir::Elixir;
use super::{Event, Match};

pub const BEAN_SPOTS: [(f32, f32); 2] = [(-1040.0, -208.0), (1040.0, -208.0)];
pub const BEAN_RESPAWN_TICKS: u32 = 30 * 60;
const REACH_X: f32 = 26.0;
const REACH_ABOVE: f32 = 70.0;
const REACH_BELOW: f32 = 8.0;

impl Match {
    pub(super) fn place_boss_bean(&mut self) {
        let (x, y) = BEAN_SPOTS[0];
        self.elixir = Some(Elixir::bean(x, y, 0));
    }

    pub(super) fn bean_step(&mut self) {
        if self.round_state == 0 {
            return self.place_boss_bean();
        }
        if self.round_state != 2 {
            return;
        }
        let Some(bean) = self.elixir.as_mut() else {
            return;
        };
        if bean.respawn > 0 {
            bean.respawn -= 1;
            if bean.respawn == 0 {
                bean.spot = (bean.spot + 1) % BEAN_SPOTS.len();
                (bean.x, bean.y) = BEAN_SPOTS[bean.spot];
            }
            return;
        }
        let (x, y) = (bean.x, bean.y);
        let toucher = self.fighters.iter().position(|f| {
            !f.is_helper
                && !f.destroyed
                && f.side == 0
                && f.alive
                && f.life > 0.0
                && f.life < f.life_max
                && (f.pos.x - x).abs() <= REACH_X
                && f.pos.y <= y + REACH_BELOW
                && f.pos.y >= y - REACH_ABOVE
        });
        let Some(i) = toucher else { return };
        let f = &mut self.fighters[i];
        f.life = f.life_max;
        f.ikemen.red_life = f.life_max;
        let id = f.id;
        if let Some(bean) = self.elixir.as_mut() {
            bean.respawn = BEAN_RESPAWN_TICKS;
        }
        self.events.push(Event::Elixir { fighter: id });
        self.sound(i, 5, 0, false, Some("transform"));
    }
}

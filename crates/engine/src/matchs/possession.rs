use super::Match;
use crate::palette::PalParams;

const SHADOW: PalParams = PalParams {
    add: [14.0, 0.0, 40.0],
    mul: [150.0, 112.0, 214.0],
    color: 120.0,
    invert: false,
    hue: 0.0,
};

pub(super) fn shade(own: PalParams, possessed: bool) -> PalParams {
    if possessed {
        own.combine(SHADOW)
    } else {
        own
    }
}

impl Match {
    pub fn possess(&mut self, player: usize, life: f32) {
        let Some(f) = self
            .fighters
            .iter_mut()
            .filter(|f| !f.is_helper && f.side == 1)
            .nth(player)
        else {
            return;
        };
        f.possessed = true;
        f.life_max = (f.life_max * life).max(1.0).round();
        f.life = f.life_max;
        f.ikemen.red_life = f.life_max;
    }
}

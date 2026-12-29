use super::*;

const SHARE: f32 = 0.5;
const SCRATCH: f32 = 0.035;

impl Match {
    #[allow(clippy::too_many_arguments)]
    pub(in crate::matchs) fn absorb_guard_hit(
        &mut self,
        a: usize,
        d: usize,
        hd: &HitDefData,
        at: (f32, f32),
        proj: Option<(i32, f32)>,
        guarded: bool,
    ) -> bool {
        let Some(villain) = self
            .ordeal
            .as_ref()
            .filter(|ordeal| ordeal.rite == Rite::Court)
            .and_then(|ordeal| self.idx(ordeal.id))
        else {
            return false;
        };
        let foes = self.fighters[villain].faction;
        if self.fighters[a].faction != foes || self.fighters[d].faction == foes {
            return false;
        }
        let dmg = if guarded {
            0.0
        } else {
            let scratch = (self.fighters[d].life_max * SCRATCH).round();
            (self.plain_damage(a, d, hd, false) * SHARE)
                .ceil()
                .min(scratch)
        };
        self.shrug_off(a, d, hd, at, proj, guarded, dmg)
    }
}

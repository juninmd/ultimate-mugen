use super::Vfx;
use ume_engine::fighter::Fighter;
use ume_engine::matchs::Match;

const CHEST_LIFT: f32 = 35.0;

impl Vfx {
    pub(super) fn crowd_focus(&self, m: &Match) -> Option<(f32, f32)> {
        if !m.crowded() {
            return None;
        }
        let humans: Vec<&Fighter> = m
            .roots()
            .filter(|f| !f.destroyed && self.human.contains(&f.id))
            .collect();
        let live: Vec<&Fighter> = humans.iter().copied().filter(|f| f.alive).collect();
        let framed = if live.is_empty() { humans } else { live };
        if framed.is_empty() {
            return None;
        }
        let n = framed.len() as f32;
        let x = framed.iter().map(|f| f.pos.x).sum::<f32>() / n;
        let y = framed.iter().map(|f| f.pos.y + f.lane).sum::<f32>() / n - CHEST_LIFT;
        Some((x, y))
    }

    pub(super) fn owns_the_spotlight(&self, m: &Match, fighter: u32) -> bool {
        !m.crowded() || self.human.contains(&fighter)
    }
}

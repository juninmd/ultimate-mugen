use super::Match;

const VIEW_MARGIN: f32 = 40.0;
const FRONT_GAP_SHARE: f32 = 0.34;
const JITTER: f32 = 0.3;

impl Match {
    pub(super) fn random_spawns(&mut self, team_n: [usize; 2]) -> Option<Vec<(f32, f32)>> {
        if !self.team_simul || team_n[0].max(team_n[1]) < 2 {
            return None;
        }
        let roots: Vec<usize> = (0..self.fighters.len())
            .filter(|&i| !self.fighters[i].is_helper)
            .collect();
        let center = self.camera.x;
        let half = (self.view_w * 0.5 - VIEW_MARGIN).max(1.0);
        let front =
            ((2.0 * half * FRONT_GAP_SHARE).max(self.stage.p2x - self.stage.p1x) * 0.5).min(half);
        let mut lanes = [Vec::new(), Vec::new()];
        for side in 0..2 {
            let n = team_n[side];
            let slot = if n > 1 {
                (half - front) / (n - 1) as f32
            } else {
                0.0
            };
            let mut order: Vec<usize> = (0..n).collect();
            for k in (2..n).rev() {
                let j = 1 + (self.random() * k as f32) as usize;
                order.swap(k, j.min(k));
            }
            let dir = if side == 0 { -1.0 } else { 1.0 };
            for s in order {
                let back = s as f32 * slot + (self.random() - 0.5) * slot * JITTER;
                lanes[side].push(center + dir * (front + back.clamp(0.0, half - front)));
            }
        }
        let mut next = [0usize; 2];
        Some(
            roots
                .iter()
                .map(|&i| {
                    let side = self.fighters[i].side.min(1);
                    let x = lanes[side].get(next[side]).copied().unwrap_or(center);
                    next[side] += 1;
                    (x, if side == 0 { 1.0 } else { -1.0 })
                })
                .collect(),
        )
    }
}

pub fn explod_layers(ontop: f64, layerno: f64, under: bool) -> (bool, bool) {
    let layer = layerno as i32;
    let under = under || layer == -1;
    (!under && (ontop != 0.0 || layer == 1), under)
}

pub fn explod_shadow(raw: Option<&str>) -> Option<[f32; 3]> {
    let mut parts = raw?.split(',').map(|v| v.trim().parse::<i32>().ok());
    let (r, g, b) = (parts.next()??, parts.next()??, parts.next()??);
    if parts.next().is_some() || [r, g, b].iter().any(|&c| c < 0) {
        return None;
    }
    Some([r, g, b].map(|c| c.min(255) as f32 / 255.0))
}

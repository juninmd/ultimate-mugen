use super::Match;
use crate::fighter::Fighter;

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

pub const STAGE_SHADOW: [f32; 3] = [-1.0; 3];

pub fn cast_shadow(raw: Option<&str>) -> Option<[f32; 3]> {
    let mut rgb = [0; 3];
    for (channel, part) in rgb.iter_mut().zip(raw?.split(',')) {
        *channel = part.trim().parse::<i32>().ok()?;
    }
    match rgb {
        [r, ..] if r < 0 => Some(STAGE_SHADOW),
        [0, 0, 0] => None,
        _ => Some(rgb.map(|c| c.clamp(0, 255) as f32 / 255.0)),
    }
}

pub struct ExplodAnchor {
    pub x: f32,
    pub y: f32,
    pub facing: f32,
    pub bind_to: Option<u32>,
}

impl Match {
    pub(crate) fn explod_anchor(
        &self,
        i: usize,
        postype: &str,
        px: f32,
        py: f32,
        fac: f32,
    ) -> ExplodAnchor {
        let f = &self.fighters[i];
        let half = self.view_w / 2.0;
        let edge = |x: f32, y: f32, facing: f32| ExplodAnchor {
            x,
            y,
            facing,
            bind_to: None,
        };
        let on = |t: &Fighter| ExplodAnchor {
            x: t.pos.x + px * t.facing,
            y: t.pos.y + py,
            facing: t.facing * fac,
            bind_to: Some(t.id),
        };
        match postype {
            "p2" => on(&self.fighters[self.enemy(i, 0).unwrap_or(i)]),
            "front" => edge((half + px) * f.facing, py, f.facing * fac),
            "back" => edge((px - half) * f.facing, py, f.facing * fac),
            "left" => edge(px - half, py - self.stage.zoffset, fac),
            "right" => edge(px + half, py - self.stage.zoffset, fac),
            _ => on(f),
        }
    }
}

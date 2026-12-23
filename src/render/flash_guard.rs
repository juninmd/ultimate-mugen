use super::placement::{Placement, Pose};
use crate::gfx::*;
use std::collections::HashMap;
use std::sync::Arc;
use ume_engine::chardef::{AnimFrame, Blend, CharDef, ImageData};
use ume_engine::matchs::{Explod, Match, Projectile};
use ume_engine::palette::{BlendMode, PalParams};

const MIN_GAP_TICKS: i64 = 45;
const PEAK_ALPHA: f32 = 0.3;
const FADE_PER_TICK: f32 = 0.84;
const SPENT_ALPHA: f32 = 0.01;
const FULLSCREEN: f32 = 0.8;
const BRIGHT: f32 = 0.6;
const MIN_OPAQUE: f32 = 0.9;
const MAX_SPREAD: f32 = 0.2;
const SAMPLES: usize = 256;

type SpriteKey = (usize, i32, i32);

struct Look {
    strength: f32,
    under: bool,
    pal: PalParams,
}

#[derive(Default)]
pub(super) struct FlashGuard {
    alpha: f32,
    color: [f32; 3],
    under: bool,
    since: Option<i64>,
    tick: i64,
    lit: bool,
    was_lit: bool,
    peak: f32,
    flats: HashMap<SpriteKey, Option<[u8; 3]>>,
}

impl FlashGuard {
    pub fn begin(&mut self, tick: i64, gain: f32) {
        self.peak = if gain > 0.2 {
            PEAK_ALPHA * gain.min(1.0)
        } else {
            0.0
        };
        let elapsed = (tick - self.tick).max(0);
        if tick == self.tick {
            return;
        }
        self.tick = tick;
        self.was_lit = self.lit;
        self.lit = false;
        self.alpha *= FADE_PER_TICK.powi(elapsed.min(120) as i32);
        if self.alpha < SPENT_ALPHA {
            self.alpha = 0.0;
        }
        self.since = self.since.map(|t| t + elapsed);
    }

    pub fn offer(&mut self, color: [f32; 3], strength: f32, under: bool) {
        let rising = !self.lit && !self.was_lit;
        self.lit = true;
        if rising && self.since.is_none_or(|t| t >= MIN_GAP_TICKS) {
            self.alpha = self.peak.min(strength);
            self.color = color;
            self.under = under;
            self.since = Some(0);
        }
    }

    pub fn offer_env_color(&mut self, m: &Match) {
        if let Some((_, [r, g, b, under])) = m.flash {
            if is_guarded_env_color([r, g, b, under]) {
                self.offer([r, g, b].map(|c| (c / 255.0).min(1.0)), 1.0, under > 0.0);
            }
        }
    }

    pub fn takes_explod(&mut self, m: &Match, e: &Explod) -> bool {
        let Some(fr) = e.cur.frame() else {
            return false;
        };
        let at = e.world_pos(m.camera);
        let pose = Pose {
            x: at.x,
            y: at.y,
            facing: e.facing,
            lscl: e.lscl,
            scale: e.scale,
            vflip: e.vfacing < 0.0,
        };
        let pal = if e.own_pal {
            None
        } else {
            m.idx(e.owner).map(|o| m.fighter_pal(o))
        };
        let under = e.under || (!e.on_top && e.spr_priority < 0);
        self.takes(
            m,
            &e.cur.def,
            fr,
            &pose,
            Look {
                strength: e.alpha,
                under,
                pal: pal.unwrap_or_default(),
            },
        )
    }

    pub fn takes_projectile(&mut self, m: &Match, p: &Projectile) -> bool {
        let Some(fr) = p.cur.frame() else {
            return false;
        };
        let pose = Pose {
            x: p.pos.x,
            y: p.pos.y,
            facing: p.facing,
            lscl: p.lscl,
            scale: p.scale,
            vflip: false,
        };
        self.takes(
            m,
            &p.cur.def,
            fr,
            &pose,
            Look {
                strength: 1.0,
                under: p.spr_priority < 0,
                pal: PalParams::default(),
            },
        )
    }

    pub fn takes_helper(&mut self, m: &Match, i: usize) -> bool {
        let f = &m.fighters[i];
        if !f.is_helper || f.has_assert(ume_engine::flags::asf::INVISIBLE) {
            return false;
        }
        if f.trans
            .as_ref()
            .is_some_and(|t| matches!(t.mode, BlendMode::Sub))
        {
            return false;
        }
        let Some(fr) = f.sprite_frame() else {
            return false;
        };
        let pose = Pose {
            x: f.pos.x,
            y: f.pos.y + f.lane,
            facing: f.facing,
            lscl: f.lscl,
            scale: f.sprite_scale(),
            vflip: false,
        };
        let strength = f
            .trans
            .as_ref()
            .filter(|t| !matches!(t.mode, BlendMode::None))
            .map_or(1.0, |t| t.src / 256.0);
        self.takes(
            m,
            f.sprite_def(),
            &fr,
            &pose,
            Look {
                strength,
                under: f.spr_priority < 0,
                pal: m.fighter_pal(i),
            },
        )
    }

    fn takes(
        &mut self,
        m: &Match,
        def: &Arc<CharDef>,
        fr: &AnimFrame,
        pose: &Pose,
        look: Look,
    ) -> bool {
        if matches!(fr.blend, Blend::Sub) {
            return false;
        }
        let Some(spr) = def.sprites.get(&(fr.group, fr.index)) else {
            return false;
        };
        if Placement::new(m, def, spr, fr, pose, [0.0; 2]).view_coverage(m) < FULLSCREEN {
            return false;
        }
        let key = (Arc::as_ptr(def) as usize, fr.group, fr.index);
        let flat = self.flats.entry(key).or_insert_with(|| {
            def.rgba_sprite((fr.group, fr.index))
                .and_then(|img| flat_color(&img))
        });
        let Some(color) = flat.map(|c| look.pal.apply(c).map(|v| v as f32 / 255.0)) else {
            return false;
        };
        if luma(color) < BRIGHT {
            return false;
        }
        let frame_alpha = fr.alpha.map_or(1.0, |(src, _)| src as f32 / 256.0);
        self.offer(
            color,
            (look.strength * frame_alpha).clamp(0.0, 1.0),
            look.under,
        );
        true
    }

    pub fn draw(&self, view: Rect, under: bool) {
        if self.alpha <= 0.0 || self.under != under {
            return;
        }
        let [r, g, b] = self.color;
        draw_rectangle(
            view.x,
            view.y,
            view.w,
            view.h,
            Color::new(r, g, b, self.alpha),
        );
    }
}

pub(super) fn is_guarded_env_color(color: [f32; 4]) -> bool {
    luma([color[0], color[1], color[2]].map(|c| c / 255.0)) >= BRIGHT
}

fn luma([r, g, b]: [f32; 3]) -> f32 {
    r * 0.299 + g * 0.587 + b * 0.114
}

fn flat_color(img: &ImageData) -> Option<[u8; 3]> {
    let pixels = img.rgba();
    let count = pixels.len() / 4;
    let step = (count / SAMPLES).max(1);
    let (mut seen, mut opaque, mut sum, mut lo, mut hi) =
        (0usize, 0usize, [0.0f32; 3], 1.0f32, 0.0f32);
    for px in pixels.chunks_exact(4).step_by(step) {
        seen += 1;
        if px[3] < 128 {
            continue;
        }
        opaque += 1;
        let c = [px[0], px[1], px[2]].map(|v| v as f32 / 255.0);
        let l = luma(c);
        (lo, hi) = (lo.min(l), hi.max(l));
        for k in 0..3 {
            sum[k] += c[k];
        }
    }
    if opaque == 0 || (opaque as f32) < seen as f32 * MIN_OPAQUE || hi - lo > MAX_SPREAD {
        return None;
    }
    Some(sum.map(|v| (v / opaque as f32 * 255.0).round() as u8))
}

#[cfg(test)]
#[path = "flash_guard_tests.rs"]
mod tests;

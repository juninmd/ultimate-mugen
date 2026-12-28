use super::art::{get, Piece};
use super::{CROWN, FLARE, STAR};
use crate::boss_arena::glow::{additive, faded, still, wave};
use crate::boss_arena::view::{stamp, View};
use crate::gfx::*;
use crate::storm_eye::strokes::arc;
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Match, Pillar, PILLAR_HEALTH, PILLAR_SHAKE};

const SIZE: Vec2 = Vec2::new(56.0, 171.0);
const STUMP: Vec2 = Vec2::new(80.0, 44.5);
const FEET: f32 = 10.0;
const GEM: f32 = 137.0;
const CHEST: f32 = 54.0;
const SHIELD: (f32, f32) = (50.0, 70.0);
const FACETS: usize = 18;
const PIP: f32 = 4.2;

fn lean(pillar: &Pillar) -> f32 {
    if still() || pillar.shaken == 0 {
        return 0.0;
    }
    let force = pillar.shaken as f32 / PILLAR_SHAKE as f32;
    (pillar.shaken as f32 * 1.9).sin() * 4.0 * force.min(1.5)
}

pub(super) fn draw(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    for pillar in ordeal.shrine.pillars() {
        let half = STUMP.x * view.scale;
        let x = view.x(pillar.x);
        if !view.shows(x - half, x + half) {
            continue;
        }
        if pillar.stands() {
            standing(view, m, pillar);
        } else if let Some(texture) = get(Piece::Stump) {
            planted(view, &texture, pillar.x, STUMP);
        }
    }
}

fn planted(view: &View, texture: &Texture2D, x: f32, size: Vec2) {
    let s = view.scale;
    stamp(
        texture,
        view.x(x) - size.x / 2.0 * s,
        view.y(FEET - size.y),
        size.x * s,
        size.y * s,
        None,
        false,
        WHITE,
    );
}

fn standing(view: &View, m: &Match, pillar: &Pillar) {
    let s = view.scale;
    let at = pillar.x + lean(pillar);
    if let Some(texture) = get(Piece::Pylon) {
        planted(view, &texture, at, SIZE);
    }
    let gem = vec2(view.x(at), view.y(FEET - GEM));
    let beat = wave(m, 0.09, pillar.x);
    let lost = PILLAR_HEALTH - pillar.health;
    additive(|| {
        glow(gem.x, gem.y, (40.0 + 10.0 * beat) * s, faded(STAR, 0.50));
        for crack in 0..lost * 2 {
            let from = vec2(
                view.x(at - 12.0 + 8.0 * (crack % 3) as f32),
                view.y(-96.0 + 26.0 * crack as f32),
            );
            let way = if crack % 2 == 0 { 1.0 } else { -1.0 };
            let to = from + vec2(way * 13.0 * s, 34.0 * s);
            arc(from, to, crack as u32 * 71 + 9, 0.35, 1.7 * s, FLARE);
        }
    });
    for k in 0..PILLAR_HEALTH {
        let x = gem.x + (k as f32 - (PILLAR_HEALTH - 1) as f32 / 2.0) * PIP * 2.7 * s;
        let y = view.y(FEET - SIZE.y - 9.0);
        let r = PIP * s;
        let ink = if k < pillar.health {
            CROWN
        } else {
            Color::new(0.10, 0.04, 0.10, 0.75)
        };
        for tip in [-r, r] {
            draw_triangle(vec2(x - r, y), vec2(x + r, y), vec2(x, y + tip), ink);
        }
    }
}

pub(super) fn shield(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    let Some(villain) = m.roots().find(|f| f.id == ordeal.id && f.alive) else {
        return;
    };
    let s = view.scale;
    let heart = vec2(view.x(villain.pos.x), view.y(villain.pos.y - CHEST));
    if let Some(x) = ordeal.shrine.leash(ordeal.crack) {
        let stump = vec2(view.x(x), view.y(-24.0));
        additive(|| {
            for seed in [11, 47] {
                arc(
                    stump,
                    heart,
                    seed + m.game_time as u32 / 3,
                    0.10,
                    2.6 * s,
                    FLARE,
                );
            }
        });
    }
    if ordeal.shrine.standing() == 0 || ordeal.globe.is_some() {
        return;
    }
    let strength = ordeal.shrine.standing() as f32 / ordeal.shrine.pillars().len() as f32;
    let turn = if still() {
        0.0
    } else {
        m.game_time as f32 * 0.02
    };
    additive(|| {
        for pillar in ordeal.shrine.pillars().iter().filter(|p| p.stands()) {
            let gem = vec2(view.x(pillar.x), view.y(FEET - GEM));
            let beat = wave(m, 0.16, pillar.x);
            for (width, alpha) in [(6.0, 0.10), (1.6, 0.42)] {
                let ink = faded(STAR, alpha * (0.6 + 0.4 * beat));
                draw_line(gem.x, gem.y, heart.x, heart.y, width * s, ink);
            }
        }
        let rim = |k: usize, share: f32| {
            let angle = k as f32 / FACETS as f32 * std::f32::consts::TAU + turn;
            heart + vec2(angle.cos() * SHIELD.0, angle.sin() * SHIELD.1) * share * s
        };
        for k in 0..FACETS {
            let (a, b) = (rim(k, 1.0), rim(k + 1, 1.0));
            draw_line(
                a.x,
                a.y,
                b.x,
                b.y,
                2.4 * s,
                faded(CROWN, 0.30 + 0.30 * strength),
            );
            if k % 2 == 0 {
                let inner = rim(k + 1, 0.80);
                let ink = faded(CROWN, 0.05 + 0.07 * strength);
                draw_triangle(a, rim(k + 2, 1.0), inner, ink);
            }
        }
        glow(
            heart.x,
            heart.y,
            84.0 * s,
            faded(CROWN, 0.04 + 0.05 * strength),
        );
    });
}

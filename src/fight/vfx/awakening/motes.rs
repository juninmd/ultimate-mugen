use super::super::aura_anchor::AuraAnchor;
use super::super::Vfx;
use super::{look_of, unit};
use ume_engine::awakening::Aura;
use ume_engine::fighter::Fighter;

impl Vfx {
    pub(in super::super) fn awakening_motes(&mut self, f: &Fighter, at: AuraAnchor) -> bool {
        let Some(look) = look_of(f) else { return false };
        let color = if self.r() > 0.5 {
            unit(look.color)
        } else {
            unit(look.accent)
        };
        let (side, level) = (self.rr(-1.0, 1.0), self.rr(0.0, 1.0));
        let (life, size) = (self.rr(0.5, 1.0), self.rr(0.8, 1.7));
        let (x, y, vx, vy, gravity) = match look.aura {
            Aura::Fire => (
                side * 18.0,
                -level * 60.0,
                side * 0.3,
                -1.4 - level * 1.8,
                -0.02,
            ),
            Aura::Ice => (
                side * 46.0,
                -70.0 - level * 50.0,
                side * 0.2,
                0.5 + level * 0.5,
                0.004,
            ),
            Aura::Lightning => (
                side * 30.0,
                -level * 100.0,
                side * 3.4,
                (level - 0.5) * 3.4,
                0.0,
            ),
            Aura::Water => (side * 34.0, -6.0, side * 1.1, -1.8 - level * 1.6, 0.12),
            Aura::Earth => (side * 48.0, -2.0, 0.0, -0.5 - level * 0.9, 0.0),
            Aura::Wind => (
                -f.facing * 40.0,
                -level * 100.0,
                f.facing * (2.2 + level * 2.0),
                side * 0.4,
                0.0,
            ),
            Aura::Shadow => (
                side * 54.0,
                -20.0 - level * 80.0,
                -side * 1.4,
                (level - 0.5) * 1.6,
                0.0,
            ),
            Aura::Light => (side * 24.0, -level * 90.0, 0.0, -0.7 - level, -0.004),
        };
        self.ember(at.x + x, at.y + y, vx, vy, gravity, life, size, color);
        true
    }
}

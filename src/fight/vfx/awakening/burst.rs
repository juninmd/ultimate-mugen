use super::super::sheet::SheetKind;
use super::super::{quality, Vfx};
use super::{stage_of, unit};
use std::f32::consts::PI;
use ume_engine::awakening::{Aura, AwakeningLook};
use ume_engine::fighter::Fighter;

pub(crate) const fn sound(aura: Aura) -> &'static str {
    match aura {
        Aura::Fire => "aura_fire",
        Aura::Ice => "aura_ice",
        Aura::Lightning => "aura_lightning",
        Aura::Water => "aura_water",
        Aura::Earth => "aura_earth",
        Aura::Wind => "aura_wind",
        Aura::Shadow => "aura_shadow",
        Aura::Light => "aura_light",
    }
}

impl Vfx {
    pub(in super::super) fn elemental_burst(&mut self, f: &Fighter, look: AwakeningLook) {
        let (main, accent) = (unit(look.color), unit(look.accent));
        let (x, y, _) = Self::chest_of(f);
        let (px, feet) = (f.pos.x, f.pos.y + f.lane);
        let size = 1.0 + 0.25 * f32::from(stage_of(f).saturating_sub(1));
        self.sfx.push(sound(look.aura));
        match look.aura {
            Aura::Fire => {
                self.sheets
                    .spawn(SheetKind::FirePillar, px, feet, 110.0 * size, 0.0);
                self.sheets
                    .spawn(SheetKind::Explosion, x, y, 170.0 * size, 0.0);
                self.shower(px, feet, 34, [2.4, 6.0], -0.02, accent, main);
            }
            Aura::Ice => {
                self.sheets
                    .spawn(SheetKind::FrostNova, px, feet, 210.0 * size, 0.0);
                self.spark_burst(x, y, 1.0, quality::count(36), 11.0, accent, PI);
                self.shower(px, feet, 22, [1.0, 3.4], 0.05, accent, [1.0, 1.0, 1.0]);
            }
            Aura::Lightning => {
                for side in [-1.0f32, 0.0, 1.0] {
                    self.sheets.spawn(
                        SheetKind::LightningStrike,
                        px + side * 74.0 * size,
                        feet,
                        160.0 * size,
                        0.0,
                    );
                }
                self.sheets
                    .spawn(SheetKind::StaticBurst, x, y, 170.0 * size, 0.0);
                self.spark_burst(x, y, 1.0, quality::count(40), 14.0, accent, PI);
            }
            Aura::Water => {
                self.shower(px, feet, 46, [3.0, 7.5], 0.24, accent, main);
                for r in [90.0, 150.0, 220.0] {
                    self.ring(px, feet - 1.0, r * size, 0.4 + r / 300.0, 2.6, accent);
                }
            }
            Aura::Earth => {
                self.sheets
                    .spawn(SheetKind::GroundSlam, px, feet, 230.0 * size, 0.0);
                self.sheets
                    .spawn(SheetKind::ShockwaveRing, px, feet, 260.0 * size, 0.0);
                self.debris(px, feet, quality::count(26), [0.55, 0.44, 0.34]);
                self.dust(px, feet, quality::count(26), 5.0, 1.4, [0.72, 0.62, 0.5]);
                for side in [-1.0f32, 1.0] {
                    self.cracks(px, feet, side, 120.0 * size);
                }
                self.trauma = (self.trauma + 0.3).min(0.95);
            }
            Aura::Wind => {
                self.sheets
                    .spawn(SheetKind::DashDust, px - 34.0, feet, 120.0 * size, 0.0);
                self.sheets
                    .spawn_facing(SheetKind::DashDust, px + 34.0, feet, 120.0 * size, -1.0);
                self.slashes(x, y, 1.0, quality::count(9), 78.0 * size, accent);
                self.slashes(x, y, -1.0, quality::count(9), 78.0 * size, main);
                self.dust(px, feet, quality::count(18), 6.5, 0.8, [0.86, 0.9, 0.88]);
            }
            Aura::Shadow => {
                self.dust(
                    px,
                    feet,
                    quality::count(24),
                    4.2,
                    1.8,
                    [main[0] * 0.3, main[1] * 0.3, main[2] * 0.3],
                );
                self.shower(px, feet, 26, [1.2, 4.2], -0.02, main, accent);
            }
            Aura::Light => {
                self.sheets
                    .spawn(SheetKind::SuperFlash, x, y, 230.0 * size, 0.0);
                self.spark_burst(x, y, 1.0, quality::count(44), 12.0, accent, PI);
                self.shower(px, feet, 26, [2.0, 5.0], -0.012, accent, [1.0, 1.0, 1.0]);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn shower(
        &mut self,
        x: f32,
        feet: f32,
        n: usize,
        speed: [f32; 2],
        gravity: f32,
        first: [f32; 3],
        second: [f32; 3],
    ) {
        for i in 0..quality::count(n) {
            let (px, vx) = (x + self.rr(-26.0, 26.0), self.rr(-2.6, 2.6));
            let (vy, life, size) = (
                -self.rr(speed[0], speed[1]),
                self.rr(0.6, 1.4),
                self.rr(1.2, 2.8),
            );
            self.ember(
                px,
                feet,
                vx,
                vy,
                gravity,
                life,
                size,
                if i % 2 == 0 { first } else { second },
            );
        }
    }
}

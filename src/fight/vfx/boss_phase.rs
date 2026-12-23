use super::quality;
use super::Vfx;
use crate::i18n::tr3;
use ume_engine::matchs::Match;

const RAGE: [f32; 3] = [1.0, 0.42, 0.16];
const FINAL: [f32; 3] = [0.24, 0.79, 1.0];

impl Vfx {
    pub(super) fn on_boss_phase(&mut self, fighter: u32, phase: u8, m: &Match) {
        let Some(f) = m.fighters.iter().find(|f| f.id == fighter) else {
            return;
        };
        let (x, y, _) = Self::chest_of(f);
        let feet = f.pos.y + f.lane;
        let col = if phase >= 2 { FINAL } else { RAGE };
        let reach = if phase >= 2 { 1.35 } else { 1.0 };
        for (i, r) in [110.0f32, 200.0, 300.0].iter().enumerate() {
            self.ring(
                x,
                y,
                *r * reach,
                0.6 + i as f32 * 0.2,
                3.0 - i as f32 * 0.7,
                col,
            );
        }
        self.ring(
            f.pos.x,
            feet - 1.0,
            260.0 * reach,
            1.0,
            3.2,
            [1.0, 1.0, 1.0],
        );
        self.glow(x, y, 90.0, 0.8, col);
        self.light(x, y, 300.0, 1.2, col);
        self.pillar(f.pos.x, feet, col, quality::count(40));
        self.spark_burst(
            x,
            y,
            1.0,
            quality::count(40),
            11.0,
            col,
            std::f32::consts::PI,
        );
        self.trauma = (self.trauma + 0.25).min(0.9);
        self.radial = 0.8;
        self.sfx.extend(["ko", "crowd"]);
        let name = f.def.name.to_uppercase();
        let (title, sub) = if phase >= 2 {
            (
                tr3("FORMA FINAL!", "FINAL FORM!", "¡FORMA FINAL!"),
                tr3(
                    "mais rápido que nunca",
                    "faster than ever",
                    "más rápido que nunca",
                ),
            )
        } else {
            (
                tr3(
                    "O CHEFE ESTÁ FURIOSO!",
                    "THE BOSS IS ENRAGED!",
                    "¡EL JEFE ESTÁ FURIOSO!",
                ),
                tr3("golpes mais fortes", "harder hits", "golpes más fuertes"),
            )
        };
        self.banner(title, &format!("{name} · {sub}"), col);
    }
}

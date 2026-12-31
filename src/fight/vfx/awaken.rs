use super::quality;
use super::{Kind, Vfx, P};
use ume_engine::matchs::Match;

const TAU: f32 = std::f32::consts::TAU;

impl Vfx {
    pub(super) fn on_super(&mut self, fighter: u32, m: &Match) {
        let spotlight = self.owns_the_spotlight(m, fighter);
        self.super_owner = fighter;
        if let Some(f) = m.fighters.iter().find(|f| f.id == fighter) {
            let (x, y, _) = Self::chest_of(f);
            let feet = f.pos.y + f.lane;
            let gold = [1.0, 0.82, 0.35];
            self.ring(x, y, 70.0, 0.5, 2.4, [1.0, 0.9, 0.4]);
            self.ring(x, y, 130.0, 0.65, 1.6, gold);
            self.ring(f.pos.x, feet - 1.0, 150.0, 0.7, 2.0, [1.0, 0.95, 0.7]);
            self.glow(x, y, 40.0, 0.35, gold);
            self.glow(x, y, 18.0, 0.2, [1.0, 1.0, 0.95]);
            self.spark_burst(
                x,
                y,
                1.0,
                quality::count(30),
                9.0,
                gold,
                std::f32::consts::PI,
            );
            self.debris(f.pos.x, feet, quality::count(6), [0.75, 0.68, 0.6]);
            self.light(x, y, 180.0, 0.6, gold);
            self.pillar(f.pos.x, feet, gold, quality::count(16));
            self.sheets.super_cast(f.pos.x, y, feet);
            if quality::level() >= 2 {
                self.cracks(f.pos.x, feet, 1.0, 54.0);
                self.cracks(f.pos.x, feet, -1.0, 54.0);
            }
            self.sfx.push("super");
            if spotlight {
                self.comic.form.clear();
                self.cinema.trigger_cutin(fighter, f.side, gold, 0.92);
            }
            let nm = f.def.display_name.to_uppercase();
            if !(spotlight && self.comic.on) {
                self.tag(x, y - 46.0, &format!("SUPER · {nm}"), gold);
            }
        }
        if !spotlight {
            return;
        }
        self.super_t = 1.0;
        self.flash_add(0.25);
        self.chroma = self.chroma.max(0.55);
        self.radial = 0.5;
        self.trauma = (self.trauma + 0.2).min(0.7);
        self.lines = 0.8;
        self.lines_col = [1.0, 0.85, 0.4];
    }

    pub(super) fn on_transform(&mut self, fighter: u32, m: &Match) {
        if let Some(f) = m.fighters.iter().find(|f| {
            f.id == fighter
                && f.form == 0
                && f.potential.level != ume_engine::potential::PotentialLevel::Idle
        }) {
            self.on_potential(f);
            return;
        }
        self.super_t = 1.0;
        self.super_owner = fighter;
        let mut col = [1.0, 0.85, 0.4];
        if let Some(f) = m.fighters.iter().find(|f| f.id == fighter) {
            col = Self::form_color(f);
            let (x, y, _) = Self::chest_of(f);
            let feet = f.pos.y + f.lane;
            let wave_scale = 1.0 + 0.18 * f.form.saturating_sub(1).min(3) as f32;
            for (i, r) in [70.0f32, 140.0, 210.0].iter().enumerate() {
                self.ring(
                    x,
                    y,
                    *r * wave_scale,
                    0.55 + i as f32 * 0.2,
                    2.8 - i as f32 * 0.7,
                    col,
                );
            }
            self.ring(
                f.pos.x,
                feet - 1.0,
                190.0 * wave_scale,
                0.9,
                2.4,
                [1.0, 1.0, 1.0],
            );
            if f.form >= 2 {
                self.ring(f.pos.x, feet - 1.0, 260.0 * wave_scale, 1.15, 3.6, col);
            }
            self.glow(x, y, 60.0, 0.65, col);
            self.glow(x, y, 22.0, 0.35, [1.0, 1.0, 1.0]);
            self.light(x, y, 240.0, 1.1, col);
            match super::awakening::look_of(f) {
                Some(look) => self.elemental_burst(f, look),
                None => self.plain_burst(f, col),
            }
            if super::final_form::is_final(f) {
                self.final_burst(f, col);
            }
            let nm = crate::i18n::fighter_lines::shown(f.active_form_name()).to_uppercase();
            let panel = f.def.boss || f.form >= 2;
            if panel {
                self.cinema.trigger_cutin(fighter, f.side, col, 0.96);
                self.comic.form.clone_from(&nm);
            }
            if !(panel && self.comic.on) {
                self.tag(
                    x,
                    y - 46.0,
                    if nm.is_empty() {
                        crate::i18n::tr3("DESPERTAR", "AWAKEN", "DESPERTAR")
                    } else {
                        &nm
                    },
                    col,
                );
            }
            let named = panel && self.comic.on && !nm.is_empty();
            if !named && f.def.boss && f.form >= 2 && !nm.is_empty() {
                self.banner(&nm, &super::boss_banner::form_line(f), col);
            } else if !named {
                let risk = (f.exposed_damage_multiplier() - 1.0) * 100.0;
                let exposed =
                    crate::i18n::tr3("DANO SEM GUARDA", "UNGUARDED DAMAGE", "DAÑO SIN GUARDIA");
                let cost = format!("+{risk:.0}% {exposed}");
                let detail = super::awakening::perk_line(f)
                    .map_or(cost.clone(), |perk| format!("{perk} · {cost}"));
                let title = if nm.is_empty() {
                    crate::i18n::tr3("DESPERTAR", "AWAKENING", "DESPERTAR")
                } else {
                    &nm
                };
                self.banner(title, &detail, col);
            }
        }
        self.flash_add(0.28);
        self.chroma = 0.7;
        self.radial = 0.6;
        self.trauma = 0.6;
        self.vig = 0.3;
        self.lines = 0.8;
        self.lines_col = col;
        self.sfx.push(
            match m
                .fighters
                .iter()
                .find(|f| f.id == fighter)
                .map_or(1, |f| f.form)
            {
                0..=1 => "transform",
                2 => "transform2",
                _ => "transform3",
            },
        );
    }

    fn plain_burst(&mut self, f: &ume_engine::fighter::Fighter, col: [f32; 3]) {
        let (x, y, _) = Self::chest_of(f);
        let feet = f.pos.y + f.lane;
        self.pillar(f.pos.x, feet, col, quality::count(34));
        self.sheets.transform(f.pos.x, feet);
        self.spark_burst(
            x,
            y,
            1.0,
            quality::count(34),
            10.0,
            col,
            std::f32::consts::PI,
        );
        self.debris(f.pos.x, feet, quality::count(10), [0.7, 0.65, 0.6]);
        self.dust(
            f.pos.x,
            feet,
            quality::count(14),
            3.2,
            1.0,
            [0.85, 0.8, 0.75],
        );
        if quality::level() >= 2 {
            self.cracks(f.pos.x, feet, 1.0, 64.0);
            self.cracks(f.pos.x, feet, -1.0, 64.0);
        }
    }

    fn on_potential(&mut self, f: &ume_engine::fighter::Fighter) {
        let fury = f.potential.level == ume_engine::potential::PotentialLevel::Fury;
        let col = if fury {
            [1.0, 0.3, 0.2]
        } else {
            [0.45, 0.85, 1.0]
        };
        let (x, y, _) = Self::chest_of(f);
        let feet = f.pos.y + f.lane;
        for (i, r) in [60.0f32, 120.0].iter().enumerate() {
            self.ring(x, y, *r, 0.5 + i as f32 * 0.15, 2.4 - i as f32 * 0.6, col);
        }
        self.glow(x, y, if fury { 70.0 } else { 50.0 }, 0.6, col);
        self.spark_burst(
            x,
            y,
            1.0,
            quality::count(if fury { 26 } else { 16 }),
            8.0,
            col,
            std::f32::consts::PI,
        );
        self.pillar(f.pos.x, feet, col, quality::count(10));
        self.sheets.transform(f.pos.x, feet);
        let text = if fury {
            crate::i18n::tr3("MODO FÚRIA", "FURY MODE", "MODO FURIA")
        } else {
            crate::i18n::tr3(
                "POTENCIAL LIBERADO",
                "UNLEASHED POTENTIAL",
                "POTENCIAL LIBERADO",
            )
        };
        self.tag(x, y - 46.0, text, col);
        self.flash_add(0.25);
        self.chroma = self.chroma.max(0.35);
        self.trauma = (self.trauma + 0.15).min(0.5);
        self.lines = 0.5;
        self.lines_col = col;
        self.sfx.push("transform");
    }

    pub(super) fn pillar(&mut self, x: f32, feet: f32, col: [f32; 3], n: usize) {
        for _ in 0..n {
            let px = x + self.rr(-16.0, 16.0);
            let life = self.rr(0.7, 1.5);
            let vy = -self.rr(1.6, 5.0);
            let size = self.rr(1.0, 2.2);
            let c = if self.r() > 0.35 {
                col
            } else {
                [1.0, 1.0, 1.0]
            };
            let vx = self.rr(-0.25, 0.25);
            self.ember(px, feet, vx, vy, -0.012, life, size, c);
        }
        let rot = self.rr(0.0, TAU);
        self.parts.push(P {
            k: Kind::Glow,
            x,
            y: feet - 40.0,
            vx: 0.0,
            vy: -0.3,
            g: 0.0,
            life: 0.6,
            max: 0.6,
            size: 26.0,
            col,
            rot,
            vrot: 0.0,
            priority: self.priority,
        });
    }
}

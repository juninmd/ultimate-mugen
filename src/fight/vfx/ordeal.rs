use super::quality;
use super::Vfx;
use crate::i18n::tr3;
use std::f32::consts::PI;
use tones::{aura, color, CROWN, EMBER, GOLD, ICE, ROSE, SAKURA, STAR, STONE, VIOLET, WIND};
use ume_engine::matchs::{
    Match, OrdealEvent, PerilKind, Rite, GLOBE_REACH, PILLAR_STEP, SHOT_HIGH,
};

mod blossom;
mod bronze;
mod frost;
mod glasswork;
mod horde;
mod moonrise;
mod tones;

const SHOT_AT: f32 = -SHOT_HIGH;
const LANE_LOW: f32 = -10.0;
const LANE_HIGH: f32 = -110.0;

fn height(kind: PerilKind) -> f32 {
    if kind == PerilKind::Blade {
        LANE_HIGH
    } else {
        LANE_LOW
    }
}

impl Vfx {
    pub(super) fn on_ordeal(&mut self, event: &OrdealEvent, m: &Match) {
        let Some(rite) = m.ordeal.as_ref().map(|ordeal| ordeal.rite) else {
            return;
        };
        match *event {
            OrdealEvent::Immune { x, y, .. } => self.villain_shrugs(rite, x, y),
            OrdealEvent::Opened { fighter, x } => self.villain_opens(rite, fighter, x, m),
            OrdealEvent::Globe { fighter, x } => self.villain_recovers(rite, fighter, x, m),
            OrdealEvent::Warned { kind, .. } => self.sfx.push(match kind {
                PerilKind::Bolt => "tick",
                _ => "meter",
            }),
            OrdealEvent::Loosed { kind, x } => self.peril_loosed(rite, kind, x),
            OrdealEvent::Shaken { x } => self.tree_calls(x),
            OrdealEvent::Flayed { x, .. } => self.storm_flays(x),
            OrdealEvent::Rung { x } => self.bell_tolls(x),
            OrdealEvent::Cut { .. } => self.whole_field_cut(),
            OrdealEvent::Parried { x, .. } => self.cut_turned(x),
            OrdealEvent::Slashed { x, braced, .. } => self.cut_lands(x, braced),
            OrdealEvent::Dealt { x } => self.images_dealt(x, m),
            OrdealEvent::Popped { x } => self.image_pops(x),
            OrdealEvent::Lit { x } if rite == Rite::Mirage => self.lantern_flares(x),
            OrdealEvent::Lit { x } if rite == Rite::Whiteout => self.fire_starts(x),
            OrdealEvent::Lit { x } => self.fuse_burns(x),
            OrdealEvent::Doused { x } => self.fire_dies(x),
            OrdealEvent::Kindled { x, .. } => self.fists_kindle(x),
            OrdealEvent::Frozen { x, .. } => self.cold_takes(x),
            OrdealEvent::Chipped { x, .. } if rite == Rite::Whiteout => self.mantle_chips(x),
            OrdealEvent::Chipped { x, .. } if rite == Rite::Bloom => self.petals_thin(x),
            OrdealEvent::Bared { x, .. } if rite == Rite::Bloom => self.eye_catches(x),
            OrdealEvent::Bared { x, .. } => self.shadow_bared(x),
            OrdealEvent::Fired { x, dir } if rite == Rite::Moonless => self.mirror_flashes(x, dir),
            OrdealEvent::Fired { x, dir } => self.gun_fires(x, dir),
            OrdealEvent::Chipped { x, left } => self.pillar_cracks(x, left),
            OrdealEvent::Sent { wave } => self.guards_sent(wave),
            OrdealEvent::Felled { x, left } => self.guard_falls(x, left),
            OrdealEvent::Loosened { x } => self.rope_snaps(x),
            OrdealEvent::Crashed { x } => self.chandelier_crashes(x),
            OrdealEvent::Raised => self.pillars_rise(),
            OrdealEvent::Struck { kind, fighter, x } => {
                self.peril_strikes(rite, kind, fighter, x, m)
            }
        }
    }

    fn villain_shrugs(&mut self, rite: Rite, x: f32, y: f32) {
        let tone = match rite {
            Rite::Caldera => STONE,
            Rite::Throne => CROWN,
            Rite::Whiteout => ICE,
            Rite::Moonless => VIOLET,
            Rite::Mirage => ROSE,
            Rite::Toll => GOLD,
            Rite::Bloom => SAKURA,
            _ => WIND,
        };
        self.ring(x, y, 46.0, 0.28, 2.2, tone);
        self.glow(x, y, 26.0, 0.18, tone);
        self.tag(x, y - 26.0, tr3("IMUNE", "IMMUNE", "INMUNE"), tone);
        self.sfx.push("guard");
    }

    fn villain_recovers(&mut self, rite: Rite, fighter: u32, x: f32, m: &Match) {
        let tone = aura(rite);
        let foot = m
            .fighters
            .iter()
            .find(|f| f.id == fighter)
            .map_or(0.0, |f| f.pos.y);
        let y = foot - 50.0;
        self.ring(x, y, GLOBE_REACH * 0.6, 0.5, 5.0, tone);
        self.ring(x, foot, GLOBE_REACH, 0.7, 3.0, [1.0; 3]);
        self.light(x, y, 320.0, 0.6, tone);
        self.dust(x, foot, quality::count(18), 120.0, 3.0, [0.8, 0.92, 0.9]);
        self.spark_burst(x, y, 1.0, quality::count(26), 12.0, tone, PI);
        self.trauma = self.trauma.max(0.75);
        self.radial = self.radial.max(0.5);
        self.sfx.extend(["super", "guardbreak"]);
    }

    fn villain_opens(&mut self, rite: Rite, fighter: u32, x: f32, m: &Match) {
        let y = m
            .fighters
            .iter()
            .find(|f| f.id == fighter)
            .map_or(-50.0, |f| Self::chest_of(f).1);
        let (call, chips) = match rite {
            Rite::Deck => (
                tr3("EM CHEIO!", "DIRECT HIT!", "¡DE LLENO!"),
                [0.36, 0.24, 0.15],
            ),
            Rite::Throne => (
                tr3("ESCUDO CAIU!", "SHIELD DOWN!", "¡ESCUDO CAÍDO!"),
                [0.62, 0.45, 0.30],
            ),
            Rite::Whiteout => (
                tr3("DERRETEU!", "MELTED!", "¡DERRETIDO!"),
                [0.62, 0.86, 1.0],
            ),
            Rite::Moonless => (
                tr3("SOMBRA PRESA!", "SHADOW PINNED!", "¡SOMBRA ATRAPADA!"),
                [0.42, 0.28, 0.80],
            ),
            Rite::Mirage => (
                tr3("É ELA!", "THAT IS HER!", "¡ES ELLA!"),
                [1.0, 0.72, 0.82],
            ),
            Rite::Toll => (
                tr3("ABRIU A GUARDA!", "GUARD BROKEN!", "¡GUARDIA ABIERTA!"),
                [1.0, 0.86, 0.56],
            ),
            Rite::Bloom => (
                tr3("SEM PÉTALAS!", "NO PETALS!", "¡SIN PÉTALOS!"),
                [1.0, 0.80, 0.90],
            ),
            _ => (
                tr3("RACHOU!", "CRACKED!", "¡SE AGRIETÓ!"),
                [0.20, 0.13, 0.15],
            ),
        };
        self.ring(x, y, 150.0, 0.5, 5.0, EMBER);
        self.light(x, y, 260.0, 0.5, aura(rite));
        self.debris(x, y, quality::count(16), chips);
        self.spark_burst(x, y, 1.0, quality::count(30), 11.0, EMBER, PI);
        self.tag(x, y - 40.0, call, EMBER);
        self.trauma = self.trauma.max(0.7);
        self.radial = self.radial.max(0.4);
        self.sfx.extend(["guardbreak", "ko"]);
    }

    fn fuse_burns(&mut self, x: f32) {
        self.spark_burst(x, SHOT_AT, 1.0, quality::count(10), 5.0, EMBER, PI);
        self.sfx.push("meter");
    }

    fn gun_fires(&mut self, x: f32, dir: f32) {
        let muzzle = x + dir * 54.0;
        self.light(muzzle, SHOT_AT, 240.0, 0.35, EMBER);
        self.ring(muzzle, SHOT_AT, 60.0, 0.3, 3.0, EMBER);
        self.dust(
            muzzle,
            SHOT_AT,
            quality::count(12),
            50.0,
            3.0,
            [0.7, 0.78, 0.76],
        );
        self.spark_burst(muzzle, SHOT_AT, dir, quality::count(16), 10.0, EMBER, 0.7);
        self.trauma = self.trauma.max(0.5);
        self.sfx.extend(["thunder", "hitheavy"]);
    }

    fn pillar_cracks(&mut self, x: f32, left: i32) {
        let gone = left == 0;
        let force = if gone { 3 } else { 1 };
        self.debris(x, -70.0, quality::count(6 * force), [0.62, 0.56, 0.66]);
        self.spark_burst(x, -70.0, 1.0, quality::count(8 * force), 8.0, STAR, PI);
        self.ring(x, -70.0, if gone { 120.0 } else { 40.0 }, 0.35, 3.0, CROWN);
        self.sfx.push(if gone { "ko" } else { "hitheavy" });
        if gone {
            self.light(x, -90.0, 280.0, 0.5, STAR);
            self.dust(x, 0.0, quality::count(16), 60.0, 3.0, [0.72, 0.62, 0.74]);
            self.tag(
                x,
                -150.0,
                tr3("PILAR CAIU!", "PILLAR DOWN!", "¡PILAR CAÍDO!"),
                CROWN,
            );
            self.trauma = self.trauma.max(0.55);
        }
    }

    fn pillars_rise(&mut self) {
        for x in [-PILLAR_STEP, 0.0, PILLAR_STEP] {
            self.light(x, -100.0, 220.0, 0.6, CROWN);
            self.dust(x, 0.0, quality::count(8), 40.0, 2.0, [0.72, 0.62, 0.74]);
        }
        self.sfx.push("super");
    }

    fn peril_loosed(&mut self, rite: Rite, kind: PerilKind, x: f32) {
        let tone = color(rite, kind);
        match kind {
            PerilKind::Bolt => {
                self.light(x, -60.0, 260.0, 0.3, tone);
                self.debris(x, 0.0, quality::count(8), [0.35, 0.45, 0.5]);
                self.dust(x, 0.0, quality::count(6), 30.0, 2.0, [0.6, 0.7, 0.75]);
                self.trauma = self.trauma.max(0.35);
                self.sfx.push("thunder");
            }
            _ => {
                self.ring(x, height(kind), 70.0, 0.3, 2.4, tone);
                self.light(x, height(kind), 150.0, 0.35, tone);
                self.sfx.push("swingh");
            }
        }
    }

    fn peril_strikes(&mut self, rite: Rite, kind: PerilKind, fighter: u32, x: f32, m: &Match) {
        let y = m
            .fighters
            .iter()
            .find(|f| f.id == fighter)
            .map_or(-50.0, |f| Self::chest_of(f).1);
        self.ring(x, y, 80.0, 0.35, 3.0, color(rite, kind));
        self.glow(x, y, 44.0, 0.25, color(rite, kind));
        self.spark_burst(x, y, 1.0, quality::count(18), 9.0, color(rite, kind), PI);
        self.sfx.push("hitheavy");
    }
}

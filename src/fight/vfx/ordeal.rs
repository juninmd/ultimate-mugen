use super::quality;
use super::Vfx;
use crate::i18n::tr3;
use std::f32::consts::PI;
use ume_engine::matchs::{Match, OrdealEvent, PerilKind, Rite, GLOBE_REACH, SHOT_HIGH};

const WIND: [f32; 3] = [0.56, 1.0, 0.92];
const RAY: [f32; 3] = [1.0, 0.86, 0.36];
const BOLT: [f32; 3] = [0.74, 0.80, 1.0];
const LAVA: [f32; 3] = [1.0, 0.46, 0.12];
const TIDE: [f32; 3] = [1.0, 0.30, 0.10];
const EMBER: [f32; 3] = [1.0, 0.72, 0.28];
const GHOST: [f32; 3] = [0.30, 1.0, 0.76];
const SURF: [f32; 3] = [0.34, 0.86, 0.90];
const TIMBER: [f32; 3] = [1.0, 0.80, 0.46];
const SKIN: [f32; 3] = [0.86, 0.36, 0.72];
const STONE: [f32; 3] = [0.8, 0.66, 0.62];
const SHOT_AT: f32 = -SHOT_HIGH;
const LANE_LOW: f32 = -10.0;
const LANE_HIGH: f32 = -110.0;

fn color(rite: Rite, kind: PerilKind) -> [f32; 3] {
    match (rite, kind) {
        (Rite::Tempest, PerilKind::Ray) => RAY,
        (Rite::Tempest, PerilKind::Blade) => WIND,
        (Rite::Tempest, PerilKind::Bolt) => BOLT,
        (Rite::Caldera, PerilKind::Ray) => TIDE,
        (Rite::Caldera, PerilKind::Blade) => EMBER,
        (Rite::Caldera, PerilKind::Bolt) => LAVA,
        (Rite::Deck, PerilKind::Ray) => SURF,
        (Rite::Deck, PerilKind::Blade) => TIMBER,
        (Rite::Deck, PerilKind::Bolt) => SKIN,
    }
}

fn aura(rite: Rite) -> [f32; 3] {
    match rite {
        Rite::Tempest => WIND,
        Rite::Caldera => LAVA,
        Rite::Deck => GHOST,
    }
}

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
            OrdealEvent::Lit { x } => self.fuse_burns(x),
            OrdealEvent::Fired { x, dir } => self.gun_fires(x, dir),
            OrdealEvent::Struck { kind, fighter, x } => self.peril_strikes(rite, kind, fighter, x, m),
        }
    }

    fn villain_shrugs(&mut self, rite: Rite, x: f32, y: f32) {
        let tone = if rite == Rite::Caldera { STONE } else { WIND };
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
            Rite::Deck => (tr3("EM CHEIO!", "DIRECT HIT!", "¡DE LLENO!"), [0.36, 0.24, 0.15]),
            _ => (tr3("RACHOU!", "CRACKED!", "¡SE AGRIETÓ!"), [0.20, 0.13, 0.15]),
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
        self.dust(muzzle, SHOT_AT, quality::count(12), 50.0, 3.0, [0.7, 0.78, 0.76]);
        self.spark_burst(muzzle, SHOT_AT, dir, quality::count(16), 10.0, EMBER, 0.7);
        self.trauma = self.trauma.max(0.5);
        self.sfx.extend(["thunder", "hitheavy"]);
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

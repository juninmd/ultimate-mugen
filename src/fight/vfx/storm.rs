use super::quality;
use super::Vfx;
use crate::i18n::tr3;
use std::f32::consts::PI;
use ume_engine::matchs::{Match, PerilKind, StormEvent, GLOBE_REACH};

const WIND: [f32; 3] = [0.56, 1.0, 0.92];
const RAY: [f32; 3] = [1.0, 0.86, 0.36];
const BOLT: [f32; 3] = [0.74, 0.80, 1.0];
const LANE_LOW: f32 = -10.0;
const LANE_HIGH: f32 = -110.0;

fn color(kind: PerilKind) -> [f32; 3] {
    match kind {
        PerilKind::Ray => RAY,
        PerilKind::Blade => WIND,
        PerilKind::Bolt => BOLT,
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
    pub(super) fn on_storm(&mut self, event: &StormEvent, m: &Match) {
        match *event {
            StormEvent::Immune { x, y, .. } => self.storm_shrugs(x, y),
            StormEvent::Globe { fighter, x } => self.wind_globe(fighter, x, m),
            StormEvent::Warned { kind, .. } => self.sfx.push(match kind {
                PerilKind::Bolt => "tick",
                _ => "meter",
            }),
            StormEvent::Loosed { kind, x } => self.peril_loosed(kind, x),
            StormEvent::Struck { kind, fighter, x } => self.peril_strikes(kind, fighter, x, m),
        }
    }

    fn storm_shrugs(&mut self, x: f32, y: f32) {
        self.ring(x, y, 46.0, 0.28, 2.2, WIND);
        self.glow(x, y, 26.0, 0.18, WIND);
        self.tag(x, y - 26.0, tr3("IMUNE", "IMMUNE", "INMUNE"), WIND);
        self.sfx.push("guard");
    }

    fn wind_globe(&mut self, fighter: u32, x: f32, m: &Match) {
        let foot = m
            .fighters
            .iter()
            .find(|f| f.id == fighter)
            .map_or(0.0, |f| f.pos.y);
        let y = foot - 50.0;
        self.ring(x, y, GLOBE_REACH * 0.6, 0.5, 5.0, WIND);
        self.ring(x, foot, GLOBE_REACH, 0.7, 3.0, [1.0; 3]);
        self.light(x, y, 320.0, 0.6, WIND);
        self.dust(x, foot, quality::count(18), 120.0, 3.0, [0.8, 0.92, 0.9]);
        self.spark_burst(x, y, 1.0, quality::count(26), 12.0, WIND, PI);
        self.trauma = self.trauma.max(0.75);
        self.radial = self.radial.max(0.5);
        self.sfx.extend(["super", "guardbreak"]);
    }

    fn peril_loosed(&mut self, kind: PerilKind, x: f32) {
        let tone = color(kind);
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

    fn peril_strikes(&mut self, kind: PerilKind, fighter: u32, x: f32, m: &Match) {
        let y = m
            .fighters
            .iter()
            .find(|f| f.id == fighter)
            .map_or(-50.0, |f| Self::chest_of(f).1);
        self.ring(x, y, 80.0, 0.35, 3.0, color(kind));
        self.glow(x, y, 44.0, 0.25, color(kind));
        self.spark_burst(x, y, 1.0, quality::count(18), 9.0, color(kind), PI);
        self.sfx.push("hitheavy");
    }
}

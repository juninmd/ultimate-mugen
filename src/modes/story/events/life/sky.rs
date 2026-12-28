use ume_engine::matchs::Match;
use ume_engine::stage_objects::{StageZone, StageZoneKind};

const FADE_TICKS: f32 = 90.0;
const PUDDLES: [(f32, f32); 4] = [(-0.36, 0.2), (-0.1, 0.75), (0.16, 0.35), (0.38, 0.8)];
const PUDDLE_WIDE: f32 = 40.0;
const PUDDLE_DEEP: f32 = 9.0;
const SLIDE: f32 = 0.07;
const THUNDER_EVERY: i32 = 340;
const THIRST_EVERY: i32 = 30;
const THIRST: f32 = 0.006;
const GUST_TICKS: i32 = 150;
const GUST_CYCLE: i32 = 260;
const PUSH: f32 = 0.75;
const PUSH_IN_THE_AIR: f32 = 1.7;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Weather {
    #[default]
    Clear,
    Rain,
    Heat,
    Wind {
        way: f32,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sky {
    pub weather: Weather,
    pub strength: f32,
    pub clock: i32,
}

pub fn wets(zone: &StageZone) -> bool {
    matches!(zone.kind, StageZoneKind::IceFloor { .. })
}

impl Sky {
    pub fn is_clear(&self) -> bool {
        self.weather == Weather::Clear
    }

    pub fn turn(&mut self, weather: Weather, m: &mut Match) {
        *self = Sky {
            weather,
            ..Sky::default()
        };
        if weather != Weather::Rain {
            return;
        }
        for (across, deep) in PUDDLES {
            let slide = StageZoneKind::IceFloor { boost: SLIDE };
            let x = m.stage.start_x + across * m.view_w;
            let mut puddle = StageZone::new(slide, x, PUDDLE_WIDE);
            puddle.lane = m.lanes.far + (m.lanes.near - m.lanes.far) * deep;
            puddle.depth = PUDDLE_DEEP;
            m.objects.add_zone(puddle);
        }
    }

    pub fn gust(&self) -> f32 {
        let phase = self.clock % GUST_CYCLE;
        if phase >= GUST_TICKS {
            return 0.0;
        }
        (phase as f32 / GUST_TICKS as f32 * std::f32::consts::PI).sin()
    }

    pub fn step(&mut self, m: &mut Match, sounds: &mut Vec<&'static str>) {
        if self.is_clear() {
            return;
        }
        self.clock += 1;
        self.strength = (self.strength + 1.0 / FADE_TICKS).min(1.0);
        match self.weather {
            Weather::Rain if self.clock % THUNDER_EVERY == 60 => sounds.push("thunder"),
            Weather::Heat if self.clock % THIRST_EVERY == 0 => {
                for f in m.fighters.iter_mut().filter(|f| !f.is_helper && f.alive) {
                    f.add_power_local(-f.power_max * THIRST);
                }
            }
            Weather::Wind { way } => {
                if self.clock % GUST_CYCLE == 1 {
                    sounds.push("gust");
                }
                self.blow(m, way);
            }
            _ => {}
        }
    }

    fn blow(&self, m: &mut Match, way: f32) {
        let push = self.gust() * self.strength * way;
        let (left, right) = (m.stage.bound_left, m.stage.bound_right);
        for f in m.fighters.iter_mut().filter(|f| !f.is_helper && f.alive) {
            let hold = if f.pos.y < -2.0 {
                PUSH_IN_THE_AIR
            } else if f.state_type == 'C' || f.state_type == 'L' {
                0.0
            } else {
                PUSH
            };
            let x = f.pos.x + push * hold;
            if x > left && x < right {
                f.pos.x = x;
            }
        }
    }

    pub fn clear_up(&mut self, m: &mut Match) {
        self.strength *= 0.96;
        m.objects.zones.retain(|zone| !wets(zone));
    }
}

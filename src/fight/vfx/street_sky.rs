use super::{Vfx, Weather};
use crate::story::events::life::{Sky, Weather as Street};
use crate::story::events::{catalog, Thing};
use ume_engine::matchs::Match;
use ume_engine::stage_objects::{Course, Danger, ObjectEvent};

const SMOKE: [f32; 3] = [0.62, 0.6, 0.66];
const SPLASH: [f32; 3] = [0.72, 0.86, 1.0];
const DUST: [f32; 3] = [0.78, 0.68, 0.54];
const SIREN: [[f32; 3]; 2] = [[1.0, 0.24, 0.24], [0.3, 0.5, 1.0]];
const SMOKE_EVERY: i64 = 4;
const SPLASH_EVERY: i64 = 6;
const RUNNING: f32 = 1.0;
const EASE: f32 = 0.03;

#[derive(Default)]
pub struct StreetSky {
    own: Option<Weather>,
    pub heat: f32,
    pub gloom: f32,
}

impl StreetSky {
    pub fn tint(&self, [r, g, b]: [f32; 3]) -> [f32; 3] {
        let (heat, gloom) = (self.heat, self.gloom);
        [
            r * (1.0 + heat * 0.12 - gloom * 0.16),
            g * (1.0 + heat * 0.02 - gloom * 0.1),
            b * (1.0 - heat * 0.16 - gloom * 0.02),
        ]
    }
}

fn exhaust(d: &Danger, thing: &Thing) -> Option<(f32, f32)> {
    let Course::Rolls { speed, .. } = d.course else {
        return None;
    };
    let moving = thing.smoke && d.warn == 0 && d.hold == 0;
    moving.then(|| (d.x - speed.signum() * thing.half_width, d.lane - 8.0))
}

impl Vfx {
    pub fn street_sky(&mut self, m: &Match, sky: &Sky) {
        let own = *self.street.own.get_or_insert(self.weather);
        let wanted = match sky.weather {
            Street::Rain => Weather::Rain,
            Street::Wind { .. } => Weather::Wind,
            Street::Clear | Street::Heat => own,
        };
        let shown = sky.strength > 0.05;
        self.weather = if shown { wanted } else { own };
        let aim = |on: bool| if on { sky.strength } else { 0.0 };
        let (hot, wet) = (
            aim(sky.weather == Street::Heat),
            aim(sky.weather == Street::Rain),
        );
        self.street.heat += (hot - self.street.heat) * EASE;
        self.street.gloom += (wet - self.street.gloom) * EASE;
        if wet > 0.3 && m.game_time % SPLASH_EVERY == 0 {
            for f in m
                .roots()
                .filter(|f| f.alive && f.pos.y >= -0.5 && f.vel.x.abs() > RUNNING)
            {
                self.dust(f.pos.x, f.lane, 3, 1.4, 0.9, SPLASH);
            }
        }
        for event in &m.objects.events {
            if let ObjectEvent::Quaked { .. } = event {
                for across in [-0.4, -0.2, 0.0, 0.2, 0.4] {
                    let x = m.stage.start_x + across * m.view_w;
                    self.dust(x, m.lanes.near * across, 7, 2.4, 1.2, DUST);
                    self.debris(x, m.lanes.near * across - 6.0, 4, DUST);
                }
                self.trauma = 1.0;
                self.sfx.push("quake");
            }
        }
        if m.game_time % SMOKE_EVERY == 0 {
            self.exhausts(m);
        }
    }

    fn exhausts(&mut self, m: &Match) {
        for d in &m.objects.dangers {
            let Some(thing) = catalog().thing(d.kind) else {
                continue;
            };
            if let Some((x, y)) = exhaust(d, thing) {
                self.dust(x, y, 2, 0.8, 0.5, SMOKE);
            }
            if thing.sound == "siren" && d.warn == 0 {
                let lamp = SIREN[(d.age as usize / 9) % 2];
                self.glow(d.x, d.lane - thing.size[1] * 0.92, 60.0, 0.16, lamp);
            }
        }
    }
}

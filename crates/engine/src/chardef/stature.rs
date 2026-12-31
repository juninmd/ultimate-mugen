use super::{CharDef, Sprite};

pub const STANDING_HEIGHT: f32 = 76.0;
const USUAL_HEIGHT: f32 = 100.0;
const STANDING: i32 = 0;
const CLOSE_ENOUGH: f32 = 0.02;
const FIT_RANGE: [f32; 2] = [0.4, 2.2];
const STATURE_RANGE: [f32; 2] = [0.5, 1.6];
const WHOLE_VIEW: [f32; 2] = [300.0, 200.0];
const SCREEN_SHAPE: f32 = 4.0 / 3.0;
const TALLER_THAN_ANY_BEAM: f32 = 480.0;
const MIDDLE: std::ops::Range<f32> = 0.1..0.9;
const STRIDES: [&str; 4] = [
    "velocity.walk.fwd.x",
    "velocity.walk.back.x",
    "velocity.run.fwd.x",
    "velocity.run.back.x",
];
const LEAPS: [&str; 18] = [
    "velocity.run.fwd.y",
    "velocity.run.back.y",
    "velocity.jump.y",
    "velocity.jump.neu.x",
    "velocity.jump.neu.y",
    "velocity.jump.back.x",
    "velocity.jump.fwd.x",
    "velocity.runjump.y",
    "velocity.runjump.back.x",
    "velocity.runjump.back.y",
    "velocity.runjump.fwd.x",
    "velocity.runjump.fwd.y",
    "velocity.airjump.y",
    "velocity.airjump.neu.x",
    "velocity.airjump.back.x",
    "velocity.airjump.back.y",
    "velocity.airjump.fwd.x",
    "velocity.airjump.fwd.y",
];

impl CharDef {
    pub fn standing_height(&self) -> Option<f32> {
        let mut tops: Vec<f32> = self
            .anims
            .get(&STANDING)?
            .frames
            .iter()
            .filter_map(|frame| {
                let sprite = self.sprites.get(&(frame.group, frame.index))?;
                Some((sprite.axis_y * sprite.scale * frame.yscale.abs() - frame.y) * self.scale_y)
            })
            .filter(|top| *top > 1.0)
            .collect();
        tops.sort_by(f32::total_cmp);
        tops.get(tops.len() / 2).map(|top| top * self.units())
    }

    pub fn stand_as_tall_as(&mut self, stature: f32) {
        if self.sprites.is_empty() {
            return;
        }
        let height = self
            .standing_height()
            .unwrap_or(USUAL_HEIGHT * self.scale_y * self.units());
        self.fit_by(STANDING_HEIGHT * stature.clamp(STATURE_RANGE[0], STATURE_RANGE[1]) / height);
    }

    pub fn fit_by(&mut self, wanted: f32) {
        if !wanted.is_finite() || (wanted - 1.0).abs() < CLOSE_ENOUGH {
            return;
        }
        let fit = wanted.clamp(FIT_RANGE[0], FIT_RANGE[1]);
        self.fit *= fit;
        self.keep_pace(&STRIDES, fit);
        self.keep_pace(&LEAPS, fit.sqrt());
    }

    pub fn fills_view(&self, sprite: &Sprite, scale: [f32; 2]) -> bool {
        let k = sprite.scale * self.units() / self.fit;
        if starts_at_the_body(sprite, k) {
            return false;
        }
        sprite.width * k * self.scale_x * scale[0].abs() >= WHOLE_VIEW[0]
            && sprite.height * k * self.scale_y * scale[1].abs() >= WHOLE_VIEW[1]
    }

    pub fn covers_view(&self, anim: i32, xscale: f32, yscale: f32) -> bool {
        let first = self.anims.get(&anim).and_then(|anim| anim.frames.first());
        let sprite = first.and_then(|frame| self.sprites.get(&(frame.group, frame.index)));
        sprite.is_some_and(|sprite| {
            self.fills_view(sprite, [xscale / self.scale_x, yscale / self.scale_y])
        })
    }

    fn keep_pace(&mut self, names: &[&str], by: f32) {
        for name in names {
            if let Some(speed) = self.constants.get_mut(*name) {
                *speed /= by as f64;
            }
        }
    }
}

fn starts_at_the_body(sprite: &Sprite, k: f32) -> bool {
    let screen = (sprite.width / sprite.height - SCREEN_SHAPE).abs() < 0.01
        || sprite.height * k >= TALLER_THAN_ANY_BEAM;
    !screen
        && !MIDDLE.contains(&(sprite.axis_x / sprite.width))
        && MIDDLE.contains(&(sprite.axis_y / sprite.height))
}

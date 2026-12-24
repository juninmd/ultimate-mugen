use crate::chardef::Source;
use crate::fighter::Fighter;
use crate::matchs::Match;

const STANDING: i32 = 0;
const SHORTEST: f32 = 92.0;
const MOST_GROWTH: f32 = 2.2;

fn standing_height(f: &Fighter) -> Option<f32> {
    let frame = f.def.anims.get(&STANDING)?.frames.first()?;
    let sprite = f.def.sprites.get(&(frame.group, frame.index))?;
    let height = sprite.axis_y * sprite.scale * f.c("size.yscale", 1.0) * f.lscl;
    (height > 1.0).then_some(height)
}

impl Match {
    pub(crate) fn even_out_sizes(&mut self) {
        for f in self.fighters.iter_mut().filter(|f| !f.is_helper && f.def.source == Source::Mugen) {
            if let Some(height) = standing_height(f) {
                f.lscl *= (SHORTEST / height).clamp(1.0, MOST_GROWTH);
            }
        }
    }
}

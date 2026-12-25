use ume_engine::chardef::AnimFrame;
use ume_engine::fighter::Fighter;

const BODY_SHARE: f32 = 0.7;
const FLOOR_LINE: f32 = 0.88;
const SIDE_ROOM: f32 = 96.0;

fn drawn_height(f: &Fighter, frame: &AnimFrame) -> f32 {
    let def = &f.anim_def;
    def.sprites
        .get(&(frame.group, frame.index))
        .map_or(0.0, |sprite| {
            sprite.axis_y * sprite.scale * def.scale_y * f.lscl
        })
}

fn believable(f: &Fighter, height: f32) -> f32 {
    let known = f.def.c("size.height", 60.0) as f32 * f.lscl;
    height.clamp(known * 0.8, known * 2.4)
}

pub fn standing_height(f: &Fighter) -> f32 {
    let idle = f
        .anim_def
        .anims
        .get(&0)
        .and_then(|idle| idle.frames.first());
    believable(f, idle.map_or(0.0, |frame| drawn_height(f, frame)))
}

fn posing_height(f: &Fighter) -> f32 {
    let frames = f.anim().into_iter().flat_map(|anim| &anim.frames);
    let tallest = frames
        .map(|frame| drawn_height(f, frame))
        .fold(0.0, f32::max);
    believable(f, tallest).max(standing_height(f))
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Figure {
    pub x: f32,
    pub feet: f32,
    pub height: f32,
    pub span: f32,
}

impl Figure {
    pub fn around<'a>(fighters: impl Iterator<Item = &'a Fighter>) -> Option<Figure> {
        let (mut lo, mut hi, mut feet, mut height) = (f32::MAX, f32::MIN, f32::MIN, 0.0f32);
        for f in fighters {
            lo = lo.min(f.pos.x);
            hi = hi.max(f.pos.x);
            feet = feet.max(f.pos.y + f.lane);
            height = height.max(posing_height(f));
        }
        (lo <= hi).then_some(Figure {
            x: (lo + hi) * 0.5,
            feet,
            height,
            span: hi - lo,
        })
    }

    pub fn closest_zoom(&self, view: (f32, f32)) -> f32 {
        let tall = BODY_SHARE * view.1 / self.height.max(1.0);
        let wide = view.0 / (self.span + SIDE_ROOM);
        tall.min(wide).max(1.0)
    }
}

pub fn center_above(feet: f32, view_h: f32, zoom: f32) -> f32 {
    feet - (FLOOR_LINE - 0.5) * view_h / zoom.max(1.0)
}

pub fn keep_inside(center: f32, size: f32, zoom: f32) -> f32 {
    let half = size * 0.5 / zoom.max(1.0);
    center.clamp(half, size - half)
}

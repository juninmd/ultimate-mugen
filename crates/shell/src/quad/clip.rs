use super::{with, Vec2};
use ume_render::Clip;

pub fn set_clip(corners: Option<&[Vec2]>) {
    let clip = corners
        .and_then(|corners| Clip::convex(&corners.iter().map(|p| [p.x, p.y]).collect::<Vec<_>>()));
    with(|f| f.canvas.batch.clip = clip);
}

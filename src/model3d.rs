use crate::render::Gfx;
use ume_engine::fighter::Fighter;
use ume_engine::matchs::Match;

#[cfg(feature = "model3d")]
mod active;
#[cfg(feature = "model3d")]
mod airport;
#[cfg(feature = "model3d")]
mod aura;
#[cfg(feature = "model3d")]
mod bindings;
#[cfg(feature = "model3d")]
mod canvas;
#[cfg(feature = "model3d")]
mod cloth;
#[cfg(feature = "model3d")]
mod face;
#[cfg(feature = "model3d")]
mod fade;
#[cfg(feature = "model3d")]
mod fit;
#[cfg(feature = "model3d")]
pub(crate) mod live;
#[cfg(feature = "model3d")]
mod portrait;
#[cfg(feature = "model3d")]
mod pose_pick;
#[cfg(feature = "model3d")]
mod specs;
#[cfg(feature = "model3d")]
mod trail;

#[cfg(feature = "model3d")]
pub(crate) fn draw(g: &mut Gfx, m: &Match, f: &Fighter, shx: f32, shy: f32) -> bool {
    active::draw(g, m, f, shx, shy)
}

#[cfg(not(feature = "model3d"))]
pub(crate) fn draw(_: &mut Gfx, _: &Match, _: &Fighter, _: f32, _: f32) -> bool {
    false
}

#[cfg(feature = "model3d")]
pub(crate) fn is_3d(id: &str) -> bool {
    specs::exists(id.trim_start_matches("umf:"))
}

#[cfg(not(feature = "model3d"))]
pub(crate) fn is_3d(_: &str) -> bool {
    false
}

#[cfg(feature = "model3d")]
fn is_loaded(id: &str) -> bool {
    specs::loaded(id.trim_start_matches("umf:"))
}

#[cfg(feature = "model3d")]
pub(crate) fn draw_fit(
    id: &str,
    anim: i32,
    ticks: i32,
    center_x: f32,
    bottom: f32,
    height: f32,
    mirror: bool,
) -> bool {
    draw_tinted(
        id,
        anim,
        ticks,
        [center_x, bottom, height],
        mirror,
        crate::gfx::WHITE,
    )
}

#[cfg(feature = "model3d")]
pub(crate) fn draw_tinted(
    id: &str,
    anim: i32,
    ticks: i32,
    at: [f32; 3],
    mirror: bool,
    tint: crate::gfx::Color,
) -> bool {
    is_3d(id) && (fit::draw(id, anim, ticks, at, mirror, tint) || !is_loaded(id))
}

#[cfg(not(feature = "model3d"))]
pub(crate) fn draw_tinted(
    _: &str,
    _: i32,
    _: i32,
    _: [f32; 3],
    _: bool,
    _: crate::gfx::Color,
) -> bool {
    false
}

#[cfg(not(feature = "model3d"))]
pub(crate) fn draw_fit(_: &str, _: i32, _: i32, _: f32, _: f32, _: f32, _: bool) -> bool {
    false
}

#[cfg(feature = "model3d")]
pub(crate) fn draw_move_loop(
    id: &str,
    anim: i32,
    ticks: i32,
    center_x: f32,
    bottom: f32,
    height: f32,
) -> bool {
    is_3d(id) && fit::draw_loop(id, anim, ticks, center_x, bottom, height, false)
}

#[cfg(not(feature = "model3d"))]
pub(crate) fn draw_move_loop(_: &str, _: i32, _: i32, _: f32, _: f32, _: f32) -> bool {
    false
}

#[cfg(feature = "model3d")]
pub(crate) fn portrait(id: &str) -> Option<ume_engine::chardef::Sprite> {
    portrait::portrait(id.trim_start_matches("umf:"))
}

#[cfg(not(feature = "model3d"))]
pub(crate) fn portrait(_: &str) -> Option<ume_engine::chardef::Sprite> {
    None
}

#[cfg(feature = "model3d")]
pub(crate) fn face_of_form(id: &str, form: u8) -> Option<ume_engine::chardef::Sprite> {
    face::of_form(id.trim_start_matches("umf:"), form > 0)
}

#[cfg(not(feature = "model3d"))]
pub(crate) fn face_of_form(_: &str, _: u8) -> Option<ume_engine::chardef::Sprite> {
    None
}

#[cfg(feature = "model3d")]
pub(crate) fn hud_portrait(
    def: &ume_engine::chardef::CharDef,
) -> Option<(
    ume_engine::chardef::Sprite,
    std::sync::Arc<ume_engine::chardef::ImageData>,
    bool,
)> {
    let sprite = portrait(&def.id)?;
    let image = sprite.image.clone()?;
    Some((sprite, image, true))
}

#[cfg(not(feature = "model3d"))]
pub(crate) fn hud_portrait(
    _: &ume_engine::chardef::CharDef,
) -> Option<(
    ume_engine::chardef::Sprite,
    std::sync::Arc<ume_engine::chardef::ImageData>,
    bool,
)> {
    None
}

#[cfg(feature = "model3d")]
pub(crate) fn airport_backdrop(time: i64, x: f32, y: f32, w: f32, h: f32) -> bool {
    airport::draw(time, x, y, w, h)
}

#[cfg(not(feature = "model3d"))]
pub(crate) fn airport_backdrop(_: i64, _: f32, _: f32, _: f32, _: f32) -> bool {
    false
}

#[cfg(feature = "model3d")]
pub(crate) fn airport_still() -> Option<std::sync::Arc<ume_engine::chardef::ImageData>> {
    airport::still()
}

#[cfg(feature = "model3d")]
pub(crate) fn warm(m: &Match) {
    live::warm(m);
}

#[cfg(not(feature = "model3d"))]
pub(crate) fn warm(_: &Match) {}

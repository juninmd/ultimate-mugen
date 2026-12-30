pub const ADVANTAGE: f32 = 0.8;
pub const PASSIVE: f32 = 0.85;
pub const GUARD: f32 = 0.9;

pub fn hud<T>(draw: impl FnOnce() -> T) -> T {
    ume_shell::alpha_scale::with(crate::tweaks::current().hud_opacity, draw)
}

pub fn effective_alpha(setting: f32, relative: f32) -> f32 {
    (setting * relative).clamp(0.0, 1.0)
}

pub fn scope<T>(scale: f32, draw: impl FnOnce() -> T) -> T {
    let alpha = effective_alpha(ume_shell::alpha_scale::current(), scale);
    ume_shell::alpha_scale::with(alpha, draw)
}

#[cfg(test)]
#[path = "opacity_tests.rs"]
mod hud_opacity;

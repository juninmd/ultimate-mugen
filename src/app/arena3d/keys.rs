use ume_arena3d::Intent;
use ume_engine::input::k;

pub const LIGHT: u32 = k::X;
pub const HEAVY: u32 = k::Y;
pub const WAVE: u32 = k::B;
pub const JUMP: u32 = k::A;
pub const DODGE: u32 = k::Z | k::SLOT3;
pub const GUARD: u32 = k::C | k::GUARD | k::SLOT1;
pub const SPECIAL: u32 = k::D2 | k::SLOT4;
pub const CAMERA: u32 = k::T;

pub fn intent(held: u32, pressed: u32) -> Intent {
    let axis = |plus: u32, minus: u32| f32::from(u8::from(held & plus != 0)) - f32::from(u8::from(held & minus != 0));
    let (x, z) = (axis(k::R, k::L), axis(k::U, k::D));
    let length = x.hypot(z).max(1.0);
    let hit = |bits: u32| pressed & bits != 0;
    Intent {
        x: x / length,
        z: z / length,
        light: hit(LIGHT),
        heavy: hit(HEAVY),
        wave: hit(WAVE),
        special: hit(SPECIAL),
        jump: hit(JUMP),
        dash: hit(DODGE),
        dash_held: held & DODGE != 0,
        guard: held & GUARD != 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagonals_are_not_faster_and_opposites_cancel() {
        let diagonal = intent(k::R | k::U, 0);
        assert!((diagonal.x.hypot(diagonal.z) - 1.0).abs() < 1e-6);
        assert_eq!(intent(k::L | k::R, 0).x, 0.0);
    }

    #[test]
    fn holding_a_button_attacks_once_but_keeps_guarding_and_running() {
        let held = intent(LIGHT | k::C | k::Z, 0);
        assert!(!held.light && !held.dash);
        assert!(held.guard && held.dash_held);
    }

    #[test]
    fn every_action_has_its_own_buttons() {
        let all = [LIGHT, HEAVY, WAVE, JUMP, DODGE, GUARD, SPECIAL, CAMERA];
        assert_eq!(all.iter().map(|b| b.count_ones()).sum::<u32>(), all.iter().fold(0, |m, b| m | b).count_ones());
    }
}

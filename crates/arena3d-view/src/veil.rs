use glam::{Vec2, Vec3};
use ume_arena3d::{Pillar, PILLARS};

const CLEARANCE: f32 = 1.15;
const PACE: f32 = 7.0;
pub const DEPTH: f32 = 4.45;

#[derive(Default)]
pub struct Veil {
    sunk: [f32; PILLARS],
}

fn covers(pillar: Vec2, eye: Vec2, target: Vec2) -> bool {
    let sight = target - eye;
    let along = ((pillar - eye).dot(sight) / sight.length_squared().max(1e-4)).clamp(0.0, 1.0);
    let ahead = (target - pillar).length() > 0.9 && along < 1.0;
    ahead && (eye + sight * along - pillar).length() < CLEARANCE
}

impl Veil {
    pub fn update(&mut self, dt: f32, pillars: &[Pillar], eye: Vec3, targets: [Vec3; 2]) {
        let flat = |v: Vec3| Vec2::new(v.x, v.z);
        for (sunk, pillar) in self.sunk.iter_mut().zip(pillars) {
            let hides = targets.iter().any(|target| covers(Vec2::new(pillar.x, pillar.z), flat(eye), flat(*target)));
            let goal = if hides { 1.0 } else { 0.0 };
            *sunk += (goal - *sunk).clamp(-dt * PACE * 0.4, dt * PACE);
        }
    }

    pub fn depth(&self, pillar: usize) -> f32 {
        let k = self.sunk[pillar];
        k * k * (3.0 - 2.0 * k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EYE: Vec2 = Vec2::new(0.0, -6.0);

    #[test]
    fn only_a_pillar_between_the_camera_and_a_fighter_covers() {
        assert!(covers(Vec2::new(0.4, -2.0), EYE, Vec2::ZERO));
        assert!(!covers(Vec2::new(0.0, 3.0), EYE, Vec2::ZERO));
        assert!(!covers(Vec2::new(4.0, -2.0), EYE, Vec2::ZERO));
        assert!(!covers(Vec2::new(0.0, -9.0), EYE, Vec2::ZERO));
    }

    #[test]
    fn a_fighter_leaning_on_a_pillar_keeps_it_standing() {
        assert!(!covers(Vec2::new(0.85, -0.1), EYE, Vec2::ZERO));
    }
}

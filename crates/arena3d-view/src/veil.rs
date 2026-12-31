use glam::{Vec2, Vec3};

pub const PILLARS: usize = 6;
pub const SPOTS: [[f32; 2]; PILLARS] = [
    [4.6, 7.97],
    [9.2, 0.0],
    [4.6, -7.97],
    [-4.6, -7.97],
    [-9.2, 0.0],
    [-4.6, 7.97],
];
const CROWDED: f32 = 1.6;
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
    pub fn update(&mut self, dt: f32, eye: Vec3, targets: [Vec3; 2]) {
        let flat = |v: Vec3| Vec2::new(v.x, v.z);
        for (sunk, pillar) in self.sunk.iter_mut().zip(SPOTS.map(Vec2::from)) {
            let hides = targets.iter().any(|target| {
                (flat(*target) - pillar).length() < CROWDED
                    || covers(pillar, flat(eye), flat(*target))
            });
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
    fn a_pillar_sinks_before_a_fighter_walks_into_it() {
        let [x, z] = SPOTS[1];
        let mut veil = Veil::default();
        (0..60).for_each(|_| {
            veil.update(
                1.0 / 60.0,
                Vec3::new(0.0, 2.0, 30.0),
                [Vec3::new(x - 1.0, 0.0, z), Vec3::ZERO],
            )
        });
        assert_eq!(veil.depth(1), 1.0);
        assert_eq!(veil.depth(4), 0.0);
    }
}

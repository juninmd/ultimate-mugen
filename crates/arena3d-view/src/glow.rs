use glam::Vec3;
use ume_render::scene3d::FxVertex;

pub struct Glow<'a> {
    pub eye: Vec3,
    pub out: &'a mut Vec<FxVertex>,
}

const DIM: f32 = 1.2;
const FULL: f32 = 5.0;

impl Glow<'_> {
    pub fn corner(&mut self, place: Vec3, color: [u8; 4]) {
        let near = ((place.distance(self.eye) - DIM) / (FULL - DIM)).clamp(0.0, 1.0);
        let dim = |v: u8| (f32::from(v) * near) as u8;
        let [r, g, b, a] = color;
        self.out.push(FxVertex {
            position: place.to_array(),
            color: [dim(r), dim(g), dim(b), a],
        });
    }

    pub fn quad(&mut self, corners: [(Vec3, [u8; 4]); 4]) {
        for n in [0, 1, 2, 1, 3, 2] {
            self.corner(corners[n].0, corners[n].1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_burst_against_the_lens_does_not_flash_the_screen() {
        let mut out = Vec::new();
        let mut glow = Glow {
            eye: Vec3::ZERO,
            out: &mut out,
        };
        for reach in [0.5, 3.0, 8.0] {
            glow.corner(Vec3::Z * reach, [200, 200, 200, 0]);
        }
        let light: Vec<u8> = out.iter().map(|v| v.color[0]).collect();
        assert_eq!((light[0], light[2]), (0, 200));
        assert!(light[1] > 60 && light[1] < 120);
    }
}

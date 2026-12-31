use crate::camera::Camera;
use crate::scene::Facing;
use std::f32::consts::FRAC_PI_2;

#[derive(Clone, Copy, Debug)]
pub struct View {
    camera: Camera,
    yaw: (f32, f32),
    pitch: (f32, f32),
    reach: f32,
    origin: [f32; 2],
}

impl View {
    pub fn new(camera: Camera, facing: Facing, origin: [f32; 2]) -> View {
        let side = match facing {
            Facing::Right => FRAC_PI_2,
            Facing::Left => -FRAC_PI_2,
        };
        View {
            yaw: (camera.yaw_offset + side).sin_cos(),
            pitch: camera.pitch.sin_cos(),
            reach: camera.lens / camera.span,
            camera,
            origin,
        }
    }

    pub(crate) fn turn(&self, p: [f32; 3]) -> [f32; 3] {
        let ((s, c), (sp, cp)) = (self.yaw, self.pitch);
        let (x, z) = (p[0] * c + p[2] * s, -p[0] * s + p[2] * c);
        let dy = p[1] - self.camera.pivot;
        let (y, z) = (dy * cp - z * sp, dy * sp + z * cp);
        let near = if self.reach == 0.0 {
            1.0
        } else {
            1.0 / (1.0 - z * self.reach).max(0.35)
        };
        [x * near, y * near + self.camera.pivot, z]
    }

    pub(crate) fn flat(&self, turned: [f32; 3]) -> [f32; 2] {
        [
            self.origin[0] + turned[0] * self.camera.pixels_per_unit,
            self.origin[1] - (turned[1] - self.camera.floor) * self.camera.pixels_per_unit,
        ]
    }

    pub fn point(&self, p: [f32; 3]) -> [f32; 2] {
        self.flat(self.turn(p))
    }
}

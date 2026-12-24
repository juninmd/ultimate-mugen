use crate::paint::{shine, Tone};
use glam::Vec3;
use ume_render::scene3d::FxVertex;

pub struct Glow<'a> {
    pub eye: Vec3,
    pub out: &'a mut Vec<FxVertex>,
}

impl Glow<'_> {
    pub fn corner(&mut self, place: Vec3, color: [u8; 4]) {
        self.out.push(FxVertex { position: place.to_array(), color });
    }

    pub fn quad(&mut self, corners: [(Vec3, [u8; 4]); 4]) {
        for n in [0, 1, 2, 1, 3, 2] {
            self.corner(corners[n].0, corners[n].1);
        }
    }

    pub fn streak(&mut self, center: Vec3, along: Vec3, thick: f32, tone: Tone) {
        let across = along.cross(self.eye - center).normalize_or(Vec3::Y) * thick * 0.5;
        let color = shine(tone, 1.0);
        let half = along * 0.5;
        self.quad([(center - half - across, color), (center - half + across, color), (center + half - across, color), (center + half + across, color)]);
    }

    pub fn facing(&self, center: Vec3) -> (Vec3, Vec3) {
        let ahead = (self.eye - center).normalize_or(Vec3::Z);
        let right = Vec3::Y.cross(ahead).normalize_or(Vec3::X);
        (right, ahead.cross(right))
    }
}

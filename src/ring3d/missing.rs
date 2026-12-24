use crate::gfx::Vec2;

pub enum View {}

impl View {
    pub fn pixel(&self, _: f32, _: f32) -> Vec2 {
        match *self {}
    }

    pub fn pixel_scale(&self, _: f32) -> f32 {
        match *self {}
    }
}

#[derive(Default)]
pub struct Stage;

impl Stage {
    pub fn swap_camera(&mut self) {}

    pub fn side_view(&self) -> bool {
        false
    }

    pub fn aim_side_view(&mut self, _: bool) {}

    pub fn hero(&self) -> usize {
        0
    }

    pub fn turned(&self) -> f32 {
        1.0
    }

    pub fn camera_pressed(&mut self, _: bool, _: usize) -> bool {
        false
    }
}

pub enum Load {
    #[allow(dead_code)]
    Ready(()),
    Failed,
}

pub fn load() -> Load {
    Load::Failed
}

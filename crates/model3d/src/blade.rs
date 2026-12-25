use crate::math::transform_point;
use crate::model::Model;
use crate::pose::world;
use crate::state_map::ClipBinding;
use serde_json::Value;

const TICKS_PER_SECOND: f32 = 60.0;

#[derive(Clone, Copy, Debug)]
pub struct Blade {
    node: usize,
    ends: [[f32; 3]; 2],
}

fn point(v: &Value) -> Option<[f32; 3]> {
    let axis = |i: usize| v.get(i)?.as_f64().map(|n| n as f32);
    Some([axis(0)?, axis(1)?, axis(2)?])
}

impl Blade {
    pub fn from_json(model: &Model, spec: &Value) -> Option<Blade> {
        let name = spec["node"].as_str()?;
        Some(Blade {
            node: model.node_names().iter().position(|n| n == name)?,
            ends: [point(&spec["from"])?, point(&spec["to"])?],
        })
    }

    pub fn swing(&self, model: &Model, clip: &ClipBinding, ticks: i32, back: f32) -> [[f32; 3]; 2] {
        let mut past = clip.clone();
        past.start -= back * clip.speed / TICKS_PER_SECOND;
        let bones = world(&model.sample(&past, ticks).0);
        self.ends.map(|end| transform_point(&bones[self.node], end))
    }
}

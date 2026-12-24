use crate::accessor::Source;
use crate::clip::{read_clips, Clip};
use crate::error::ModelError;
use crate::glb;
use crate::image_read::{read_images, Image};
use crate::mesh_read::{read_primitives, Primitive};
use crate::pose::{locals, mix, world};
use crate::skeleton_read::{read_nodes, read_skins, Node, Skin};
use crate::skin::{joint_matrices, skin_vertices};
use crate::state_map::{clip_time, ClipBinding, StateMap};

pub struct Model {
    pub(crate) nodes: Vec<Node>,
    names: Vec<String>,
    pub(crate) skins: Vec<Skin>,
    pub(crate) primitives: Vec<Primitive>,
    pub clips: Vec<Clip>,
    pub images: Vec<Option<Image>>,
    pub extras: serde_json::Value,
}

#[derive(Clone)]
pub struct Pose(pub(crate) Vec<Node>);

#[derive(Default)]
pub struct Posed {
    pub positions: Vec<Vec<[f32; 3]>>,
}

impl Model {
    pub fn from_glb(bytes: &[u8]) -> Result<Model, ModelError> {
        let parsed = glb::parse(bytes)?;
        let src = Source {
            json: &parsed.json,
            bin: &parsed.bin,
        };
        let primitives = read_primitives(&src)?;
        if primitives.is_empty() {
            return Err(ModelError::Missing("mesh primitives"));
        }
        let names = parsed.json["nodes"]
            .as_array()
            .map(|nodes| nodes.iter().map(|n| n["name"].as_str().unwrap_or("").to_string()).collect())
            .unwrap_or_default();
        Ok(Model {
            nodes: read_nodes(&parsed.json),
            names,
            skins: read_skins(&src)?,
            primitives,
            clips: read_clips(&src)?,
            images: read_images(&src),
            extras: parsed.json["extras"].clone(),
        })
    }

    pub fn borrow_clips(&mut self, from: &Model) {
        let map: Vec<Option<usize>> = from.names.iter().map(|name| self.names.iter().position(|n| n == name)).collect();
        let kept = |mut clip: Clip| {
            clip.tracks.retain_mut(|track| map.get(track.node).copied().flatten().map(|node| track.node = node).is_some());
            clip
        };
        self.clips = from.clips.iter().cloned().map(kept).collect();
    }

    pub fn clip_index(&self, name: &str) -> Option<usize> {
        self.clips.iter().position(|c| c.name == name)
    }

    pub fn pose(&self, clip: Option<usize>, time: f32, out: &mut Posed) {
        let clip = clip.and_then(|c| self.clips.get(c));
        self.pose_world(&world(&locals(&self.nodes, clip, time)), out);
    }

    pub fn node_names(&self) -> &[String] {
        &self.names
    }

    pub fn sample(&self, binding: &ClipBinding, ticks: i32) -> Pose {
        Pose(self.binding_locals(binding, ticks))
    }

    pub fn sample_blend(&self, from: (&ClipBinding, i32), to: (&ClipBinding, i32), weight: f32) -> Pose {
        let from = self.binding_locals(from.0, from.1);
        let mut to = self.binding_locals(to.0, to.1);
        mix(&from, &mut to, weight);
        Pose(to)
    }

    pub fn pose_from(&self, pose: &Pose, out: &mut Posed) {
        self.pose_world(&world(&pose.0), out);
    }

    pub fn pose_blend(&self, from: (&ClipBinding, i32), to: (&ClipBinding, i32), weight: f32, out: &mut Posed) {
        let from = self.binding_locals(from.0, from.1);
        let mut to = self.binding_locals(to.0, to.1);
        mix(&from, &mut to, weight);
        self.pose_world(&world(&to), out);
    }

    fn binding_locals(&self, binding: &ClipBinding, ticks: i32) -> Vec<Node> {
        let clip = self.clip_index(&binding.clip).map(|c| &self.clips[c]);
        let time = clip_time(binding, ticks, clip.map(|c| c.duration).unwrap_or(0.0));
        locals(&self.nodes, clip, time)
    }

    fn pose_world(&self, world: &[crate::math::Mat4], out: &mut Posed) {
        let joints: Vec<_> = self
            .skins
            .iter()
            .map(|s| joint_matrices(s, world))
            .collect();
        out.positions.resize_with(self.primitives.len(), Vec::new);
        for (prim, slot) in self.primitives.iter().zip(out.positions.iter_mut()) {
            let skin = self
                .nodes
                .get(prim.node)
                .and_then(|n| n.skin)
                .and_then(|s| joints.get(s));
            match skin {
                Some(j) => skin_vertices(prim, j, slot),
                None => {
                    let m = world[prim.node];
                    slot.clear();
                    slot.extend(
                        prim.positions
                            .iter()
                            .map(|&p| crate::math::transform_point(&m, p)),
                    );
                }
            }
        }
    }

    pub fn pose_binding(&self, binding: &ClipBinding, ticks: i32, out: &mut Posed) {
        let clip = self.clip_index(&binding.clip);
        let duration = clip.map(|c| self.clips[c].duration).unwrap_or(0.0);
        self.pose(clip, clip_time(binding, ticks, duration), out);
    }

    pub fn pose_for_state(&self, map: &StateMap, stateno: i32, state_ticks: i32, out: &mut Posed) {
        self.pose_binding(map.resolve(stateno), state_ticks, out);
    }
}

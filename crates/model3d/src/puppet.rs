use crate::accessor::Source;
use crate::clip::{read_clips, Clip};
use crate::error::ModelError;
use crate::glb;
use crate::math::Mat4;
use crate::skeleton_read::{read_nodes, read_skins, Node, Skin};
use serde_json::Value;

#[derive(Default)]
pub struct Skinned {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub colors: Vec<[f32; 4]>,
    pub joints: Vec<[u8; 4]>,
    pub weights: Vec<[f32; 4]>,
    pub indices: Vec<u16>,
}

pub struct Puppet {
    pub mesh: Skinned,
    pub nodes: Vec<Node>,
    pub names: Vec<String>,
    pub skin: Option<Skin>,
    pub clips: Vec<Clip>,
    pub extras: Value,
}

fn lanes<const N: usize>(src: &Source, attributes: &Value, name: &'static str) -> Result<Vec<[f32; N]>, ModelError> {
    let index = attributes[name].as_u64().ok_or(ModelError::Missing(name))? as usize;
    let (flat, width) = src.floats(index)?;
    if width != N {
        return Err(ModelError::Unsupported("attribute width"));
    }
    Ok(flat.chunks_exact(N).map(|c| std::array::from_fn(|i| c[i])).collect())
}

fn read_mesh(src: &Source) -> Result<Skinned, ModelError> {
    let primitive = &src.json["meshes"][0]["primitives"][0];
    let attributes = &primitive["attributes"];
    let indices = src.indices(primitive["indices"].as_u64().ok_or(ModelError::Missing("indices"))? as usize)?;
    let mesh = Skinned {
        positions: lanes(src, attributes, "POSITION")?,
        normals: lanes(src, attributes, "NORMAL")?,
        colors: lanes(src, attributes, "COLOR_0")?,
        joints: lanes::<4>(src, attributes, "JOINTS_0")?.into_iter().map(|j| j.map(|v| v as u8)).collect(),
        weights: lanes(src, attributes, "WEIGHTS_0")?,
        indices: indices.iter().map(|&i| i as u16).collect(),
    };
    let count = mesh.positions.len();
    if [mesh.normals.len(), mesh.colors.len(), mesh.joints.len(), mesh.weights.len()].iter().any(|&n| n != count) {
        return Err(ModelError::OutOfRange("vertex attributes"));
    }
    if indices.iter().any(|&i| i as usize >= count || i > u16::MAX as u32) {
        return Err(ModelError::OutOfRange("vertex index"));
    }
    Ok(mesh)
}

impl Puppet {
    pub fn read(bytes: &[u8]) -> Result<Puppet, ModelError> {
        let glb = glb::parse(bytes)?;
        let src = Source { json: &glb.json, bin: &glb.bin };
        let names = glb.json["nodes"].as_array().into_iter().flatten().map(|n| n["name"].as_str().unwrap_or_default().to_string()).collect();
        Ok(Puppet {
            mesh: read_mesh(&src)?,
            nodes: read_nodes(&glb.json),
            names,
            skin: read_skins(&src)?.into_iter().next(),
            clips: read_clips(&src)?,
            extras: glb.json["extras"].clone(),
        })
    }

    pub fn borrow_clips(&mut self, from: &Puppet) {
        let map: Vec<Option<usize>> = from.names.iter().map(|name| self.names.iter().position(|n| n == name)).collect();
        self.clips = from.clips.iter().cloned().map(|mut clip| {
            clip.tracks.retain_mut(|track| match map.get(track.node).copied().flatten() {
                Some(node) => {
                    track.node = node;
                    true
                }
                None => false,
            });
            clip
        }).collect();
    }

    pub fn clip(&self, name: &str) -> Option<usize> {
        self.clips.iter().position(|c| c.name == name)
    }

    pub fn branch(&self, top: usize) -> Vec<bool> {
        (0..self.nodes.len()).map(|start| {
            let mut at = Some(start);
            for _ in 0..self.nodes.len() {
                match at {
                    Some(node) if node == top => return true,
                    Some(node) => at = self.nodes[node].parent,
                    None => return false,
                }
            }
            false
        }).collect()
    }

    pub fn joint_node(&self, joint: usize) -> Option<usize> {
        self.skin.as_ref()?.joints.get(joint).copied()
    }

    pub fn joints(&self, world: &[Mat4]) -> Vec<Mat4> {
        self.skin.as_ref().map(|skin| crate::skin::joint_matrices(skin, world)).unwrap_or_default()
    }
}

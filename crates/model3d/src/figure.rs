use crate::error::ModelError;
use crate::math::{mul, Mat4, IDENTITY};
use crate::mesh_read::Primitive;
use crate::model::{Model, Pose};
use crate::pose::world;
use crate::scene::{normalize, vertex_normals, wrapped_uv};
use std::collections::HashMap;

pub struct Corner {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 4],
    pub uv: [f32; 2],
    pub image: Option<usize>,
    pub bones: [usize; 4],
    pub weights: [f32; 4],
}

pub struct Figure {
    pub corners: Vec<Corner>,
    pub indices: Vec<u32>,
    pub bones: Vec<Bone>,
}

#[derive(Clone, Copy)]
pub struct Bone {
    node: usize,
    unbind: Mat4,
}

#[derive(Default)]
struct Bones {
    list: Vec<Bone>,
    seen: HashMap<(usize, usize), usize>,
}

const SOLID: f32 = 0.2;
const LIT: f32 = 1.0;

impl Bones {
    fn slot(&mut self, key: (usize, usize), bone: impl FnOnce() -> Bone) -> usize {
        *self.seen.entry(key).or_insert_with(|| {
            self.list.push(bone());
            self.list.len() - 1
        })
    }
}

fn smooth_normals(prim: &Primitive) -> Vec<[f32; 3]> {
    if prim.normals.len() == prim.positions.len() {
        return prim.normals.clone();
    }
    let key = |p: [f32; 3]| p.map(|v| (v * 1e4).round() as i64);
    let mut first = HashMap::new();
    let welded: Vec<u32> = prim
        .positions
        .iter()
        .enumerate()
        .map(|(i, &p)| *first.entry(key(p)).or_insert(i as u32))
        .collect();
    let indices: Vec<u32> = prim.indices.iter().map(|&i| welded[i as usize]).collect();
    let mut normals = Vec::new();
    vertex_normals(&prim.positions, &indices, &mut normals);
    welded
        .iter()
        .map(|&i| normalize(normals[i as usize]))
        .collect()
}

impl Model {
    pub fn figure(&self) -> Result<Figure, ModelError> {
        let (mut corners, mut indices, mut bones) = (Vec::new(), Vec::new(), Bones::default());
        for (part, prim) in self.primitives.iter().enumerate() {
            let normals = smooth_normals(prim);
            let skin = self
                .nodes
                .get(prim.node)
                .and_then(|n| n.skin)
                .filter(|_| !prim.joints.is_empty());
            let glow = if prim.emissive { LIT } else { SOLID };
            let mut known: HashMap<(u32, [i32; 2]), u32> = HashMap::new();
            for tri in prim.indices.chunks_exact(3) {
                let raw =
                    [0, 1, 2].map(|k| prim.uvs.get(tri[k] as usize).copied().unwrap_or_default());
                let uv = if prim.texture.is_some() {
                    wrapped_uv(raw)
                } else {
                    raw
                };
                for k in 0..3 {
                    let i = tri[k] as usize;
                    let shift = [0, 1].map(|axis| (raw[k][axis] - uv[k][axis]).round() as i32);
                    let at = match known.get(&(tri[k], shift)) {
                        Some(&at) => at,
                        None => {
                            let (slots, weights) = match skin {
                                Some(s) => self.influences(s, prim, i, &mut bones)?,
                                None if !prim.joints.is_empty() => {
                                    (prim.joints[i].map(usize::from), prim.weights[i])
                                }
                                None => (
                                    [
                                        bones.slot((usize::MAX, part), || Bone {
                                            node: prim.node,
                                            unbind: IDENTITY,
                                        }),
                                        0,
                                        0,
                                        0,
                                    ],
                                    [1.0, 0.0, 0.0, 0.0],
                                ),
                            };
                            let [r, g, b] = prim.color;
                            let color = prim.colors.get(i).copied().unwrap_or([r, g, b, glow]);
                            corners.push(Corner {
                                position: prim.positions[i],
                                normal: normals[i],
                                color,
                                uv: uv[k],
                                image: prim.texture,
                                bones: slots,
                                weights,
                            });
                            let at = corners.len() as u32 - 1;
                            known.insert((tri[k], shift), at);
                            at
                        }
                    };
                    indices.push(at);
                }
            }
        }
        Ok(Figure {
            corners,
            indices,
            bones: bones.list,
        })
    }

    fn influences(
        &self,
        s: usize,
        prim: &Primitive,
        i: usize,
        bones: &mut Bones,
    ) -> Result<([usize; 4], [f32; 4]), ModelError> {
        let skin = self.skins.get(s).ok_or(ModelError::OutOfRange("skin"))?;
        let (joints, weights) = (
            prim.joints[i],
            prim.weights
                .get(i)
                .copied()
                .ok_or(ModelError::Missing("WEIGHTS_0"))?,
        );
        let total: f32 = weights.iter().sum::<f32>().max(f32::EPSILON);
        let mut out = ([0; 4], weights.map(|w| w / total));
        for lane in 0..4 {
            if weights[lane] > 0.0 {
                let joint = joints[lane] as usize;
                let node = *skin
                    .joints
                    .get(joint)
                    .ok_or(ModelError::OutOfRange("joint"))?;
                out.0[lane] = bones.slot((s, joint), || Bone {
                    node,
                    unbind: skin.inverse_bind[joint],
                });
            }
        }
        Ok(out)
    }

    pub fn skeleton(&self, pose: &Pose) -> Vec<Mat4> {
        world(&pose.0)
    }

    pub fn joint(&self, index: usize) -> Option<Bone> {
        let skin = self.skins.first()?;
        Some(Bone {
            node: *skin.joints.get(index)?,
            unbind: *skin.inverse_bind.get(index)?,
        })
    }
}

impl Bone {
    pub fn matrix(&self, skeleton: &[Mat4]) -> Mat4 {
        skeleton
            .get(self.node)
            .map_or(IDENTITY, |m| mul(m, &self.unbind))
    }

    pub fn origin(&self, skeleton: &[Mat4]) -> [f32; 3] {
        skeleton
            .get(self.node)
            .map_or([0.0; 3], |m| [m[12], m[13], m[14]])
    }
}

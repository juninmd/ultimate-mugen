use crate::clip::{Clip, Path};
use crate::math::{lerp3, mul, slerp, Mat4, IDENTITY};
use crate::skeleton_read::Node;

pub fn globals(nodes: &[Node], clip: Option<&Clip>, time: f32) -> Vec<Mat4> {
    world(&locals(nodes, clip, time))
}

pub fn locals(nodes: &[Node], clip: Option<&Clip>, time: f32) -> Vec<Node> {
    let mut local: Vec<Node> = nodes.to_vec();
    if let Some(clip) = clip {
        for track in &clip.tracks {
            let Some(node) = local.get_mut(track.node) else {
                continue;
            };
            node.matrix = None;
            match track.path {
                Path::Translation => {
                    if let Some(v) = track.sample::<3>(time) {
                        node.translation = v
                    }
                }
                Path::Rotation => {
                    if let Some(v) = track.sample::<4>(time) {
                        node.rotation = v
                    }
                }
                Path::Scale => {
                    if let Some(v) = track.sample::<3>(time) {
                        node.scale = v
                    }
                }
            }
        }
    }
    local
}

pub fn mix(from: &[Node], to: &mut [Node], weight: f32) {
    let k = weight.clamp(0.0, 1.0);
    for (a, b) in from.iter().zip(to.iter_mut()) {
        if a.matrix.is_some() || b.matrix.is_some() {
            continue;
        }
        b.translation = lerp3(a.translation, b.translation, k);
        b.rotation = slerp(a.rotation, b.rotation, k);
        b.scale = lerp3(a.scale, b.scale, k);
    }
}

pub fn world(local: &[Node]) -> Vec<Mat4> {
    let mut out = vec![IDENTITY; local.len()];
    let mut done = vec![false; local.len()];
    for index in 0..local.len() {
        resolve(index, local, &mut out, &mut done);
    }
    out
}

fn resolve(index: usize, local: &[Node], out: &mut [Mat4], done: &mut [bool]) {
    if done[index] {
        return;
    }
    done[index] = true;
    let own = local[index].local();
    out[index] = match local[index].parent {
        Some(p) if p != index => {
            resolve(p, local, out, done);
            mul(&out[p], &own)
        }
        _ => own,
    };
}

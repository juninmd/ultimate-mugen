use crate::math::{transform_point, Mat4};
use crate::model::{Model, Pose};
use crate::pose::world;
use crate::quat::{between, mat_rotation, qinv, qmul};
use serde_json::Value;

const MAX_STEPS: u32 = 3;

#[derive(Clone, Debug)]
pub struct Springs {
    chains: Vec<Vec<usize>>,
    stiffness: f32,
    damping: f32,
    gravity: f32,
    inertia: f32,
}

#[derive(Default)]
pub struct SpringState {
    points: Vec<Vec<([f32; 3], [f32; 3])>>,
}

impl SpringState {
    pub fn reset(&mut self) {
        self.points.clear();
    }
}

fn number(v: &Value, key: &str, default: f32) -> f32 {
    v[key].as_f64().map(|n| n as f32).unwrap_or(default)
}

impl Springs {
    pub fn from_json(model: &Model, spec: &Value) -> Option<Springs> {
        let names = model.node_names();
        let chains: Vec<Vec<usize>> = spec["chains"]
            .as_array()?
            .iter()
            .filter_map(|chain| {
                let ids: Option<Vec<usize>> = chain
                    .as_array()?
                    .iter()
                    .map(|n| names.iter().position(|m| Some(m.as_str()) == n.as_str()))
                    .collect();
                ids.filter(|ids| ids.len() >= 2)
            })
            .collect();
        if chains.is_empty() {
            return None;
        }
        Some(Springs {
            chains,
            stiffness: number(spec, "stiffness", 0.12).clamp(0.0, 1.0),
            damping: number(spec, "damping", 0.15).clamp(0.0, 1.0),
            gravity: number(spec, "gravity", 0.0),
            inertia: number(spec, "inertia", 1.0),
        })
    }

    pub fn chains(&self) -> &[Vec<usize>] {
        &self.chains
    }

    pub fn settle(&self, pose: &mut Pose, state: &mut SpringState, motion: [f32; 3], steps: u32) {
        let mut globals = world(&pose.0);
        let target: Vec<Vec<[f32; 3]>> = self
            .chains
            .iter()
            .map(|c| c.iter().map(|&n| position(&globals[n])).collect())
            .collect();
        let restart = state.points.len() != target.len() || steps > MAX_STEPS;
        if restart {
            state.points = target
                .iter()
                .map(|c| c.iter().map(|&p| (p, p)).collect())
                .collect();
        }
        let steps = if restart { 0 } else { steps };
        for _ in 0..steps {
            let shift = motion.map(|v| v * self.inertia / steps as f32);
            for (points, aim) in state.points.iter_mut().zip(&target) {
                self.step(points, aim, shift);
            }
        }
        for (chain, points) in self.chains.iter().zip(&state.points) {
            for i in 0..chain.len() - 1 {
                let (node, next) = (chain[i], chain[i + 1]);
                let now = sub(position(&globals[next]), position(&globals[node]));
                let want = sub(points[i + 1].0, points[i].0);
                let turn = between(now, want);
                let parent = pose.0[node]
                    .parent
                    .map(|p| mat_rotation(&globals[p]))
                    .unwrap_or([0.0, 0.0, 0.0, 1.0]);
                let local = pose.0[node].rotation;
                pose.0[node].matrix = None;
                pose.0[node].rotation = qmul(qmul(qmul(qinv(parent), turn), parent), local);
                globals = world(&pose.0);
            }
        }
    }

    fn step(&self, points: &mut [([f32; 3], [f32; 3])], aim: &[[f32; 3]], shift: [f32; 3]) {
        points[0] = (aim[0], aim[0]);
        for (i, point) in points.iter_mut().enumerate().skip(1) {
            let (pos, prev) = (sub(point.0, shift), sub(point.1, shift));
            let moved: [f32; 3] = std::array::from_fn(|k| {
                let v = (pos[k] - prev[k]) * (1.0 - self.damping);
                let free = pos[k] + v - if k == 1 { self.gravity } else { 0.0 };
                free + (aim[i][k] - free) * self.stiffness
            });
            *point = (moved, pos);
        }
        for i in 1..points.len() {
            let length = norm(sub(aim[i], aim[i - 1]));
            let dir = sub(points[i].0, points[i - 1].0);
            let k = length / norm(dir).max(f32::EPSILON);
            points[i].0 = std::array::from_fn(|a| points[i - 1].0[a] + dir[a] * k);
        }
    }
}

fn position(m: &Mat4) -> [f32; 3] {
    transform_point(m, [0.0; 3])
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn norm(v: [f32; 3]) -> f32 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

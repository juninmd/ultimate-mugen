use crate::batch::{Batch, Blend, Vertex};
use crate::card::stand;

const MAX_EDGES: usize = 16;

#[derive(Clone, Debug, Default)]
pub struct Clip {
    edges: Vec<[f32; 3]>,
    polygon: Vec<Vertex>,
    spare: Vec<Vertex>,
}

fn mixed(a: &Vertex, b: &Vertex, k: f32) -> Vertex {
    let line = |a: f32, b: f32| a + (b - a) * k;
    let pair = |a: [f32; 2], b: [f32; 2]| [line(a[0], b[0]), line(a[1], b[1])];
    let shade = |a: [u16; 4], b: [u16; 4]| {
        if a == b {
            a
        } else {
            [0, 1, 2, 3].map(|i| line(f32::from(a[i]), f32::from(b[i])).round() as u16)
        }
    };
    Vertex {
        pos: pair(a.pos, b.pos),
        depth: pair(a.depth, b.depth),
        uv: pair(a.uv, b.uv),
        pal: a.pal,
        mul: shade(a.mul, b.mul),
        add: shade(a.add, b.add),
        hue: line(a.hue, b.hue),
    }
}

impl Clip {
    pub fn convex(points: &[[f32; 2]]) -> Option<Clip> {
        let n = points.len();
        if !(3..=MAX_EDGES).contains(&n) {
            return None;
        }
        let next = |i: usize| points[(i + 1) % n];
        let area: f32 = (0..n)
            .map(|i| points[i][0] * next(i)[1] - next(i)[0] * points[i][1])
            .sum();
        if !area.is_finite() || area.abs() < 1e-3 {
            return None;
        }
        let turn = area.signum();
        let edges = (0..n)
            .map(|i| {
                let ([ax, ay], [bx, by]) = (points[i], next(i));
                let (nx, ny) = ((ay - by) * turn, (bx - ax) * turn);
                [nx, ny, -(nx * ax + ny * ay)]
            })
            .collect();
        Some(Clip {
            edges,
            ..Clip::default()
        })
    }

    pub fn cut(&mut self, shape: &[Vertex]) -> &[Vertex] {
        self.polygon.clear();
        self.polygon.extend_from_slice(shape);
        for &[nx, ny, d] in &self.edges {
            let side = |v: &Vertex| nx * v.pos[0] + ny * v.pos[1] + d;
            if self.polygon.iter().all(|v| side(v) >= 0.0) {
                continue;
            }
            self.spare.clear();
            for i in 0..self.polygon.len() {
                let (a, b) = (self.polygon[i], self.polygon[(i + 1) % self.polygon.len()]);
                let (sa, sb) = (side(&a), side(&b));
                if sa >= 0.0 {
                    self.spare.push(a);
                }
                if (sa >= 0.0) != (sb >= 0.0) {
                    self.spare.push(mixed(&a, &b, sa / (sa - sb)));
                }
            }
            std::mem::swap(&mut self.polygon, &mut self.spare);
            if self.polygon.len() < 3 {
                self.polygon.clear();
                break;
            }
        }
        &self.polygon
    }
}

impl Batch {
    pub(crate) fn push_cut<V: AsRef<[Vertex]>>(
        &mut self,
        shapes: impl Iterator<Item = V>,
        blend: Blend,
    ) {
        let Some(mut clip) = self.clip.take() else {
            return;
        };
        for shape in shapes {
            let cut = clip.cut(shape.as_ref());
            if cut.is_empty() {
                continue;
            }
            let (base, count) = (self.vertices.len() as u32, cut.len() as u32);
            stand(self.card.as_ref(), cut, &mut self.vertices);
            for i in 1..count - 1 {
                self.indices
                    .extend_from_slice(&[base, base + i, base + i + 1]);
            }
            self.max_index = self.max_index.max(base + count - 1);
            self.extend_call(blend, (count - 2) * 3);
        }
        self.clip = Some(clip);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vertex(x: f32, y: f32) -> Vertex {
        Vertex::new([x, y], [x / 10.0, y / 10.0], 0, [1.0; 4], [0.0; 4], 0.0)
    }

    fn square() -> [Vertex; 4] {
        [
            vertex(0.0, 0.0),
            vertex(10.0, 0.0),
            vertex(10.0, 10.0),
            vertex(0.0, 10.0),
        ]
    }

    fn area(shape: &[Vertex]) -> f32 {
        let n = shape.len();
        (0..n)
            .map(|i| {
                shape[i].pos[0] * shape[(i + 1) % n].pos[1]
                    - shape[(i + 1) % n].pos[0] * shape[i].pos[1]
            })
            .sum::<f32>()
            .abs()
            / 2.0
    }

    #[test]
    fn a_picture_is_cut_along_a_slanted_edge_whatever_the_order_of_the_corners() {
        let triangle = [[0.0, 0.0], [10.0, 0.0], [0.0, 10.0]];
        let reversed = [triangle[2], triangle[1], triangle[0]];
        for corners in [triangle, reversed] {
            let mut clip = Clip::convex(&corners).unwrap();
            let left = clip.cut(&square());
            assert!((area(left) - 50.0).abs() < 1e-3);
            assert!(
                left.iter()
                    .all(|v| (v.uv[0] - v.pos[0] / 10.0).abs() < 1e-5),
                "the picture must not stretch where it is cut"
            );
        }
    }

    #[test]
    fn what_is_inside_stays_whole_and_what_is_outside_costs_nothing() {
        let mut clip =
            Clip::convex(&[[-5.0, -5.0], [20.0, -5.0], [20.0, 20.0], [-5.0, 20.0]]).unwrap();
        assert_eq!(clip.cut(&square()), square());
        let mut far = Clip::convex(&[[50.0, 50.0], [60.0, 50.0], [60.0, 60.0]]).unwrap();
        assert!(far.cut(&square()).is_empty());
    }

    #[test]
    fn a_shape_with_no_inside_is_refused() {
        assert!(Clip::convex(&[[0.0, 0.0], [1.0, 1.0]]).is_none());
        assert!(Clip::convex(&[[0.0, 0.0], [1.0, 1.0], [2.0, 2.0]]).is_none());
        assert!(Clip::convex(&[[0.0, 0.0], [f32::NAN, 1.0], [2.0, 2.0]]).is_none());
    }

    #[test]
    fn a_clipped_batch_keeps_valid_indices_and_a_cleared_one_forgets_the_clip() {
        let mut batch = Batch::new();
        batch.clip = Clip::convex(&[[0.0, 0.0], [10.0, 0.0], [0.0, 10.0]]);
        batch.push_quad_verts(&square(), Blend::Alpha);
        batch.push_tris(&square(), &[0, 1, 2, 0, 2, 3], Blend::Alpha);
        assert_eq!(batch.max_index as usize + 1, batch.vertices.len());
        assert!(batch
            .indices
            .iter()
            .all(|&i| (i as usize) < batch.vertices.len()));
        assert_eq!(
            batch
                .calls
                .iter()
                .map(|c| c.index_count as usize)
                .sum::<usize>(),
            batch.indices.len()
        );
        batch.clear();
        assert!(batch.clip.is_none());
    }
}

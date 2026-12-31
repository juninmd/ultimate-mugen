use super::shape::{clear, Point, FEATHER, MAX_SEGMENTS};
use super::{Canvas, Color};
use crate::batch::Vertex;

const PLAIN_UNDER: f32 = 2.0;
const STEPS_PER_ROOT_PIXEL: f32 = 6.0;
const FEWEST: u32 = 8;

fn steps(radius: f32) -> u32 {
    ((radius.max(0.0).sqrt() * STEPS_PER_ROOT_PIXEL).ceil() as u32)
        .clamp(FEWEST, MAX_SEGMENTS as u32)
}

fn directions(count: u32) -> impl Iterator<Item = Point> {
    let (turn_s, turn_c) = (std::f32::consts::TAU / count as f32).sin_cos();
    let mut at = [1.0f32, 0.0];
    (0..count).map(move |_| {
        let now = at;
        at = [
            now[0] * turn_c - now[1] * turn_s,
            now[0] * turn_s + now[1] * turn_c,
        ];
        now
    })
}

impl Canvas {
    fn round_vertex(&self, color: Color) -> Vertex {
        Vertex::new(
            [0.0, 0.0],
            self.white,
            crate::RGBA_SPRITE,
            color.0,
            [0.0; 4],
            0.0,
        )
    }

    pub fn fan(
        &mut self,
        (center, inner): (Point, Color),
        rim: impl Iterator<Item = (Point, Color)>,
    ) {
        self.begin_shape();
        self.shape_vertices.push(Vertex {
            pos: center,
            ..self.round_vertex(inner)
        });
        for (pos, color) in rim {
            self.shape_vertices.push(Vertex {
                pos,
                ..self.round_vertex(color)
            });
        }
        let n = self.shape_vertices.len() as u32 - 1;
        for i in 0..n {
            self.shape_indices
                .extend_from_slice(&[0, 1 + i, 1 + (i + 1) % n]);
        }
        self.flush_shape();
    }

    pub fn circle(&mut self, center: Point, radius: f32, color: Color) {
        let n = steps(radius);
        if radius < PLAIN_UNDER {
            let mut points = [center; FEWEST as usize];
            for (p, d) in points.iter_mut().zip(directions(FEWEST)) {
                *p = [center[0] + d[0] * radius, center[1] + d[1] * radius];
            }
            return self.hard_fan(&points, color);
        }
        let fringe = FEATHER / (std::f32::consts::PI / n as f32).cos();
        let (solid, faint) = (self.round_vertex(color), self.round_vertex(clear(color)));
        self.begin_shape();
        for d in directions(n) {
            for (r, look) in [(radius - fringe, solid), (radius + fringe, faint)] {
                self.shape_vertices.push(Vertex {
                    pos: [center[0] + d[0] * r, center[1] + d[1] * r],
                    ..look
                });
            }
        }
        for i in 1..n - 1 {
            self.shape_indices.extend_from_slice(&[0, 2 * i, 2 * i + 2]);
        }
        for i in 0..n {
            let (a, b) = (2 * i, 2 * ((i + 1) % n));
            self.shape_indices
                .extend_from_slice(&[a, a + 1, b + 1, a, b + 1, b]);
        }
        self.flush_shape();
    }

    pub fn circle_lines(&mut self, center: Point, radius: f32, thickness: f32, color: Color) {
        let n = steps(radius + thickness);
        let profile = Self::band_profile(thickness, color)
            .map(|(offset, shade)| ((radius + offset).max(0.0), self.round_vertex(shade)));
        self.begin_shape();
        for d in directions(n) {
            for (r, look) in profile {
                self.shape_vertices.push(Vertex {
                    pos: [center[0] + d[0] * r, center[1] + d[1] * r],
                    ..look
                });
            }
        }
        for i in 0..n {
            let (a, b) = (i * 4, ((i + 1) % n) * 4);
            for k in 0..3 {
                self.shape_indices.extend_from_slice(&[
                    a + k,
                    b + k,
                    a + k + 1,
                    b + k,
                    b + k + 1,
                    a + k + 1,
                ]);
            }
        }
        self.flush_shape();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atlas::Rect;

    fn canvas() -> Canvas {
        Canvas::with_white(
            Rect {
                x: 0,
                y: 0,
                w: 1,
                h: 1,
            },
            [16, 16],
        )
    }

    #[test]
    fn a_spark_costs_a_fraction_of_a_large_circle_and_both_look_round() {
        for radius in [2.0f32, 5.0, 20.0, 80.0, 250.0] {
            let sagitta = radius * (1.0 - (std::f32::consts::PI / steps(radius) as f32).cos());
            assert!(sagitta < 0.15, "{radius}: {sagitta} px off the true circle");
        }
        let mut c = canvas();
        c.circle([9.0, 9.0], 3.0, Color::WHITE);
        assert!(c.batch.vertices.len() <= 24, "{}", c.batch.vertices.len());
    }

    #[test]
    fn the_last_corner_closes_the_ring_without_drift() {
        for n in [FEWEST, 32, MAX_SEGMENTS as u32] {
            for (i, d) in directions(n).enumerate() {
                let (s, c) = (i as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
                assert!((d[0] - c).abs() < 1e-5 && (d[1] - s).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn circles_and_rings_carry_a_one_pixel_fringe() {
        let mut c = canvas();
        c.circle([50.0, 50.0], 20.0, Color::WHITE);
        let n = steps(20.0) as usize;
        assert_eq!(
            (c.batch.vertices.len(), c.batch.indices.len()),
            (2 * n, (n - 2) * 3 + n * 6)
        );
        assert_eq!(c.batch.vertices.iter().filter(|v| v.mul[3] == 0).count(), n);
        c.clear();
        c.circle_lines([50.0, 50.0], 20.0, 3.0, Color::WHITE);
        let n = steps(23.0) as usize;
        assert_eq!(
            (c.batch.vertices.len(), c.batch.indices.len()),
            (4 * n, n * 18)
        );
        c.clear();
        c.circle([5.0, 5.0], 1.0, Color::WHITE);
        assert_eq!(c.batch.vertices.len(), FEWEST as usize);
    }
}

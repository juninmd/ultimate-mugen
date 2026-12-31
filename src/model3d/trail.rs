use super::bindings::Binding;
use super::canvas::Drawn;
use crate::gfx::*;
use ume_model3d::ClipBinding;

const STEPS: usize = 12;
const STEP: f32 = 0.5;
const SETTLED: i32 = 3;
const SLOW: f32 = 0.02;
const FAST: f32 = 0.08;
const EDGE: f32 = 0.34;
const INNER: f32 = 0.35;
const SMOOTH: usize = 4;

fn steps(ticks: i32) -> usize {
    (((ticks - SETTLED).max(0) as f32 / STEP) as usize).min(STEPS)
}

fn strength(moved: f32, age: f32) -> f32 {
    let speed = ((moved - SLOW) / (FAST - SLOW)).clamp(0.0, 1.0);
    speed * (1.0 - age / STEPS as f32).powi(2)
}

type Edge = [[f32; 2]; 2];

fn curve(points: &[Edge], from: usize, t: f32) -> Edge {
    let at = |i: usize| points[i.min(points.len() - 1)];
    let (a, b, c, d) = (
        at(from.saturating_sub(1)),
        at(from),
        at(from + 1),
        at(from + 2),
    );
    [0, 1].map(|end| {
        [0, 1].map(|axis| {
            let [a, b, c, d] = [a, b, c, d].map(|edge| edge[end][axis]);
            b + t
                * 0.5
                * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
        })
    })
}

fn quad(a: Edge, b: Edge, color: Color) {
    let v = |p: [f32; 2]| vec2(p[0], p[1]);
    draw_triangle(v(a[0]), v(a[1]), v(b[1]), color);
    draw_triangle(v(a[0]), v(b[1]), v(b[0]), color);
}

pub(super) fn draw(b: &Binding, drawn: &Drawn, clip: &ClipBinding, ticks: i32, height: f32) {
    let count = steps(ticks);
    let Some((blade, color)) = b
        .blade
        .as_ref()
        .filter(|_| count > 0 && crate::lite::afterimage())
    else {
        return;
    };
    let mut edges = [[[0.0; 2]; 2]; STEPS + 1];
    for (k, edge) in edges[..=count].iter_mut().enumerate() {
        *edge = blade
            .swing(&b.model, clip, ticks, k as f32 * STEP)
            .map(|p| drawn.screen(p));
    }
    let edges = &edges[..=count];
    let mid = |[from, to]: Edge| [(from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0];
    set_blend(GfxBlend::Add);
    for (k, pair) in edges.windows(2).enumerate() {
        let moved =
            (pair[0][1][0] - pair[1][1][0]).hypot(pair[0][1][1] - pair[1][1][1]) / (height * STEP);
        for part in 0..SMOOTH {
            let [t, u] = [part, part + 1].map(|n| n as f32 / SMOOTH as f32);
            let alpha = EDGE * strength(moved, k as f32 + t);
            if alpha > 0.0 {
                let (new, old) = (curve(edges, k, t), curve(edges, k, u));
                quad(
                    [mid(new), new[1]],
                    [mid(old), old[1]],
                    Color { a: alpha, ..*color },
                );
                quad(
                    [new[0], mid(new)],
                    [old[0], mid(old)],
                    Color {
                        a: alpha * INNER,
                        ..*color
                    },
                );
            }
        }
    }
    set_blend(GfxBlend::Alpha);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slow_blade_leaves_nothing_and_a_fast_one_fades_with_age() {
        assert_eq!(strength(SLOW, 0.0), 0.0);
        assert!(strength(FAST, 0.0) > strength(FAST, 4.0));
        assert_eq!(strength(FAST, STEPS as f32), 0.0);
    }

    #[test]
    fn the_trail_never_reaches_into_the_move_before() {
        assert_eq!(steps(0), 0);
        assert_eq!(steps(SETTLED), 0);
        assert_eq!(steps(SETTLED + 1), 2);
        assert_eq!(steps(600), STEPS);
    }

    #[test]
    fn the_smooth_edge_goes_through_every_sampled_blade() {
        let points: Vec<Edge> = (0..4)
            .map(|i| [[i as f32, 0.0], [i as f32, (i * i) as f32]])
            .collect();
        for from in 0..3 {
            assert_eq!(curve(&points, from, 0.0), points[from]);
            assert_eq!(curve(&points, from, 1.0), points[from + 1]);
        }
    }
}

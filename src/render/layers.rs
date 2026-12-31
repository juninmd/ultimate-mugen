use super::{DrawOpts, Gfx, MatchRenderer};
use crate::gfx::*;
use crate::stages::StageArt;
use ume_engine::fighter::V2;
use ume_engine::matchs::{AnimCursor, Match, STAGE_SHADOW};

const PAINTED_FLOOR: Floor = Floor {
    tint: BLACK,
    alpha: 0.3,
    yscale: 0.35,
};

struct Floor {
    tint: Color,
    alpha: f32,
    yscale: f32,
}

impl Floor {
    fn of(stage: &StageArt) -> Self {
        let StageArt::Mugen(bg) = stage else {
            return PAINTED_FLOOR;
        };
        let shadow = &bg.stage.shadow;
        let [r, g, b] = shadow.color.map(|c| c / 255.0);
        Floor {
            tint: Color::new(r, g, b, 1.0),
            alpha: shadow.intensity / 256.0,
            yscale: shadow.yscale,
        }
    }

    fn cast(&self, rgb: [f32; 3]) -> (Color, f32) {
        if rgb == STAGE_SHADOW {
            return (self.tint, self.alpha);
        }
        let darkest = rgb[0].max(rgb[1]).max(rgb[2]);
        let [r, g, b] = rgb.map(|c| 1.0 - c / darkest);
        (Color::new(r, g, b, 1.0), self.alpha * darkest)
    }
}

pub(super) fn draw_object_shadows(g: &mut Gfx, m: &Match, stage: &StageArt, shx: f32, shy: f32) {
    let floor = Floor::of(stage);
    if floor.alpha <= 0.0 {
        return;
    }
    let mut draw = |cur: &AnimCursor,
                    rgb: [f32; 3],
                    opacity: f32,
                    pos: V2,
                    lane: f32,
                    facing: f32,
                    lscl: f32,
                    scale: [f32; 2]| {
        let Some(frame) = cur.frame() else { return };
        let (tint, alpha) = floor.cast(rgb);
        let o = DrawOpts {
            alpha: alpha * opacity,
            tint,
            vflip: true,
            ..Default::default()
        };
        let squashed = [scale[0], scale[1] * floor.yscale.abs()];
        MatchRenderer::draw_sprite(
            g,
            m,
            &cur.def,
            frame,
            pos.x,
            -pos.y * floor.yscale + lane,
            facing,
            lscl,
            squashed,
            &o,
            shx,
            shy,
        );
    };
    for e in m.explods.iter().filter(|e| !e.screen) {
        if let Some(rgb) = e.shadow {
            draw(
                &e.cur,
                rgb,
                e.alpha,
                e.pos,
                m.depth_of(&e.drift),
                e.facing,
                e.lscl,
                e.scale,
            );
        }
    }
    for p in &m.projectiles {
        if let Some(rgb) = p.shadow {
            draw(
                &p.cur,
                rgb,
                1.0,
                p.pos,
                m.depth_of(&p.drift),
                p.facing,
                p.lscl,
                p.scale,
            );
        }
    }
}

pub(super) fn draw_transformed_layer_quad(
    texture: &Texture2D,
    pivot: [f32; 2],
    axis: [f32; 2],
    size: [f32; 2],
    angle_deg: f32,
    x_shear: f32,
    color: Color,
) {
    let (sin, cos) = (-angle_deg.to_radians()).sin_cos();
    let corners = [
        [0.0, 0.0],
        [size[0], 0.0],
        [size[0], size[1]],
        [0.0, size[1]],
    ];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let vertices = (0..4)
        .map(|i| {
            let (rx, ry) = (corners[i][0] - axis[0], corners[i][1] - axis[1]);
            let sheared = rx - x_shear * ry;
            Vertex::new(
                pivot[0] + sheared * cos - ry * sin,
                pivot[1] + sheared * sin + ry * cos,
                0.0,
                uvs[i][0],
                uvs[i][1],
                color,
            )
        })
        .collect();
    draw_mesh(&Mesh {
        vertices,
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: Some(texture.clone()),
    });
}

use super::SpriteTex;
use crate::gfx::*;

const FLATTEN: f32 = 0.02;
const CONTOUR: [(f32, f32); 5] = [
    (-1.0, -0.4),
    (1.0, -0.4),
    (-0.6, 0.8),
    (0.6, 0.8),
    (0.0, -1.0),
];

#[derive(Clone)]
pub struct PlacedSprite {
    pub tex: SpriteTex,
    pub at: Vec2,
    pub size: Vec2,
    pub flip: bool,
}

fn flat(color: Color) -> PalFx {
    PalFx {
        add: [1.0 / FLATTEN; 3],
        mul: [color.r, color.g, color.b].map(|v| v * FLATTEN),
        ..Default::default()
    }
}

impl PlacedSprite {
    pub fn params(&self) -> DrawTextureParams {
        DrawTextureParams {
            dest_size: Some(self.size),
            flip_x: self.flip,
            ..Default::default()
        }
    }

    pub fn draw(&self, tint: Color) {
        self.tex.draw(self.at.x, self.at.y, tint, self.params());
    }

    pub fn silhouette(&self, dx: f32, dy: f32, color: Color) {
        let params = DrawTextureParams {
            pal_fx: Some(flat(color)),
            ..self.params()
        };
        self.tex.draw(
            self.at.x + dx,
            self.at.y + dy,
            Color::new(1.0, 1.0, 1.0, color.a),
            params,
        );
    }

    pub fn contour(&self, width: f32, color: Color) {
        for (dx, dy) in CONTOUR {
            self.silhouette(dx * width, dy * width, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_silhouette_keeps_only_the_chosen_colour() {
        let color = Color::new(0.9, 0.2, 0.1, 1.0);
        let (mul, add, _) = flat(color).vertex([1.0; 4]);
        for pixel in [0.0, 1.0] {
            for (k, wanted) in [color.r, color.g, color.b].into_iter().enumerate() {
                assert!((pixel * mul[k] + add[k] - wanted).abs() < 0.03);
            }
        }
    }
}

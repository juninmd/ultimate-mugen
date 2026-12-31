use crate::batch::Vertex;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Card {
    pub across: [f32; 4],
    pub down: [f32; 4],
    pub corner: [f32; 4],
    pub world: bool,
}

impl Card {
    pub fn from_clip([across, down, corner]: [[f32; 4]; 3], screen: [f32; 2], world: bool) -> Card {
        let pixels =
            |[x, y, z, w]: [f32; 4]| [(x + w) * 0.5 * screen[0], (w - y) * 0.5 * screen[1], z, w];
        Card {
            across: pixels(across),
            down: pixels(down),
            corner: pixels(corner),
            world,
        }
    }

    pub fn at(&self, [x, y]: [f32; 2]) -> [f32; 4] {
        std::array::from_fn(|i| self.across[i] * x + self.down[i] * y + self.corner[i])
    }

    pub fn place(&self, vertex: Vertex) -> Vertex {
        let [x, y, z, w] = self.at(vertex.pos);
        Vertex {
            pos: [x, y],
            depth: [z, w],
            ..vertex
        }
    }
}

pub fn stand(card: Option<&Card>, from: &[Vertex], into: &mut Vec<Vertex>) {
    match card {
        Some(card) => into.extend(from.iter().map(|v| card.place(*v))),
        None => into.extend_from_slice(from),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::batch::{Batch, Blend};

    const SCREEN: [f32; 2] = [200.0, 100.0];

    fn card(world: bool) -> Card {
        Card::from_clip(
            [
                [0.02, 0.0, 0.0, 0.01],
                [0.0, -0.02, 0.0, 0.0],
                [0.0, 0.0, 0.5, 1.0],
            ],
            SCREEN,
            world,
        )
    }

    #[test]
    fn a_point_lands_where_the_camera_sees_it() {
        let [x, y, z, w] = card(true).at([100.0, 50.0]);
        assert_eq!((z, w), (0.5, 2.0));
        assert_eq!([x / w, y / w], [200.0, 75.0]);
    }

    #[test]
    fn only_what_is_drawn_on_a_world_card_leaves_the_flat_screen() {
        let mut batch = Batch::new();
        let quad = [Vertex::new([1.0, 2.0], [0.0; 2], 0, [1.0; 4], [0.0; 4], 0.0); 4];
        batch.push_quad_verts(&quad, Blend::Alpha);
        batch.card = Some(card(true));
        batch.push_quad_verts(&quad, Blend::Alpha);
        batch.card = Some(card(false));
        batch.push_quad_verts(&quad, Blend::Alpha);
        assert_eq!(
            batch.calls.iter().map(|c| c.world).collect::<Vec<_>>(),
            [false, true, false]
        );
        assert_eq!(batch.vertices[0].depth, [0.0, 1.0]);
        assert_ne!(batch.vertices[4].depth, [0.0, 1.0]);
        batch.clear();
        assert!(batch.card.is_none());
    }
}

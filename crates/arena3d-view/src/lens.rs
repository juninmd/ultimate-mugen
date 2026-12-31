use glam::{Mat4, Vec2, Vec3, Vec4};
use ume_render::Card;

const NEAREST: f32 = 0.15;

#[derive(Clone, Copy, Debug)]
pub struct Lens {
    proj: Mat4,
    pub eye: Vec3,
    pub screen: [f32; 2],
    pub right: Vec3,
}

#[derive(Clone, Copy, Debug)]
pub struct Stand {
    pub at: Vec3,
    pub pivot: [f32; 2],
    pub across: Vec3,
    pub metre: f32,
    pub nearer: f32,
}

impl Lens {
    pub fn new(proj: Mat4, eye: Vec3, screen: [f32; 2]) -> Lens {
        let row = proj.row(0).truncate();
        let ahead = proj.row(3).truncate();
        let right = (row - ahead * row.dot(ahead) / ahead.length_squared().max(1e-6))
            * Vec3::new(1.0, 0.0, 1.0);
        Lens {
            proj,
            eye,
            screen,
            right: right.normalize_or(Vec3::X),
        }
    }

    pub fn depth(&self, at: Vec3) -> f32 {
        (self.proj * at.extend(1.0)).w
    }

    pub fn pixel(&self, at: Vec3) -> Vec2 {
        let clip = self.proj * at.extend(1.0);
        let w = clip.w.max(NEAREST);
        Vec2::new(
            (clip.x / w + 1.0) * 0.5 * self.screen[0],
            (1.0 - clip.y / w) * 0.5 * self.screen[1],
        )
    }

    pub fn metre(&self, at: Vec3) -> f32 {
        (self.pixel(at + self.right * 0.5) - self.pixel(at - self.right * 0.5)).length()
    }

    pub fn sheet(&self, behind: Vec3) -> Card {
        let clip = self.proj * behind.extend(1.0);
        let depth = (clip.z / clip.w.max(NEAREST)).clamp(0.0, 1.0);
        Card {
            across: [1.0, 0.0, 0.0, 0.0],
            down: [0.0, 1.0, 0.0, 0.0],
            corner: [0.0, 0.0, depth, 1.0],
            world: true,
        }
    }

    pub fn card(&self, stand: &Stand, world: bool) -> Card {
        let across = stand.across / stand.metre;
        let down = Vec3::NEG_Y / stand.metre;
        let corner = stand.at - across * stand.pivot[0] - down * stand.pivot[1];
        let mut rows = [
            self.proj * across.extend(0.0),
            self.proj * down.extend(0.0),
            self.proj * corner.extend(1.0),
        ];
        if stand.nearer != 0.0 {
            let ahead = stand.at + (self.eye - stand.at).normalize_or(Vec3::Z) * stand.nearer;
            let clip = self.proj * ahead.extend(1.0);
            let depth = (clip.z / clip.w.max(NEAREST)).clamp(0.0, 1.0);
            rows.iter_mut().for_each(|row| row.z = row.w * depth);
        }
        Card::from_clip(rows.map(|r: Vec4| r.to_array()), self.screen, world)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::camera::rh::{proj::directx, view as camera};

    const SCREEN: [f32; 2] = [1280.0, 720.0];

    fn lens() -> Lens {
        let eye = Vec3::new(0.0, 1.0, 6.0);
        Lens::new(
            directx::perspective(0.9, SCREEN[0] / SCREEN[1], 0.1, 400.0)
                * camera::look_at_mat4(eye, Vec3::Y, Vec3::Y),
            eye,
            SCREEN,
        )
    }

    fn seen(card: &Card, flat: [f32; 2]) -> Vec2 {
        let [x, y, _, w] = card.at(flat);
        Vec2::new(x / w, y / w)
    }

    fn standing(at: Vec3, nearer: f32) -> Stand {
        Stand {
            at,
            pivot: [100.0, 200.0],
            across: Vec3::X,
            metre: 60.0,
            nearer,
        }
    }

    #[test]
    fn a_card_stands_where_the_fighter_is_and_grows_as_it_comes_closer() {
        let lens = lens();
        assert!((lens.right - Vec3::X).length() < 1e-4);
        let tall = |z: f32| {
            let card = lens.card(&standing(Vec3::new(1.0, 0.0, z), 0.0), true);
            let feet = seen(&card, [100.0, 200.0]);
            assert!((feet - lens.pixel(Vec3::new(1.0, 0.0, z))).length() < 0.01);
            assert!(seen(&card, [160.0, 200.0]).x > feet.x);
            feet.y - seen(&card, [100.0, 80.0]).y
        };
        assert!(tall(2.0) > tall(-2.0) * 1.5);
    }

    #[test]
    fn a_nearer_card_wins_the_depth_test_without_moving_on_screen() {
        let lens = lens();
        let (plain, near) = (
            lens.card(&standing(Vec3::ZERO, 0.0), true),
            lens.card(&standing(Vec3::ZERO, 0.6), true),
        );
        let depth = |card: &Card| {
            let [_, _, z, w] = card.at([100.0, 150.0]);
            z / w
        };
        assert!(depth(&near) < depth(&plain));
        assert!((seen(&near, [90.0, 90.0]) - seen(&plain, [90.0, 90.0])).length() < 0.01);
    }
}

use super::{vec2, DrawTextureParams, Rect};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Cut {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

const BORDER: usize = 1;

impl Cut {
    pub fn around(pixels: &[u8], w: usize, h: usize) -> Option<Cut> {
        if w == 0 || h == 0 {
            return None;
        }
        let drawn = |row: &[u8]| row.iter().any(|&p| p != 0);
        let top = pixels.chunks_exact(w).position(drawn)?;
        let bottom = pixels.chunks_exact(w).rposition(drawn)? + 1;
        let (mut left, mut right) = (w, 0);
        for row in pixels[top * w..bottom * w].chunks_exact(w) {
            left = row[..left].iter().position(|&p| p != 0).unwrap_or(left);
            right += row[right..]
                .iter()
                .rposition(|&p| p != 0)
                .map_or(0, |at| at + 1);
        }
        let (x, y) = (left.saturating_sub(BORDER), top.saturating_sub(BORDER));
        let (x1, y1) = ((right + BORDER).min(w), (bottom + BORDER).min(h));
        Some(Cut {
            x: x as u32,
            y: y as u32,
            w: (x1 - x) as u32,
            h: (y1 - y) as u32,
        })
    }

    pub fn take(&self, pixels: &[u8], w: usize) -> Vec<u8> {
        let (from, width) = (self.x as usize, self.w as usize);
        pixels
            .chunks_exact(w)
            .skip(self.y as usize)
            .take(self.h as usize)
            .flat_map(|row| &row[from..from + width])
            .copied()
            .collect()
    }

    pub fn place(
        &self,
        full: [f32; 2],
        x: f32,
        y: f32,
        mut p: DrawTextureParams,
    ) -> Option<(f32, f32, DrawTextureParams)> {
        let src = p.source.unwrap_or(Rect::new(0.0, 0.0, full[0], full[1]));
        let size = p.dest_size.unwrap_or(vec2(src.w, src.h));
        let (cx, cy) = (self.x as f32, self.y as f32);
        let (left, right) = (src.x.max(cx), (src.x + src.w).min(cx + self.w as f32));
        let (top, bottom) = (src.y.max(cy), (src.y + src.h).min(cy + self.h as f32));
        if right <= left || bottom <= top {
            return None;
        }
        let (kx, ky) = (size.x / src.w, size.y / src.h);
        let ahead = if p.flip_x {
            src.x + src.w - right
        } else {
            left - src.x
        };
        let above = if p.flip_y {
            src.y + src.h - bottom
        } else {
            top - src.y
        };
        p.pivot = p.pivot.or(Some(vec2(x + size.x * 0.5, y + size.y * 0.5)));
        p.dest_size = Some(vec2((right - left) * kx, (bottom - top) * ky));
        p.source = Some(Rect::new(left - cx, top - cy, right - left, bottom - top));
        Some((x + ahead * kx, y + above * ky, p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: usize = 6;
    const H: usize = 5;

    fn dot() -> Vec<u8> {
        let mut pixels = vec![0; W * H];
        pixels[3 * W + 4] = 7;
        pixels
    }

    fn drawn_at(p: DrawTextureParams) -> [f32; 4] {
        let cut = Cut::around(&dot(), W, H).unwrap();
        let (x, y, p) = cut.place([W as f32, H as f32], 100.0, 200.0, p).unwrap();
        let (size, src) = (p.dest_size.unwrap(), p.source.unwrap());
        let (kx, ky) = (size.x / src.w, size.y / src.h);
        let (inside_x, inside_y) = (4.0 - cut.x as f32 - src.x, 3.0 - cut.y as f32 - src.y);
        let inside_x = if p.flip_x {
            src.w - inside_x - 1.0
        } else {
            inside_x
        };
        let inside_y = if p.flip_y {
            src.h - inside_y - 1.0
        } else {
            inside_y
        };
        [x + inside_x * kx, y + inside_y * ky, kx, ky]
    }

    #[test]
    fn only_the_drawn_part_and_one_pixel_around_it_go_to_the_atlas() {
        let cut = Cut::around(&dot(), W, H).unwrap();
        assert_eq!(
            cut,
            Cut {
                x: 3,
                y: 2,
                w: 3,
                h: 3
            }
        );
        assert_eq!(cut.take(&dot(), W), [0, 0, 0, 0, 7, 0, 0, 0, 0]);
    }

    #[test]
    fn a_picture_with_nothing_drawn_takes_no_atlas_space() {
        assert_eq!(Cut::around(&[0; 30], W, H), None);
        assert_eq!(Cut::around(&[], 0, 0), None);
    }

    #[test]
    fn every_pixel_lands_where_the_whole_picture_would_put_it() {
        assert_eq!(
            drawn_at(DrawTextureParams::default()),
            [104.0, 203.0, 1.0, 1.0]
        );
        let twice = DrawTextureParams {
            dest_size: Some(vec2(12.0, 10.0)),
            ..Default::default()
        };
        assert_eq!(drawn_at(twice.clone()), [108.0, 206.0, 2.0, 2.0]);
        assert_eq!(
            drawn_at(DrawTextureParams {
                flip_x: true,
                ..twice.clone()
            }),
            [102.0, 206.0, 2.0, 2.0]
        );
        assert_eq!(
            drawn_at(DrawTextureParams {
                flip_y: true,
                ..twice
            }),
            [108.0, 202.0, 2.0, 2.0]
        );
    }

    #[test]
    fn a_turned_picture_still_turns_around_its_own_centre() {
        let cut = Cut::around(&dot(), W, H).unwrap();
        let (_, _, p) = cut
            .place([6.0, 5.0], 100.0, 200.0, DrawTextureParams::default())
            .unwrap();
        assert_eq!(p.pivot.unwrap(), vec2(103.0, 202.5));
    }

    #[test]
    fn a_part_of_the_picture_that_is_empty_is_not_drawn() {
        let cut = Cut::around(&dot(), W, H).unwrap();
        let corner = DrawTextureParams {
            source: Some(Rect::new(0.0, 0.0, 2.0, 2.0)),
            ..Default::default()
        };
        assert!(cut.place([6.0, 5.0], 0.0, 0.0, corner).is_none());
    }
}

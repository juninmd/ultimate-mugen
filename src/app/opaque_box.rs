use ume_engine::chardef::{CharDef, Sprite};

fn bounds(w: usize, h: usize, visible: impl Fn(usize, usize) -> bool) -> Option<[usize; 4]> {
    let filled = |y: &usize| (0..w).any(|x| visible(x, *y));
    let top = (0..h).find(filled)?;
    let last = (top..h).rev().find(filled)?;
    let (mut x0, mut x1) = (w, 0);
    for y in top..=last {
        x0 = (0..x0).find(|&x| visible(x, y)).unwrap_or(x0);
        x1 = (x1..w).rev().find(|&x| visible(x, y)).map_or(x1, |x| x + 1);
    }
    Some([x0, top, x1, last + 1])
}

pub(crate) fn opaque_box(d: &CharDef, key: (i32, i32), s: &Sprite) -> (f32, f32, f32, f32) {
    opaque_box_above(d, key, s, s.height)
}

pub(crate) fn opaque_box_above(
    d: &CharDef,
    key: (i32, i32),
    s: &Sprite,
    floor: f32,
) -> (f32, f32, f32, f32) {
    let whole = (0.0, 0.0, s.width, s.height);
    let dims = s
        .image
        .as_ref()
        .map(|im| (im.w as usize, im.h as usize))
        .or_else(|| d.indexed.get(&key).map(|ix| (ix.w as usize, ix.h as usize)));
    let Some((iw, ih)) = dims.filter(|&(w, h)| w > 0 && h > 0) else {
        return whole;
    };
    let pixels = d
        .indexed
        .get(&key)
        .filter(|_| s.image.is_none())
        .map(|ix| ix.pixels.read());
    let visible = |x: usize, y: usize| match (&s.image, &pixels) {
        (Some(im), _) => im.rgba()[(y * iw + x) * 4 + 3] > 16,
        (None, Some(pixels)) => pixels.get(y * iw + x).is_some_and(|&p| p != 0),
        _ => false,
    };
    let (kx, ky) = (s.width / iw as f32, s.height / ih as f32);
    let rows = ((floor / ky).ceil() as usize).min(ih);
    let Some([x0, y0, x1, y1]) = bounds(iw, rows, visible) else {
        return whole;
    };
    (
        x0 as f32 * kx,
        y0 as f32 * ky,
        (x1 - x0) as f32 * kx,
        (y1 - y0) as f32 * ky,
    )
}

#[cfg(test)]
mod tests {
    use super::bounds;
    use std::cell::Cell;

    fn of(rows: &[&str]) -> Option<[usize; 4]> {
        bounds(rows[0].len(), rows.len(), |x, y| {
            rows[y].as_bytes()[x] == b'#'
        })
    }

    #[test]
    fn the_box_wraps_every_painted_pixel() {
        assert_eq!(
            of(&[".....", "...#.", "..#..", "....."]),
            Some([2, 1, 4, 3])
        );
        assert_eq!(of(&["#....", ".....", "....#"]), Some([0, 0, 5, 3]));
        assert_eq!(of(&["...", "..."]), None);
    }

    #[test]
    fn the_inside_of_a_figure_is_not_read_again() {
        let reads = Cell::new(0);
        let figure = |x: usize, y: usize| {
            reads.set(reads.get() + 1);
            (10..90).contains(&x) && (10..90).contains(&y)
        };
        assert_eq!(bounds(100, 100, figure), Some([10, 10, 90, 90]));
        assert!(reads.get() < 5000, "{} of 10000 pixels", reads.get());
    }
}

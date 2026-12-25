use ume_engine::chardef::{CharDef, Sprite};

pub(crate) fn opaque_box(d: &CharDef, key: (i32, i32), s: &Sprite) -> (f32, f32, f32, f32) {
    opaque_box_above(d, key, s, s.height)
}

pub(crate) fn opaque_box_above(d: &CharDef, key: (i32, i32), s: &Sprite, floor: f32) -> (f32, f32, f32, f32) {
    let whole = (0.0, 0.0, s.width, s.height);
    let dims = s.image.as_ref().map(|im| (im.w as usize, im.h as usize)).or_else(|| d.indexed.get(&key).map(|ix| (ix.w as usize, ix.h as usize)));
    let Some((iw, ih)) = dims.filter(|&(w, h)| w > 0 && h > 0) else { return whole };
    let pixels = d.indexed.get(&key).filter(|_| s.image.is_none()).map(|ix| ix.pixels.read());
    let visible = |x: usize, y: usize| match (&s.image, &pixels) {
        (Some(im), _) => im.rgba()[(y * iw + x) * 4 + 3] > 16,
        (None, Some(pixels)) => pixels.get(y * iw + x).is_some_and(|&p| p != 0),
        _ => false,
    };
    let (kx, ky) = (s.width / iw as f32, s.height / ih as f32);
    let rows = ((floor / ky).ceil() as usize).min(ih);
    let (mut x0, mut y0, mut x1, mut y1) = (iw, ih, 0, 0);
    for y in 0..rows {
        for x in 0..iw {
            if visible(x, y) {
                (x0, x1) = (x0.min(x), x1.max(x + 1));
                (y0, y1) = (y0.min(y), y1.max(y + 1));
            }
        }
    }
    if x0 >= x1 || y0 >= y1 {
        return whole;
    }
    (x0 as f32 * kx, y0 as f32 * ky, (x1 - x0) as f32 * kx, (y1 - y0) as f32 * ky)
}

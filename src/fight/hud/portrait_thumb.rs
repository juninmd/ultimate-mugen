use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;
use ume_engine::chardef::ImageData;

const MAX_SIDE: u32 = 128;
const MAX_ENTRIES: usize = 256;

thread_local! {
    static THUMBS: RefCell<HashMap<u64, Arc<ImageData>>> = RefCell::new(HashMap::new());
}

pub(super) fn fit(img: &Arc<ImageData>) -> Arc<ImageData> {
    if img.w <= MAX_SIDE && img.h <= MAX_SIDE {
        return img.clone();
    }
    THUMBS.with(|thumbs| {
        let mut thumbs = thumbs.borrow_mut();
        if let Some(thumb) = thumbs.get(&img.id) {
            return thumb.clone();
        }
        if thumbs.len() >= MAX_ENTRIES {
            thumbs.clear();
        }
        let thumb = shrink(img);
        thumbs.insert(img.id, thumb.clone());
        thumb
    })
}

fn shrink(img: &ImageData) -> Arc<ImageData> {
    let k = MAX_SIDE as f32 / img.w.max(img.h) as f32;
    let (w, h) = (
        ((img.w as f32 * k).round() as u32).max(1),
        ((img.h as f32 * k).round() as u32).max(1),
    );
    ImageData::new(w, h, box_filter(img.rgba(), (img.w, img.h), (w, h)))
}

fn box_filter(src: &[u8], (sw, sh): (u32, u32), (dw, dh): (u32, u32)) -> Vec<u8> {
    let mut out = vec![0u8; (dw * dh * 4) as usize];
    for y in 0..dh {
        let (y0, y1) = (
            y * sh / dh,
            ((y + 1) * sh / dh).max(y * sh / dh + 1).min(sh),
        );
        for x in 0..dw {
            let (x0, x1) = (
                x * sw / dw,
                ((x + 1) * sw / dw).max(x * sw / dw + 1).min(sw),
            );
            let mut sum = [0u32; 4];
            for sy in y0..y1 {
                for sx in x0..x1 {
                    let i = ((sy * sw + sx) * 4) as usize;
                    let a = src[i + 3] as u32;
                    sum[0] += src[i] as u32 * a;
                    sum[1] += src[i + 1] as u32 * a;
                    sum[2] += src[i + 2] as u32 * a;
                    sum[3] += a;
                }
            }
            let n = (x1 - x0) * (y1 - y0);
            let o = ((y * dw + x) * 4) as usize;
            if sum[3] > 0 {
                for c in 0..3 {
                    out[o + c] = (sum[c] / sum[3]) as u8;
                }
            }
            out[o + 3] = (sum[3] / n) as u8;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{box_filter, fit, MAX_SIDE};
    use ume_engine::chardef::ImageData;

    #[test]
    fn big_portraits_shrink_once_and_small_ones_pass_through() {
        let big = ImageData::new(512, 256, vec![200u8; 512 * 256 * 4]);
        let thumb = fit(&big);
        assert_eq!((thumb.w, thumb.h), (MAX_SIDE, MAX_SIDE / 2));
        assert_eq!(
            fit(&big).id,
            thumb.id,
            "the thumbnail is cached, so it uploads once"
        );
        let small = ImageData::new(64, 64, vec![0u8; 64 * 64 * 4]);
        assert_eq!(fit(&small).id, small.id);
    }

    #[test]
    fn transparent_pixels_do_not_darken_the_edge_colour() {
        let src = [255, 0, 0, 255, 0, 0, 0, 0];
        let out = box_filter(&src, (2, 1), (1, 1));
        assert_eq!(&out, &[255, 0, 0, 127]);
    }
}

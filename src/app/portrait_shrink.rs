use super::*;
use std::cell::RefCell;
use std::collections::HashMap;
use ume_engine::chardef::ImageData;

const SHARP_UP_TO: f32 = 1.25;
const KEPT: usize = 512;

type Shrunk = HashMap<(u64, usize), Arc<ImageData>>;

thread_local! {
    static SHRUNK: RefCell<Shrunk> = RefCell::new(HashMap::new());
}

fn shrink(w: usize, h: usize, rgba: &[u8], step: usize) -> (u32, u32, Vec<u8>) {
    let (out_w, out_h) = (w.div_ceil(step), h.div_ceil(step));
    let mut out = Vec::with_capacity(out_w * out_h * 4);
    for top in (0..h).step_by(step) {
        for left in (0..w).step_by(step) {
            let (mut color, mut alpha, mut count) = ([0u32; 3], 0u32, 0u32);
            for y in top..(top + step).min(h) {
                for x in left..(left + step).min(w) {
                    let at = (y * w + x) * 4;
                    let a = rgba[at + 3] as u32;
                    for (sum, value) in color.iter_mut().zip(&rgba[at..at + 3]) {
                        *sum += *value as u32 * a;
                    }
                    alpha += a;
                    count += 1;
                }
            }
            out.extend(color.map(|sum| (sum / alpha.max(1)) as u8));
            out.push((alpha / count) as u8);
        }
    }
    (out_w as u32, out_h as u32, out)
}

fn shrunk(image: &ImageData, step: usize) -> Arc<ImageData> {
    SHRUNK.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.len() >= KEPT {
            cache.clear();
        }
        let made = cache.entry((image.id, step)).or_insert_with(|| {
            if step == 1 {
                return ImageData::new(image.w, image.h, image.rgba().clone());
            }
            let (w, h, rgba) = shrink(image.w as usize, image.h as usize, image.rgba(), step);
            ImageData::new(w, h, rgba)
        });
        made.clone()
    })
}

impl App {
    pub(crate) fn portrait_texture(
        &mut self,
        image: &Arc<ImageData>,
        zoom: f32,
    ) -> (Texture2D, f32) {
        let ratio = 1.0 / (zoom * self.ui.s).max(0.001);
        let whole = image.rgba().len() == (image.w * image.h * 4) as usize;
        if ratio <= SHARP_UP_TO || !whole {
            return (self.g.texture(image, true), 1.0);
        }
        let step = ratio as usize;
        let small = shrunk(image, step);
        (self.g.texture(&small, false), 1.0 / step as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_source_pixel_counts_in_the_small_picture() {
        let rgba = [[0, 0, 0, 255], [200, 100, 50, 255]].concat().repeat(8);
        let (w, h, small) = shrink(4, 4, &rgba, 2);
        assert_eq!((w, h), (2, 2));
        assert_eq!(small, [100, 50, 25, 255].repeat(4));
    }

    #[test]
    fn clear_pixels_do_not_tint_the_edge_of_a_figure() {
        let rgba = [[255, 0, 255, 0], [40, 80, 120, 255]].concat().repeat(2);
        assert_eq!(shrink(2, 2, &rgba, 2).2, [40, 80, 120, 127]);
    }

    #[test]
    fn a_size_that_does_not_divide_keeps_its_last_row_and_column() {
        let (w, h, small) = shrink(5, 3, &[9; 5 * 3 * 4], 2);
        assert_eq!((w, h, small.len()), (3, 2, 24));
        assert!(small.iter().all(|&v| v == 9));
    }
}

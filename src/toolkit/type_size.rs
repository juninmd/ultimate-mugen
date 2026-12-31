const SMALLEST: f32 = 4.0;
const CRISP_UP_TO: f32 = 48.0;
const STEPS_PER_OCTAVE: f32 = 12.0;

pub fn raster(px: f32) -> (u16, f32) {
    let px = px.max(SMALLEST);
    if px <= CRISP_UP_TO {
        return (px.round() as u16, 1.0);
    }
    let step = 2f32.powf((px.log2() * STEPS_PER_OCTAVE).round() / STEPS_PER_OCTAVE);
    let size = step.round();
    (size as u16, px / size)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sizes(from: f32, to: f32) -> impl Iterator<Item = f32> {
        (0..)
            .map(move |i| from + i as f32 * 0.13)
            .take_while(move |px| *px <= to)
    }

    #[test]
    fn small_text_is_never_resampled_so_no_row_of_a_letter_is_lost() {
        for px in sizes(SMALLEST, CRISP_UP_TO) {
            let (size, scale) = raster(px);
            assert_eq!(scale, 1.0, "{px}");
            assert!((size as f32 - px).abs() <= 0.5, "{px} became {size}");
        }
    }

    #[test]
    fn a_growing_title_reuses_few_glyph_sizes_and_keeps_its_exact_height() {
        let mut used = std::collections::BTreeSet::new();
        for px in sizes(CRISP_UP_TO + 0.1, 400.0) {
            let (size, scale) = raster(px);
            assert!((size as f32 * scale - px).abs() < 0.01, "{px}");
            used.insert(size);
        }
        assert!(used.len() < 45, "{} glyph sizes", used.len());
    }
}

use super::*;
use std::cell::RefCell;
use std::collections::HashMap;
use ume_engine::chardef::ImageData;

const FIGURE_MIN_HEIGHT: usize = 200;
const FIGURE_MAX_FILL: f32 = 0.6;
const BUST_HEIGHT: f32 = 0.46;
const HEAD_WIDTH: f32 = 0.22;
const HEADROOM: f32 = 0.05;
const THIN_ROW: f32 = 0.09;
const CUT_BAND: usize = 10;
const CUT_WIDTH: f32 = 0.66;
const SOLID: u8 = 8;

thread_local! {
    static BUSTS: RefCell<HashMap<u64, Option<Bust>>> = RefCell::new(HashMap::new());
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Bust {
    center: f32,
    top: f32,
    height: f32,
}

fn find_bust(w: usize, h: usize, rgba: &[u8]) -> Option<Bust> {
    if h < FIGURE_MIN_HEIGHT || rgba.len() < w * h * 4 {
        return None;
    }
    let solid = |x: usize, y: usize| rgba[(y * w + x) * 4 + 3] > SOLID;
    let rows: Vec<usize> = (0..h)
        .map(|y| (0..w).filter(|&x| solid(x, y)).count())
        .collect();
    let filled = rows.iter().sum::<usize>() as f32 / (w * h) as f32;
    let first = rows.iter().position(|&n| n > 0)?;
    let last = rows.iter().rposition(|&n| n > 0)?;
    if filled > FIGURE_MAX_FILL {
        return None;
    }
    let tall = (last + 1 - first) as f32;
    let base = rows[last - (last - first) / CUT_BAND..=last].iter().max()?;
    if *base as f32 >= tall * CUT_WIDTH {
        return None;
    }
    let head = (first..=last).find(|&y| rows[y] as f32 >= tall * THIN_ROW)?;
    let top = (head as f32 - tall * HEADROOM).max(first as f32);
    let height = tall * BUST_HEIGHT;
    let band = top as usize..((top + height * 0.5) as usize).min(h);
    let columns: Vec<usize> = (0..w)
        .map(|x| band.clone().filter(|&y| solid(x, y)).count())
        .collect();
    let reach = ((tall * HEAD_WIDTH) as usize / 2).max(1);
    let (mut sum, mut weight) = (0.0f64, 0.0f64);
    for x in 0..w {
        let near = &columns[x.saturating_sub(reach)..(x + reach + 1).min(w)];
        let mass = (near.iter().sum::<usize>() as f64).powi(3);
        sum += mass * (x as f64 + 0.5);
        weight += mass;
    }
    Some(Bust {
        center: (sum / weight) as f32,
        top,
        height,
    })
}

fn bust_of(image: &ImageData) -> Option<Bust> {
    BUSTS.with(|cache| {
        *cache
            .borrow_mut()
            .entry(image.id)
            .or_insert_with(|| find_bust(image.w as usize, image.h as usize, image.rgba()))
    })
}

fn place(bust: Bust, (iw, ih): (f32, f32), slot: Rect) -> (Rect, Rect) {
    let k = slot.h / bust.height;
    let wide = slot.w / k;
    let left = (bust.center - wide / 2.0).max(0.0);
    let right = (bust.center + wide / 2.0).min(iw);
    let bottom = (bust.top + bust.height).min(ih);
    let source = Rect::new(left, bust.top, right - left, bottom - bust.top);
    let x = slot.x + slot.w / 2.0 + (left - bust.center) * k;
    (source, Rect::new(x, slot.y, source.w * k, source.h * k))
}

impl App {
    pub(crate) fn draw_bust(&mut self, image: &Arc<ImageData>, slot: Rect, opacity: f32) -> bool {
        let Some(bust) = bust_of(image) else {
            return false;
        };
        let (source, at) = place(bust, (image.w as f32, image.h as f32), slot);
        let (texture, scale) = self.portrait_texture(image, slot.h / bust.height);
        let source = Rect::new(
            source.x * scale,
            source.y * scale,
            source.w * scale,
            source.h * scale,
        );
        draw_texture_ex(
            &texture,
            self.ui.x(at.x),
            self.ui.y(at.y),
            Color::new(1.0, 1.0, 1.0, opacity),
            DrawTextureParams {
                dest_size: Some(vec2(at.w * self.ui.s, at.h * self.ui.s)),
                source: Some(source),
                ..Default::default()
            },
        );
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: usize = 180;
    const H: usize = 210;

    fn paint(rgba: &mut [u8], x: std::ops::Range<usize>, y: std::ops::Range<usize>) {
        for row in y {
            for col in x.clone() {
                rgba[(row * W + col) * 4 + 3] = 255;
            }
        }
    }

    fn standing_figure() -> Vec<u8> {
        let mut rgba = vec![0; W * H * 4];
        paint(&mut rgba, 80..110, 20..50);
        paint(&mut rgba, 70..120, 50..120);
        paint(&mut rgba, 70..120, 120..200);
        rgba
    }

    #[test]
    fn a_full_body_portrait_is_framed_on_head_and_shoulders() {
        let mut rgba = standing_figure();
        paint(&mut rgba, 150..153, 2..120);
        let bust = find_bust(W, H, &rgba).expect("a figure on a clear background");
        assert!(
            (bust.center - 95.0).abs() < 8.0,
            "a spear moved the frame: {bust:?}"
        );
        assert!(
            bust.top <= 20.0 && bust.top + bust.height >= 80.0,
            "{bust:?}"
        );
        assert!(bust.height < H as f32 * 0.6, "{bust:?}");
    }

    #[test]
    fn a_portrait_that_already_shows_the_face_is_left_alone() {
        assert_eq!(find_bust(W, H, &vec![255; W * H * 4]), None);
        assert_eq!(find_bust(W, H, &vec![0; W * H * 4]), None);
        let small = vec![0, 0, 0, 255].repeat(25 * 25);
        assert_eq!(find_bust(25, 25, &small), None);
        assert_eq!(find_bust(W, H, &[]), None);
    }

    #[test]
    fn a_portrait_cut_at_the_chest_is_already_a_bust() {
        let mut rgba = vec![0; W * H * 4];
        paint(&mut rgba, 60..120, 10..110);
        paint(&mut rgba, 15..165, 110..205);
        assert_eq!(find_bust(W, H, &rgba), None);
    }

    #[test]
    fn a_wide_slot_never_reads_past_the_picture() {
        let bust = find_bust(W, H, &standing_figure()).expect("a figure");
        let slot = Rect::new(10.0, 20.0, 300.0, 50.0);
        let (source, at) = place(bust, (W as f32, H as f32), slot);
        assert!(source.x >= 0.0 && source.x + source.w <= W as f32);
        assert!(source.y >= 0.0 && source.y + source.h <= H as f32);
        assert!(at.x >= slot.x - 0.01 && at.x + at.w <= slot.x + slot.w + 0.01);
        let k = slot.h / bust.height;
        assert!((at.w / source.w - k).abs() < 0.001 && (at.h / source.h - k).abs() < 0.001);
    }
}

use crate::Gpu;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use ume_render::{Canvas, Color, Quad, Rect};

#[derive(Clone, Copy)]
struct Glyph {
    rect: Option<Rect>,
    left: f32,
    top: f32,
    advance: f32,
}

#[derive(Default)]
struct Spread(u64);

impl Hasher for Spread {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.write_u32(*b as u32);
        }
    }
    fn write_u32(&mut self, v: u32) {
        self.0 = (self.0 ^ v as u64)
            .wrapping_mul(0x9e37_79b9_7f4a_7c15)
            .rotate_left(29);
    }
}

type ByGlyph<T> = HashMap<u32, T, BuildHasherDefault<Spread>>;

fn slot(c: char, px: u16) -> u32 {
    (px as u32) << 21 | c as u32
}

pub struct Font {
    font: fontdue::Font,
    glyphs: ByGlyph<Glyph>,
    advances: ByGlyph<f32>,
    full: bool,
}

const LARGEST: u16 = 512;

fn on_pixel(at: f32, scale: f32) -> f32 {
    if scale == 1.0 {
        at.round()
    } else {
        at
    }
}

impl Font {
    pub fn from_bytes(bytes: &[u8]) -> Result<Font, String> {
        let font = fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default())
            .map_err(|e| e.to_string())?;
        Ok(Font {
            font,
            glyphs: ByGlyph::default(),
            advances: ByGlyph::default(),
            full: false,
        })
    }

    pub fn ascent(&self, size: u16, scale: f32) -> f32 {
        let px = size.clamp(1, LARGEST) as f32;
        self.font
            .horizontal_line_metrics(px)
            .map(|m| m.ascent)
            .unwrap_or(px * 0.8)
            * scale
    }

    pub fn measure(&mut self, text: &str, size: u16, scale: f32) -> [f32; 2] {
        let q = size.clamp(1, LARGEST);
        let px = q as f32;
        let (font, advances) = (&self.font, &mut self.advances);
        let width: f32 = text
            .chars()
            .map(|c| {
                *advances
                    .entry(slot(c, q))
                    .or_insert_with(|| font.metrics(c, px).advance_width)
            })
            .sum();
        let height = self
            .font
            .horizontal_line_metrics(px)
            .map(|m| m.new_line_size)
            .unwrap_or(px);
        [width * scale, height * scale]
    }

    fn glyph(&mut self, gpu: &mut Gpu, c: char, px: u16) -> Glyph {
        if let Some(g) = self.glyphs.get(&slot(c, px)) {
            return *g;
        }
        let (m, coverage) = self.font.rasterize(c, px as f32);
        let rect = (m.width > 0 && m.height > 0)
            .then(|| gpu.rgba_atlas.alloc(m.width as u32, m.height as u32))
            .flatten();
        if rect.is_none() && m.width > 0 && m.height > 0 {
            self.full = true;
            return Glyph {
                rect: None,
                left: 0.0,
                top: 0.0,
                advance: m.advance_width,
            };
        }
        if let Some(r) = rect {
            let rgba: Vec<u8> = coverage.iter().flat_map(|&a| [255, 255, 255, a]).collect();
            gpu.renderer.upload_rgba(&gpu.queue, r, &rgba);
        }
        let g = Glyph {
            rect,
            left: m.xmin as f32,
            top: -(m.ymin as f32 + m.height as f32),
            advance: m.advance_width,
        };
        self.glyphs.insert(slot(c, px), g);
        g
    }

    pub fn draw(
        &mut self,
        gpu: &mut Gpu,
        canvas: &mut Canvas,
        text: &str,
        x: f32,
        baseline: f32,
        (size, scale): (u16, f32),
        color: Color,
    ) -> f32 {
        let q = size.clamp(1, LARGEST);
        let mut pen = x;
        for c in text.chars() {
            let g = self.glyph(gpu, c, q);
            if let Some(r) = g.rect {
                let dst = [
                    on_pixel(pen + g.left * scale, scale),
                    on_pixel(baseline + g.top * scale, scale),
                    r.w as f32 * scale,
                    r.h as f32 * scale,
                ];
                let mut quad = Quad::new(dst, r, gpu.renderer.atlas_size, ume_render::RGBA_SPRITE);
                quad.mul = color.0;
                canvas.sprite(quad);
            }
            pen += g.advance * scale;
        }
        pen - x
    }

    pub fn cached_glyphs(&self) -> usize {
        self.glyphs.len()
    }

    pub fn clear_cache(&mut self) {
        self.glyphs.clear();
        self.full = false;
    }

    pub fn atlas_full(&self) -> bool {
        self.full
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_without_rasterizing() {
        let mut f = Font::from_bytes(include_bytes!("../../../assets/fonts/Rajdhani.ttf")).unwrap();
        let [w1, h] = f.measure("A", 32, 1.0);
        let [w3, _] = f.measure("AAA", 32, 1.0);
        assert!(w1 > 0.0 && h > 0.0);
        assert!((w3 - 3.0 * w1).abs() < 0.01);
        assert!(f.ascent(32, 1.0) > 0.0);
        assert_eq!(f.cached_glyphs(), 0);
    }
    #[test]
    fn a_scaled_text_measures_as_wide_as_it_is_drawn() {
        let mut f = Font::from_bytes(include_bytes!("../../../assets/fonts/Rajdhani.ttf")).unwrap();
        let [plain, _] = f.measure("ULTIMATE", 64, 1.0);
        let [scaled, _] = f.measure("ULTIMATE", 64, 1.03);
        assert!((scaled - plain * 1.03).abs() < 0.01);
    }

    #[test]
    fn an_unscaled_letter_starts_on_a_whole_pixel_so_its_edge_row_is_kept() {
        for at in [10.0, 10.25, 10.5, 10.75, -3.5] {
            assert_eq!(on_pixel(at, 1.0).fract(), 0.0, "{at}");
        }
        assert_eq!(on_pixel(10.5, 1.03), 10.5);
    }

    #[test]
    fn every_letter_at_every_size_has_its_own_slot() {
        assert_ne!(slot('A', 12), slot('A', 13));
        assert_ne!(slot('A', 12), slot('B', 12));
        assert_eq!(slot(char::MAX, LARGEST) >> 21, LARGEST as u32);
    }
}

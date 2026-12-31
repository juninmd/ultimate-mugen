use super::cut::Cut;
use super::*;

#[derive(Clone, Copy)]
enum Slot {
    Blank,
    At(ume_render::Rect, Cut),
}

struct IndexedInner {
    slot: Cell<Option<(u32, Slot)>>,
    source: Box<dyn Fn() -> Arc<Vec<u8>>>,
    w: u32,
    h: u32,
}

#[derive(Clone)]
pub struct IndexedTexture(Rc<IndexedInner>);

impl IndexedTexture {
    pub fn new(w: u32, h: u32, source: impl Fn() -> Arc<Vec<u8>> + 'static) -> IndexedTexture {
        IndexedTexture(Rc::new(IndexedInner {
            slot: Cell::new(None),
            source: Box::new(source),
            w,
            h,
        }))
    }

    fn pixels(&self) -> Arc<Vec<u8>> {
        sized((self.0.source)(), self.pixels_len() as usize)
    }

    fn slot(&self, f: &mut Frame) -> Option<Slot> {
        let gen = index_generation();
        if let Some((_, slot)) = self.0.slot.get().filter(|(g, _)| *g == gen) {
            return Some(slot);
        }
        let (pixels, w) = (self.pixels(), self.0.w as usize);
        let slot = match Cut::around(&pixels, w, self.0.h as usize) {
            None => Slot::Blank,
            Some(cut) => {
                let Some(r) = f.gpu.index_atlas.alloc(cut.w, cut.h) else {
                    INDEX_FULL.with(|a| a.set(true));
                    return None;
                };
                f.gpu
                    .renderer
                    .upload_indexed(&f.gpu.queue, r, &cut.take(&pixels, w));
                note_upload(cut.w as u64 * cut.h as u64);
                Slot::At(r, cut)
            }
        };
        self.0.slot.set(Some((gen, slot)));
        Some(slot)
    }

    pub fn is_resident(&self) -> bool {
        self.0
            .slot
            .get()
            .is_some_and(|(g, _)| g == index_generation())
    }

    pub fn pixels_len(&self) -> u64 {
        self.0.w as u64 * self.0.h as u64
    }

    pub fn prefetch(&self, max_occupancy: f32) -> bool {
        with(|f| {
            self.is_resident()
                || (f.gpu.index_atlas.occupancy() < max_occupancy && self.slot(f).is_some())
        })
    }
}

fn sized(pixels: Arc<Vec<u8>>, needed: usize) -> Arc<Vec<u8>> {
    if pixels.len() == needed {
        return pixels;
    }
    let mut padded = pixels[..pixels.len().min(needed)].to_vec();
    padded.resize(needed, 0);
    Arc::new(padded)
}

fn painted(pixels: &[u8], colors: &[[u8; 4]; 256]) -> Vec<u8> {
    pixels.iter().flat_map(|&p| colors[p as usize]).collect()
}

fn draw_painted(
    f: &mut Frame,
    t: &IndexedTexture,
    palette: &Palette,
    x: f32,
    y: f32,
    c: Color,
    p: DrawTextureParams,
) {
    let inner = &t.0;
    let copy = Texture2D::from_rgba_transient(
        inner.w as u16,
        inner.h as u16,
        Arc::new(painted(&t.pixels(), palette.colors())),
    );
    if let Some(r) = copy.rect(f) {
        push_textured(
            f,
            r,
            RGBA_SPRITE,
            [inner.w as f32, inner.h as f32],
            x,
            y,
            c,
            p,
        );
    }
}

pub fn draw_indexed_ex(
    t: &IndexedTexture,
    palette: &Palette,
    x: f32,
    y: f32,
    c: Color,
    p: DrawTextureParams,
) {
    with(|f| match (t.slot(f), palette.row(f)) {
        (Some(Slot::Blank), _) => {}
        (Some(Slot::At(r, cut)), Some(row)) => {
            if let Some((x, y, p)) = cut.place([t.0.w as f32, t.0.h as f32], x, y, p) {
                push_textured(f, r, row, [r.w as f32, r.h as f32], x, y, c, p);
            }
        }
        _ => draw_painted(f, t, palette, x, y, c, p),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_of_the_wrong_size_is_padded_or_cut_to_its_slot() {
        assert_eq!(*sized(Arc::new(vec![1, 2]), 3), [1, 2, 0]);
        assert_eq!(*sized(Arc::new(vec![1, 2]), 1), [1]);
    }

    #[test]
    fn a_sprite_painted_for_a_full_atlas_keeps_its_colours_and_its_transparency() {
        let mut colors = [[0u8; 4]; 256];
        colors[7] = [10, 20, 30, 255];
        assert_eq!(painted(&[0, 7], &colors), [0, 0, 0, 0, 10, 20, 30, 255]);
    }
}

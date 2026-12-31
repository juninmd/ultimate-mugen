use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, Weak};
use ume_formats::png::decode_png;
use ume_formats::png_palette::palette_of;

type Bytes = Arc<Vec<u8>>;

#[derive(Clone, Default)]
pub struct Pixels {
    pub indexed: Option<Bytes>,
    pub rgba: Option<Bytes>,
    pub palette: Option<Bytes>,
}

struct Living {
    file: Weak<Vec<u8>>,
    pixels: Weak<Vec<u8>>,
    truecolor: bool,
    palette: Option<Bytes>,
}

impl Living {
    fn revive(&self, file: &Bytes) -> Option<Pixels> {
        if !std::ptr::eq(self.file.as_ptr(), Arc::as_ptr(file)) {
            return None;
        }
        let pixels = Some(self.pixels.upgrade()?);
        let (indexed, rgba) = if self.truecolor {
            (None, pixels)
        } else {
            (pixels, None)
        };
        Some(Pixels {
            indexed,
            rgba,
            palette: self.palette.clone(),
        })
    }
}

static LIVING: LazyLock<Mutex<HashMap<usize, Living>>> = LazyLock::new(Default::default);

fn living() -> MutexGuard<'static, HashMap<usize, Living>> {
    LIVING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

type Shelf = Mutex<HashMap<u64, Vec<Weak<Vec<u8>>>>>;

static FILES: LazyLock<Shelf> = LazyLock::new(Default::default);
static PALETTES: LazyLock<Shelf> = LazyLock::new(Default::default);

fn shelved(shelf: &Shelf, mark: u64, bytes: &[u8], fresh: impl FnOnce() -> Bytes) -> Bytes {
    let mut shelf = shelf
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let alike = shelf.entry(mark).or_default();
    if let Some(found) = alike
        .iter()
        .filter_map(Weak::upgrade)
        .find(|found| found.as_slice() == bytes)
    {
        return found;
    }
    let fresh = fresh();
    alike.push(Arc::downgrade(&fresh));
    fresh
}

fn checksum_of(png: &[u8]) -> u64 {
    let crc = png
        .len()
        .checked_sub(16)
        .and_then(|at| png[at..].first_chunk::<4>());
    crc.map_or(0, |crc| u32::from_be_bytes(*crc) as u64) << 32 | png.len() as u64
}

pub fn same_file(file: &Bytes) -> Bytes {
    shelved(&FILES, checksum_of(file), file, || file.clone())
}

pub fn palette(file: &[u8]) -> Option<Bytes> {
    let colors = palette_of(file)?;
    let mark = colors.as_chunks::<8>().0.iter().fold(0u64, |mark, part| {
        (mark.rotate_left(5) ^ u64::from_le_bytes(*part)).wrapping_mul(0x9e37_79b9_7f4a_7c15)
    });
    Some(shelved(&PALETTES, mark, &colors, || {
        Arc::new(colors.clone())
    }))
}

pub fn forget_the_dead() {
    living().retain(|_, entry| entry.pixels.strong_count() > 0);
    for shelf in [&FILES, &PALETTES] {
        shelf
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .retain(|_, alike| {
                alike.retain(|bytes| bytes.strong_count() > 0);
                !alike.is_empty()
            });
    }
}

pub fn decode(file: &Bytes, truecolor: bool) -> Pixels {
    let key = Arc::as_ptr(file) as usize;
    if let Some(found) = living()
        .get(&key)
        .filter(|entry| entry.truecolor == truecolor)
        .and_then(|entry| entry.revive(file))
    {
        return found;
    }
    let Ok(png) = decode_png(file) else {
        return Pixels::default();
    };
    let pixels = if truecolor { png.rgba } else { png.indexed }.map(Arc::new);
    let palette = png.palette.filter(|_| !truecolor).map(Arc::new);
    if let Some(alive) = &pixels {
        living().insert(
            key,
            Living {
                file: Arc::downgrade(file),
                pixels: Arc::downgrade(alive),
                truecolor,
                palette: palette.clone(),
            },
        );
    }
    let (indexed, rgba) = if truecolor {
        (None, pixels)
    } else {
        (pixels, None)
    };
    Pixels {
        indexed,
        rgba,
        palette,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture() -> Bytes {
        Arc::new(ume_formats::png_encode::encode_palette_png(
            2,
            1,
            &[1, 2],
            &[[9, 8, 7, 255]; 256],
            9,
        ))
    }

    #[test]
    fn both_sides_of_a_mirror_match_share_the_same_pixels() {
        let file = picture();
        let (left, right) = (decode(&file, false), decode(&file, false));
        assert!(Arc::ptr_eq(
            left.indexed.as_ref().unwrap(),
            right.indexed.as_ref().unwrap()
        ));
        assert_eq!(left.palette, right.palette);
    }

    #[test]
    fn pixels_are_freed_when_the_last_fighter_leaves() {
        let file = picture();
        let first = decode(&file, false);
        let watch = Arc::downgrade(first.indexed.as_ref().unwrap());
        drop(first);
        assert!(
            watch.upgrade().is_none(),
            "the pool must not keep a fighter alive"
        );
        assert_eq!(decode(&file, false).indexed.unwrap().as_slice(), [1, 2]);
    }

    #[test]
    fn two_reads_of_one_file_keep_a_single_copy() {
        let (one, other) = (same_file(&picture()), same_file(&picture()));
        assert!(Arc::ptr_eq(&one, &other));
        assert!(Arc::ptr_eq(
            &palette(&one).unwrap(),
            &palette(&picture()).unwrap()
        ));
        let bigger = Arc::new(ume_formats::png_encode::encode_palette_png(
            1,
            2,
            &[1, 2],
            &[[9, 8, 7, 255]; 256],
            9,
        ));
        assert!(!Arc::ptr_eq(&one, &same_file(&bigger)));
    }

    #[test]
    fn equal_pictures_of_two_fighters_stay_apart() {
        let (one, other) = (picture(), picture());
        let (a, b) = (decode(&one, false), decode(&other, false));
        assert!(!Arc::ptr_eq(
            a.indexed.as_ref().unwrap(),
            b.indexed.as_ref().unwrap()
        ));
    }
}

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, Weak};
use ume_formats::png::decode_png;
use ume_formats::sprite_border::{crop, Ink};

type Bytes = Arc<Vec<u8>>;

#[derive(Clone, Default)]
pub struct Pixels {
    pub indexed: Option<Bytes>,
    pub rgba: Option<Bytes>,
    pub palette: Option<Bytes>,
    pub cropped: Option<Ink>,
}

struct Living {
    file: Weak<Vec<u8>>,
    pixels: Weak<Vec<u8>>,
    truecolor: bool,
    whole: bool,
    palette: Option<Bytes>,
    cropped: Option<Ink>,
}

impl Living {
    fn revive(&self, file: &Bytes) -> Option<Pixels> {
        if !std::ptr::eq(self.file.as_ptr(), Arc::as_ptr(file)) {
            return None;
        }
        let pixels = Some(self.pixels.upgrade()?);
        let (indexed, rgba) = if self.truecolor { (None, pixels) } else { (pixels, None) };
        Some(Pixels { indexed, rgba, palette: self.palette.clone(), cropped: self.cropped })
    }
}

static LIVING: LazyLock<Mutex<HashMap<usize, Living>>> = LazyLock::new(Default::default);

fn living() -> MutexGuard<'static, HashMap<usize, Living>> {
    LIVING.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub fn forget_the_dead() {
    living().retain(|_, entry| entry.pixels.strong_count() > 0);
}

pub fn decode(file: &Bytes, truecolor: bool, whole: bool) -> Pixels {
    let key = Arc::as_ptr(file) as usize;
    if let Some(found) = living().get(&key).filter(|entry| entry.truecolor == truecolor && entry.whole == whole).and_then(|entry| entry.revive(file)) {
        return found;
    }
    let Ok(png) = decode_png(file) else { return Pixels::default() };
    let canvas = if truecolor { png.rgba } else { png.indexed };
    let inner = canvas.as_ref().filter(|_| !whole).and_then(|canvas| crop(canvas, png.width, png.height, if truecolor { 4 } else { 1 }));
    let (cropped, pixels) = match inner {
        Some((ink, kept)) => (Some(ink), Some(Arc::new(kept))),
        None => (None, canvas.map(Arc::new)),
    };
    let palette = png.palette.filter(|_| !truecolor).map(Arc::new);
    if let Some(alive) = &pixels {
        living().insert(key, Living { file: Arc::downgrade(file), pixels: Arc::downgrade(alive), truecolor, whole, palette: palette.clone(), cropped });
    }
    let (indexed, rgba) = if truecolor { (None, pixels) } else { (pixels, None) };
    Pixels { indexed, rgba, palette, cropped }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture() -> Bytes {
        Arc::new(ume_formats::png_encode::encode_palette_png(2, 1, &[1, 2], &[[9, 8, 7, 255]; 256], 9))
    }

    #[test]
    fn both_sides_of_a_mirror_match_share_the_same_pixels() {
        let file = picture();
        let (left, right) = (decode(&file, false, false), decode(&file, false, false));
        assert!(Arc::ptr_eq(left.indexed.as_ref().unwrap(), right.indexed.as_ref().unwrap()));
        assert_eq!(left.palette, right.palette);
    }

    #[test]
    fn pixels_are_freed_when_the_last_fighter_leaves() {
        let file = picture();
        let first = decode(&file, false, false);
        let watch = Arc::downgrade(first.indexed.as_ref().unwrap());
        drop(first);
        assert!(watch.upgrade().is_none(), "the pool must not keep a fighter alive");
        assert_eq!(decode(&file, false, false).indexed.unwrap().as_slice(), [1, 2]);
    }

    #[test]
    fn equal_pictures_of_two_fighters_stay_apart() {
        let (one, other) = (picture(), picture());
        let (a, b) = (decode(&one, false, false), decode(&other, false, false));
        assert!(!Arc::ptr_eq(a.indexed.as_ref().unwrap(), b.indexed.as_ref().unwrap()));
    }
}

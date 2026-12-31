use std::sync::Arc;

#[derive(Clone, Debug)]
pub enum IndexPixels {
    Raw(Arc<Vec<u8>>),
    Packed(Arc<Vec<u8>>),
}

impl IndexPixels {
    pub fn read(&self) -> Arc<Vec<u8>> {
        match self {
            IndexPixels::Raw(pixels) => pixels.clone(),
            IndexPixels::Packed(png) => crate::perf::time("sprite:unpack", || {
                Arc::new(
                    ume_formats::png::decode_png(png)
                        .ok()
                        .and_then(|png| png.indexed)
                        .unwrap_or_default(),
                )
            }),
        }
    }

    pub fn held_bytes(&self) -> usize {
        match self {
            IndexPixels::Raw(bytes) | IndexPixels::Packed(bytes) => bytes.len(),
        }
    }

    pub fn id(&self) -> usize {
        match self {
            IndexPixels::Raw(bytes) | IndexPixels::Packed(bytes) => Arc::as_ptr(bytes) as usize,
        }
    }
}

impl From<Arc<Vec<u8>>> for IndexPixels {
    fn from(pixels: Arc<Vec<u8>>) -> Self {
        IndexPixels::Raw(pixels)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture() -> Vec<u8> {
        ume_formats::png_encode::encode_palette_png(2, 1, &[1, 2], &[[9, 8, 7, 255]; 256], 9)
    }

    #[test]
    fn a_packed_picture_reads_the_same_pixels_and_keeps_only_the_file() {
        let packed = IndexPixels::Packed(Arc::new(picture()));
        let first = packed.read();
        assert_eq!(first.as_slice(), [1, 2]);
        assert_eq!(Arc::strong_count(&first), 1);
    }

    #[test]
    fn a_broken_file_draws_nothing_instead_of_failing() {
        assert!(IndexPixels::Packed(Arc::new(picture()[..40].to_vec()))
            .read()
            .is_empty());
    }
}

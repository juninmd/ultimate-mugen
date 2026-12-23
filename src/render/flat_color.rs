use ume_engine::chardef::ImageData;

const MIN_OPAQUE: f32 = 0.9;
const MAX_SPREAD: f32 = 0.2;
const SAMPLES: usize = 256;

pub(super) fn luma([r, g, b]: [f32; 3]) -> f32 {
    r * 0.299 + g * 0.587 + b * 0.114
}

pub(super) fn flat_color(img: &ImageData) -> Option<[u8; 3]> {
    let pixels = img.rgba();
    let count = pixels.len() / 4;
    let step = (count / SAMPLES).max(1);
    let (mut seen, mut opaque, mut sum, mut lo, mut hi) =
        (0usize, 0usize, [0.0f32; 3], 1.0f32, 0.0f32);
    for px in pixels.chunks_exact(4).step_by(step) {
        seen += 1;
        if px[3] < 128 {
            continue;
        }
        opaque += 1;
        let c = [px[0], px[1], px[2]].map(|v| v as f32 / 255.0);
        let l = luma(c);
        (lo, hi) = (lo.min(l), hi.max(l));
        for k in 0..3 {
            sum[k] += c[k];
        }
    }
    if opaque == 0 || (opaque as f32) < seen as f32 * MIN_OPAQUE || hi - lo > MAX_SPREAD {
        return None;
    }
    Some(sum.map(|v| (v / opaque as f32 * 255.0).round() as u8))
}

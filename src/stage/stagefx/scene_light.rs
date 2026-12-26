use super::*;
use ume_engine::chardef::ImageData;

const HUE_WEIGHT: f32 = 0.3;
const DARKEST: f32 = 0.78;
const BRIGHT_LUMA: f32 = 0.45;
const STEP: usize = 7;

pub fn scene_light(image: &ImageData) -> [f32; 3] {
    let (w, h) = (image.w as usize, image.h as usize);
    let rgba = image.rgba();
    if w == 0 || h == 0 || rgba.len() < w * h * 4 {
        return [1.0; 3];
    }
    let mut sum = [0u64; 3];
    let mut n = 0u64;
    for y in (h * 3 / 10..h * 9 / 10).step_by(STEP) {
        for x in (0..w).step_by(STEP) {
            let i = (y * w + x) * 4;
            (0..3).for_each(|k| sum[k] += rgba[i + k] as u64);
            n += 1;
        }
    }
    if n == 0 {
        return [1.0; 3];
    }
    let c = sum.map(|v| v as f32 / n as f32 / 255.0);
    let peak = c[0].max(c[1]).max(c[2]).max(1e-3);
    let luma = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    let light = (DARKEST + (1.0 - DARKEST) * luma / BRIGHT_LUMA).clamp(DARKEST, 1.0);
    c.map(|v| ((1.0 - HUE_WEIGHT) + HUE_WEIGHT * v / peak) * light)
}

impl StageReact {
    pub fn light_from(&mut self, image: &ImageData) {
        if matches!(
            self.kind,
            StageKind::Arena
                | StageKind::GlacierLagoon
                | StageKind::SkyArchipelago
                | StageKind::AtlantisDepths
                | StageKind::SteampunkFoundry
                | StageKind::HauntedHollow
                | StageKind::OrbitalStation
        ) {
            self.look.tint = scene_light(image);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(rgb: [u8; 3]) -> std::sync::Arc<ImageData> {
        ImageData::new(40, 40, [rgb[0], rgb[1], rgb[2], 255].repeat(1600))
    }

    #[test]
    fn night_scene_cools_and_dims_the_fighters() {
        let t = scene_light(&flat([40, 50, 90]));
        assert!(t[2] > t[0] && t[2] > t[1]);
        assert!(t
            .iter()
            .all(|v| *v < 0.95 && *v >= DARKEST * (1.0 - HUE_WEIGHT)));
    }

    #[test]
    fn bright_neutral_scene_keeps_the_sprites_untouched() {
        let t = scene_light(&flat([230, 230, 230]));
        assert!(t.iter().all(|v| (*v - 1.0).abs() < 1e-4));
    }

    #[test]
    fn warm_desert_light_warms_without_going_dark() {
        let t = scene_light(&flat([200, 140, 70]));
        assert!(t[0] > t[1] && t[1] > t[2] && t[2] > 0.7);
    }

    #[test]
    fn broken_image_falls_back_to_neutral_light() {
        let bad = ImageData::new(10, 10, vec![0u8; 12]);
        assert_eq!(scene_light(&bad), [1.0; 3]);
    }
}

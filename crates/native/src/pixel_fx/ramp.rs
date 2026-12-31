use super::Flavor;

pub(super) const TONES: usize = 5;
pub(super) type Ramp = [[u8; 3]; TONES];

const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
const DITHER: f32 = 0.055;
const GLOW: [u8; TONES] = [60, 108, 152, 176, 200];
const MATTER: [u8; TONES] = [150, 184, 206, 220, 230];

pub(super) fn opacity(flavor: Flavor) -> [u8; TONES] {
    if flavor == Flavor::Stone {
        MATTER
    } else {
        GLOW
    }
}

fn default_ramp(flavor: Flavor) -> Ramp {
    match flavor {
        Flavor::Flame => [
            [106, 20, 8],
            [214, 52, 12],
            [255, 122, 24],
            [255, 196, 58],
            [255, 246, 198],
        ],
        Flavor::Crystal => [
            [24, 52, 120],
            [44, 124, 208],
            [104, 200, 246],
            [184, 240, 255],
            [255, 255, 255],
        ],
        Flavor::Arc => [
            [112, 62, 6],
            [222, 146, 6],
            [255, 214, 48],
            [255, 244, 148],
            [255, 255, 255],
        ],
        Flavor::Liquid => [
            [14, 42, 104],
            [22, 104, 198],
            [46, 176, 240],
            [144, 230, 255],
            [246, 255, 255],
        ],
        Flavor::Stone => [
            [58, 36, 22],
            [122, 74, 40],
            [186, 126, 70],
            [226, 182, 124],
            [252, 234, 198],
        ],
        Flavor::Gust => [
            [14, 76, 70],
            [32, 158, 136],
            [90, 222, 186],
            [182, 248, 224],
            [255, 255, 255],
        ],
        Flavor::Void => [
            [24, 6, 36],
            [76, 20, 116],
            [142, 46, 200],
            [210, 128, 246],
            [250, 228, 255],
        ],
        Flavor::Radiant => [
            [108, 74, 16],
            [218, 162, 34],
            [255, 226, 104],
            [255, 246, 196],
            [255, 255, 255],
        ],
    }
}

fn parse(color: &str) -> Option<[u8; 3]> {
    let digits = color.strip_prefix('#')?;
    if digits.len() != 6 {
        return None;
    }
    let value = u32::from_str_radix(digits, 16).ok()?;
    Some([(value >> 16) as u8, (value >> 8) as u8, value as u8])
}

fn blend(from: [u8; 3], to: [u8; 3], amount: f32) -> [u8; 3] {
    std::array::from_fn(|i| {
        (from[i] as f32 + (to[i] as f32 - from[i] as f32) * amount).round() as u8
    })
}

pub(super) fn pick(color: &str, flavor: Flavor) -> Ramp {
    let Some(base) = parse(color) else {
        return default_ramp(flavor);
    };
    let (night, white) = ([18, 8, 30], [255, 255, 255]);
    [
        blend(base, night, 0.42),
        blend(base, night, 0.18),
        base,
        blend(base, white, 0.45),
        blend(base, white, 0.88),
    ]
}

pub(super) fn tone(
    ramp: &Ramp,
    opacity: &[u8; TONES],
    value: f32,
    column: usize,
    row: usize,
) -> Option<[u8; 4]> {
    if value <= 0.0 {
        return None;
    }
    let threshold = BAYER[row % 4][column % 4] as f32 / 15.0 - 0.5;
    let level =
        ((value + threshold * 2.0 * DITHER) * TONES as f32).clamp(0.0, TONES as f32 - 1.0) as usize;
    let [r, g, b] = ramp[level];
    Some([r, g, b, opacity[level]])
}

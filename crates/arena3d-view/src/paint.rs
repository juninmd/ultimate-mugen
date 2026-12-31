pub type Tone = [f32; 3];

pub const fn hex(code: u32) -> Tone {
    [
        ((code >> 16) & 255) as f32 / 255.0,
        ((code >> 8) & 255) as f32 / 255.0,
        (code & 255) as f32 / 255.0,
    ]
}

fn byte(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

pub fn linear(tone: Tone) -> Tone {
    tone.map(|v| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    })
}

pub fn encode(tone: Tone) -> Tone {
    tone.map(|v| {
        if v <= 0.0031308 {
            v * 12.92
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        }
    })
}

pub fn matte(tone: Tone) -> [u8; 4] {
    [byte(tone[0]), byte(tone[1]), byte(tone[2]), 0]
}

pub fn shine(tone: Tone, power: f32) -> [u8; 4] {
    matte(tone.map(|v| v * power))
}

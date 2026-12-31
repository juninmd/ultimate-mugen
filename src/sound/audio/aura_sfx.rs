use super::synth_kit::{boom, echo, noise, sec, shimmer, tone};

pub const KINDS: &[(&str, u32)] = &[
    ("aura_fire", 1),
    ("aura_ice", 1),
    ("aura_lightning", 1),
    ("aura_water", 1),
    ("aura_earth", 1),
    ("aura_wind", 1),
    ("aura_shadow", 1),
    ("aura_light", 1),
];

fn fire() -> Vec<f32> {
    let mut out = vec![0.0f32; sec(1.8)];
    noise(&mut out, 0.0, 1.5, 0.9, 300.0, 2600.0, 101);
    for i in 0..14 {
        let at = 0.15 + i as f32 * 0.09 + (i * 7 % 5) as f32 * 0.013;
        noise(&mut out, at, 0.05, 0.5, 5200.0, 1800.0, 200 + i);
    }
    boom(&mut out, 0.12, 58.0, 0.7, 0.8);
    out
}

fn ice() -> Vec<f32> {
    let mut out = vec![0.0f32; sec(1.9)];
    for i in 0..9 {
        let at = i as f32 * 0.055;
        shimmer(&mut out, at, 900.0 + i as f32 * 190.0, 0.5, 0.11);
        noise(&mut out, at, 0.03, 0.6, 7000.0, 4000.0, 300 + i);
    }
    noise(&mut out, 0.5, 0.4, 0.5, 8000.0, 2500.0, 320);
    shimmer(&mut out, 0.55, 1760.0, 1.2, 0.1);
    echo(&mut out, 0.13, 0.35);
    out
}

fn lightning() -> Vec<f32> {
    let mut out = vec![0.0f32; sec(1.8)];
    for (i, at) in [0.0f32, 0.11, 0.17, 0.42].iter().enumerate() {
        noise(&mut out, *at, 0.09, 1.1, 9000.0, 900.0, 400 + i as u32);
    }
    boom(&mut out, 0.05, 48.0, 0.9, 1.2);
    for i in 0..18 {
        tone(
            &mut out,
            0.5 + i as f32 * 0.05,
            1900.0 - i as f32 * 40.0,
            240.0,
            0.03,
            0.16,
            5,
        );
    }
    out
}

fn water() -> Vec<f32> {
    let mut out = vec![0.0f32; sec(1.9)];
    noise(&mut out, 0.0, 0.7, 0.8, 500.0, 3200.0, 501);
    noise(&mut out, 0.5, 1.2, 0.8, 2600.0, 350.0, 502);
    for i in 0..12 {
        let start = 260.0 + (i * 97 % 420) as f32;
        tone(
            &mut out,
            0.2 + i as f32 * 0.1,
            start,
            start * 2.1,
            0.08,
            0.14,
            1,
        );
    }
    echo(&mut out, 0.09, 0.25);
    out
}

fn earth() -> Vec<f32> {
    let mut out = vec![0.0f32; sec(2.0)];
    boom(&mut out, 0.0, 36.0, 1.2, 1.5);
    for i in 0..10 {
        let at = 0.12 + i as f32 * 0.12;
        noise(&mut out, at, 0.12, 0.7, 700.0, 140.0, 600 + i);
        tone(&mut out, at, 120.0 - i as f32 * 5.0, 42.0, 0.13, 0.3, 3);
    }
    out
}

fn wind() -> Vec<f32> {
    let mut out = vec![0.0f32; sec(2.0)];
    for (i, at) in [0.0f32, 0.35, 0.75].iter().enumerate() {
        noise(&mut out, *at, 0.55, 0.9, 500.0, 6500.0, 700 + i as u32);
        noise(&mut out, at + 0.4, 0.6, 0.6, 6000.0, 500.0, 710 + i as u32);
    }
    tone(&mut out, 0.0, 240.0, 780.0, 1.4, 0.06, 1);
    out
}

fn shadow() -> Vec<f32> {
    let mut out = vec![0.0f32; sec(2.2)];
    for ratio in [1.0f32, 1.06, 1.5, 2.12] {
        tone(&mut out, 0.0, 150.0 * ratio, 44.0 * ratio, 2.0, 0.22, 4);
    }
    noise(&mut out, 0.0, 1.8, 0.5, 200.0, 900.0, 801);
    boom(&mut out, 0.7, 34.0, 0.8, 1.2);
    echo(&mut out, 0.21, 0.45);
    out
}

fn light() -> Vec<f32> {
    let mut out = vec![0.0f32; sec(2.0)];
    for (i, freq) in [523.25f32, 659.25, 783.99, 1046.5, 1318.5]
        .iter()
        .enumerate()
    {
        tone(&mut out, i as f32 * 0.07, *freq, *freq, 1.3, 0.15, 3);
    }
    shimmer(&mut out, 0.35, 1046.5, 1.4, 0.07);
    noise(&mut out, 0.0, 0.5, 0.3, 1200.0, 7000.0, 901);
    echo(&mut out, 0.16, 0.35);
    out
}

pub fn render(kind: &str) -> Vec<f32> {
    match kind {
        "aura_fire" => fire(),
        "aura_ice" => ice(),
        "aura_lightning" => lightning(),
        "aura_water" => water(),
        "aura_earth" => earth(),
        "aura_wind" => wind(),
        "aura_shadow" => shadow(),
        _ => light(),
    }
}

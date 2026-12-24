use super::synth_kit::{boom, echo, noise, sec, shimmer, tone};

pub const KINDS: &[(&str, u32)] = &[("transform2", 1), ("transform3", 1), ("formready", 1)];

fn charge(out: &mut [f32], chord: &[f32], at: f32, dur: f32, gain: f32) {
    for (i, ratio) in chord.iter().enumerate() {
        tone(
            out,
            at,
            70.0 * ratio,
            520.0 * ratio,
            dur,
            gain - i as f32 * 0.02,
            3,
        );
    }
    noise(
        out,
        at,
        dur,
        0.5,
        220.0,
        5200.0,
        7 + i32::from(chord.len() > 3) as u32,
    );
}

fn second_form() -> Vec<f32> {
    let mut out = vec![0.0f32; sec(2.2)];
    charge(&mut out, &[1.0, 1.5, 2.0, 3.0], 0.0, 1.1, 0.16);
    boom(&mut out, 1.1, 60.0, 1.1, 1.0);
    shimmer(&mut out, 1.12, 420.0, 0.9, 0.07);
    tone(&mut out, 1.3, 330.0, 660.0, 0.8, 0.08, 1);
    echo(&mut out, 0.17, 0.32);
    out
}

fn third_form() -> Vec<f32> {
    let mut out = vec![0.0f32; sec(3.4)];
    charge(&mut out, &[0.5, 1.0, 1.5, 2.0, 3.0, 4.0], 0.0, 1.4, 0.15);
    boom(&mut out, 1.4, 50.0, 1.15, 0.9);
    noise(&mut out, 1.4, 0.35, 1.0, 5200.0, 400.0, 53);
    charge(&mut out, &[1.0, 1.25, 1.5, 2.0], 1.5, 0.7, 0.12);
    boom(&mut out, 2.2, 38.0, 1.3, 1.2);
    shimmer(&mut out, 2.2, 360.0, 1.1, 0.09);
    shimmer(&mut out, 2.35, 540.0, 0.9, 0.06);
    tone(&mut out, 2.2, 110.0, 880.0, 0.9, 0.12, 4);
    echo(&mut out, 0.23, 0.38);
    echo(&mut out, 0.41, 0.2);
    out
}

fn form_ready() -> Vec<f32> {
    let mut out = vec![0.0f32; sec(0.7)];
    for (i, freq) in [659.25f32, 880.0, 1318.5].iter().enumerate() {
        tone(&mut out, i as f32 * 0.07, *freq, *freq * 1.01, 0.3, 0.2, 1);
    }
    shimmer(&mut out, 0.2, 1320.0, 0.4, 0.05);
    echo(&mut out, 0.12, 0.3);
    out
}

pub fn render(kind: &str) -> Vec<f32> {
    match kind {
        "transform3" => third_form(),
        "formready" => form_ready(),
        _ => second_form(),
    }
}

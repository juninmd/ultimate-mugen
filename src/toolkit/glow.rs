use crate::gfx::*;

const LAYERS: f32 = 14.0;
const LAYER_GAIN: f32 = 0.1;
const EDGE_DIMMING: f32 = 0.4;
const SEGMENTS: u32 = 48;
const RING_FRACTIONS: [f32; 6] = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0];

fn layer_alpha(peak: f32, fraction: f32) -> f32 {
    peak * LAYER_GAIN * (1.0 - EDGE_DIMMING * fraction)
}

fn stacked_alpha(peak: f32, fraction: f32) -> f32 {
    let transmittance = |t: f32| {
        let u = 1.0 - layer_alpha(peak, t);
        (u * u.ln() - u) / (EDGE_DIMMING * LAYER_GAIN * peak)
    };
    1.0 - (LAYERS * (transmittance(1.0) - transmittance(fraction))).exp()
}

fn summed_alpha(peak: f32, fraction: f32) -> f32 {
    let span = 1.0 - fraction;
    LAYERS * LAYER_GAIN * peak * (span - 0.5 * EDGE_DIMMING * (1.0 - fraction * fraction))
}

pub fn falloff(peak: f32, fraction: f32, blend: Blend) -> f32 {
    if peak <= 0.0 {
        return 0.0;
    }
    let peak = peak.min(1.0 / LAYER_GAIN - 1e-3);
    match blend {
        Blend::Alpha => stacked_alpha(peak, fraction),
        Blend::Add | Blend::Sub => summed_alpha(peak, fraction),
    }
    .clamp(0.0, 1.0)
}

pub fn glow(x: f32, y: f32, r: f32, c: Color) {
    if c.a <= 0.0 || r <= 0.0 {
        return;
    }
    let blend = current_blend();
    let stops = RING_FRACTIONS.map(|fraction| {
        (
            fraction,
            Color::new(c.r, c.g, c.b, falloff(c.a, fraction, blend)),
        )
    });
    draw_radial_gradient(x, y, r, SEGMENTS, &stops);
}

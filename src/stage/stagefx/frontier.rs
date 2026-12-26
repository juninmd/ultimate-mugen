use super::*;

pub(super) fn osc(t: f32, period: f32, phase: f32) -> f32 {
    (t * std::f32::consts::TAU / period.max(0.05) + phase).sin()
}

impl StageReact {
    pub(super) fn draw_frontier_back(&self, cx: &Ctx, g: &Gfx) {
        let (vw, vh) = cx.view();
        let (s, t) = (cx.s, self.t);
        match self.kind {
            StageKind::GlacierLagoon => additive(g, || {
                for k in 0..4u32 {
                    let fk = k as f32;
                    let top = vh * (0.02 + fk * 0.03);
                    let height = vh * (0.30 + fk * 0.04);
                    let mut prev: Option<(Vec2, Vec2)> = None;
                    for j in 0..=18 {
                        let f = j as f32 / 18.0;
                        let x = f * vw;
                        let sway = osc(t, 6.0 + fk, f * 2.6 + fk * 1.7) * 12.0;
                        let col = if k % 2 == 0 {
                            hx(0x4affb0, 1.0)
                        } else {
                            hx(0x8a6cff, 1.0)
                        };
                        let a = (0.10 + 0.06 * osc(t, 3.2 + fk, f * 4.0)) * (1.0 - fk * 0.18);
                        let p0 = cx.v(x + sway, top);
                        let p1 = cx.v(
                            x - sway * 0.6 + 10.0,
                            top + height * (0.8 + 0.2 * osc(t, 5.0, f * 2.0 + fk)),
                        );
                        if let Some((q0, q1)) = prev {
                            qd(
                                [q0, q1, p1, p0],
                                [ca(col, a), ca(col, 0.0), ca(col, 0.0), ca(col, a)],
                            );
                        }
                        prev = Some((p0, p1));
                    }
                }
                let moon = cx.v(vw * 0.135, vh * 0.14);
                fan(
                    moon,
                    54.0 * s,
                    54.0 * s,
                    20,
                    hx(0xd8f0ff, 0.10 + 0.03 * osc(t, 7.0, 0.0)),
                    hx(0xd8f0ff, 0.0),
                );
            }),
            StageKind::SkyArchipelago => additive(g, || {
                let wind = cx.v(vw * 0.725, vh * 0.47);
                let ang = t * 1.6;
                for k in 0..4 {
                    let a = ang + k as f32 * std::f32::consts::FRAC_PI_2;
                    let tip = wind + vec2(a.cos() * 20.0 * s, a.sin() * 20.0 * s);
                    seg(wind, tip, 2.3 * s, hx(0xf2e4c0, 0.75), hx(0xfff4d8, 0.45));
                }
                for k in 0..3u32 {
                    let x = vw * (0.46 + k as f32 * 0.05) + osc(t, 5.0, k as f32) * 2.0;
                    let top = cx.v(x, vh * 0.46);
                    let bot = cx.v(x + 2.0, vh * (0.64 + k as f32 * 0.03));
                    seg(
                        top,
                        bot,
                        2.6 * s,
                        hx(0xe8f8ff, 0.28 + 0.10 * osc(t, 2.2, k as f32)),
                        hx(0xb8e8ff, 0.0),
                    );
                }
                for k in 0..3u32 {
                    let fk = k as f32;
                    let x = ((t * 60.0 + fk * 190.0) % (vw + 120.0)) - 60.0;
                    let y = vh * (0.16 + fk * 0.09) + osc(t, 4.0 + fk, fk) * 6.0;
                    fan(
                        cx.v(x, y),
                        96.0 * s,
                        22.0 * s,
                        14,
                        hx(0xffffff, 0.06),
                        hx(0xffffff, 0.0),
                    );
                }
            }),
            StageKind::AtlantisDepths => additive(g, || {
                for k in 0..6u32 {
                    let fk = k as f32;
                    let y = vh * (0.14 + fk * 0.10);
                    let ox = osc(t, 4.5 + fk * 0.4, fk * 1.3) * 28.0;
                    let p0 = cx.v(vw * 0.08 + k as f32 * vw * 0.16 + ox, y);
                    let p1 = cx.v(vw * 0.08 + k as f32 * vw * 0.16 + ox + vw * 0.18, y + 8.0);
                    seg(
                        p0,
                        p1,
                        5.0 * s,
                        hx(0x38d8d0, 0.05 + 0.03 * osc(t, 2.6, fk)),
                        hx(0x38d8d0, 0.0),
                    );
                }
                for k in 0..3u32 {
                    let x = vw * (0.22 + k as f32 * 0.28) + osc(t, 8.0, k as f32 * 2.0) * 14.0;
                    let col = hx(if k == 1 { 0x9cffe8 } else { 0x6ad8e8 }, 1.0);
                    let p0 = cx.v(x, 0.0);
                    let p1 = cx.v(x + 34.0, vh * 0.72);
                    qd(
                        [
                            p0 + vec2(-14.0 * s, 0.0),
                            p0 + vec2(14.0 * s, 0.0),
                            p1 + vec2(36.0 * s, 0.0),
                            p1 + vec2(-36.0 * s, 0.0),
                        ],
                        [ca(col, 0.055), ca(col, 0.055), ca(col, 0.0), ca(col, 0.0)],
                    );
                }
            }),
            StageKind::SteampunkFoundry => {
                for (cx0, cy0, r, dir) in [
                    (0.10f32, 0.52f32, 0.075f32, 1.0f32),
                    (0.90, 0.48, 0.085, -1.0),
                ] {
                    let c = cx.v(vw * cx0, vh * cy0);
                    let radius = vw * r * s;
                    let ang = t * 0.35 * dir;
                    let col = hx(0x2a201c, 1.0);
                    additive(g, || {
                        fan(
                            c,
                            radius * 1.15,
                            radius * 1.15,
                            18,
                            hx(0xff8a2a, 0.05 + 0.03 * osc(t, 2.4, cx0 * 9.0)),
                            hx(0xff8a2a, 0.0),
                        );
                    });
                    for k in 0..6 {
                        let a = ang + k as f32 / 6.0 * std::f32::consts::TAU;
                        let tip = c + vec2(a.cos() * radius, a.sin() * radius);
                        seg(c, tip, 5.0 * s, col, hx(0x4a3a30, 0.85));
                    }
                    crate::poly::circle(c, radius * 0.2, hx(0xb8783a, 0.85));
                }
                additive(g, || {
                    for k in 0..2u32 {
                        let x = vw * (0.22 + k as f32 * 0.56);
                        let a = 0.12 * self.flick(600 + k);
                        fan(
                            cx.v(x, vh * 0.78),
                            76.0 * s,
                            26.0 * s,
                            14,
                            hx(0xff7a2a, a),
                            hx(0xff7a2a, 0.0),
                        );
                    }
                });
            }
            StageKind::HauntedHollow => additive(g, || {
                let moon = cx.v(vw * 0.75, vh * 0.24);
                fan(
                    moon,
                    92.0 * s,
                    92.0 * s,
                    22,
                    hx(0xd8ccff, 0.10 + 0.03 * osc(t, 8.0, 0.0)),
                    hx(0xd8ccff, 0.0),
                );
                for k in 0..3u32 {
                    let fk = k as f32;
                    let x = ((t * (10.0 + fk * 4.0) + fk * 170.0) % (vw + 200.0)) - 100.0;
                    let y = vh * (0.44 + fk * 0.11) + osc(t, 5.0 + fk, fk * 2.0) * 8.0;
                    fan(
                        cx.v(x, y),
                        96.0 * s,
                        18.0 * s,
                        14,
                        hx(0x8a78c8, 0.08),
                        hx(0x8a78c8, 0.0),
                    );
                }
                let p = cx.v(vw * 0.075, vh * 0.77);
                fan(
                    p,
                    26.0 * s,
                    20.0 * s,
                    12,
                    hx(0xff8a2a, 0.20 * self.flick(710)),
                    hx(0xff8a2a, 0.0),
                );
                let q = cx.v(vw * 0.925, vh * 0.78);
                fan(
                    q,
                    26.0 * s,
                    20.0 * s,
                    12,
                    hx(0xff8a2a, 0.20 * self.flick(711)),
                    hx(0xff8a2a, 0.0),
                );
            }),
            StageKind::OrbitalStation => additive(g, || {
                for k in 0..26u32 {
                    let x = hash(k, 81) * vw;
                    let y = hash(k, 82) * vh * 0.62;
                    let tw = 0.35 + 0.65 * osc(t, 1.6 + hash(k, 83) * 2.8, k as f32).abs();
                    fan(
                        cx.v(x, y),
                        (1.6 + hash(k, 84) * 1.8) * s,
                        (1.6 + hash(k, 84) * 1.8) * s,
                        6,
                        hx(0xe8f4ff, 0.55 * tw),
                        hx(0xe8f4ff, 0.0),
                    );
                }
                let earth = cx.v(vw * 0.66, vh * 0.62);
                fan(
                    earth,
                    150.0 * s,
                    66.0 * s,
                    18,
                    hx(0x3a8ae0, 0.08),
                    hx(0x3a8ae0, 0.0),
                );
                for k in 0..2u32 {
                    let fk = k as f32;
                    let x = vw * (0.35 + fk * 0.4);
                    let top = cx.v(x, vh * 0.54);
                    let bot = cx.v(x, vh * 0.72);
                    seg(
                        top,
                        bot,
                        12.0 * s,
                        hx(0x50d8ff, 0.05 + 0.04 * osc(t, 2.0, fk)),
                        hx(0x3ce8ff, 0.0),
                    );
                }
            }),
            _ => {}
        }
    }
}

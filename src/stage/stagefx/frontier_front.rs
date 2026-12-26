use super::frontier::osc;
use super::*;

impl StageReact {
    pub(super) fn draw_frontier_front(&self, cx: &Ctx, g: &Gfx) {
        let (vw, vh) = cx.view();
        let (s, t) = (cx.s, self.t);
        match self.kind {
            StageKind::GlacierLagoon => {
                for k in 0..10u32 {
                    let fk = k as f32;
                    let x = ((hash(k, 91) * vw + t * (6.0 + fk)) % vw)
                        + osc(t, 3.0 + fk * 0.2, fk) * 6.0;
                    let y = (hash(k, 92) * vh + t * (28.0 + fk * 4.0)) % vh;
                    let p = cx.v(x, y);
                    seg(
                        p,
                        p + vec2(-4.0 * s, -8.0 * s),
                        1.0 * s,
                        hx(0xe8f8ff, 0.5),
                        hx(0xe8f8ff, 0.0),
                    );
                }
                additive(g, || {
                    let p = cx.v(vw * 0.5, vh * 0.84);
                    fan(
                        p,
                        140.0 * s,
                        22.0 * s,
                        16,
                        hx(0x4affb0, 0.05 + 0.03 * osc(t, 4.0, 0.0)),
                        hx(0x4affb0, 0.0),
                    );
                });
            }
            StageKind::SkyArchipelago => {
                for k in 0..7u32 {
                    let fk = k as f32;
                    let x = ((t * (14.0 + fk * 3.0) + hash(k, 101) * vw) % (vw + 40.0)) - 20.0;
                    let y = vh * (0.18 + hash(k, 102) * 0.34) + osc(t, 4.0 + fk * 0.3, fk) * 8.0;
                    let flap = osc(t, 0.45 + fk * 0.04, fk) * 3.0;
                    let p = cx.v(x, y);
                    seg(
                        p + vec2(-4.0 * s, -flap * s),
                        p,
                        0.9 * s,
                        hx(0x283444, 0.7),
                        hx(0x283444, 0.7),
                    );
                    seg(
                        p,
                        p + vec2(4.0 * s, -flap * s),
                        0.9 * s,
                        hx(0x283444, 0.7),
                        hx(0x283444, 0.7),
                    );
                }
            }
            StageKind::AtlantisDepths => {
                for k in 0..16u32 {
                    let fk = k as f32;
                    let x = hash(k, 111) * vw + osc(t, 4.0 + fk * 0.3, fk) * 8.0;
                    let y = (hash(k, 112) * vh - t * (10.0 + fk * 1.4)).rem_euclid(vh);
                    let p = cx.v(x, y);
                    crate::poly::circle(p, (1.2 + hash(k, 113) * 2.0) * s, hx(0x9cffe8, 0.22));
                }
                for k in 0..3u32 {
                    let fk = k as f32;
                    let cx0 = ((t * (18.0 + fk * 7.0) + fk * 130.0) % (vw + 80.0)) - 40.0;
                    let cy0 = vh * (0.42 + fk * 0.1) + osc(t, 3.0, fk) * 6.0;
                    let col = [0xffb07a, 0x9cffe8, 0xff8a9a][k as usize];
                    for j in 0..5u32 {
                        let p = cx.v(
                            cx0 - j as f32 * 5.0 + osc(t, 2.0, fk + j as f32) * 2.0,
                            cy0 + (j as f32 - 2.0) * 1.5,
                        );
                        crate::poly::circle(p, 1.6 * s, hx(col, 0.55));
                    }
                }
            }
            StageKind::SteampunkFoundry => {
                for k in 0..8u32 {
                    let fk = k as f32;
                    let base_x = if k % 2 == 0 { vw * 0.18 } else { vw * 0.82 };
                    let phase = (t * 0.22 + hash(k, 121)).rem_euclid(1.0);
                    let p = cx.v(
                        base_x + osc(phase * 2.0, 1.0, fk) * 10.0,
                        vh * (0.84 - phase * 0.42),
                    );
                    let r = (7.0 + phase * 14.0) * s;
                    fan(
                        p,
                        r,
                        r * 0.85,
                        12,
                        hx(0xc8b8b0, 0.16 * (1.0 - phase)),
                        hx(0xc8b8b0, 0.0),
                    );
                }
                for k in 0..14u32 {
                    let fk = k as f32;
                    let x = (hash(k, 131) * vw + t * (8.0 + fk)) % vw;
                    let y = vh
                        * (0.88 - ((t * (0.12 + hash(k, 132) * 0.1) + hash(k, 133)) % 1.0) * 0.62);
                    let p = cx.v(x, y);
                    crate::poly::circle(p, (0.9 + hash(k, 134) * 1.0) * s, hx(0xffb050, 0.75));
                }
            }
            StageKind::HauntedHollow => {
                for k in 0..6u32 {
                    let fk = k as f32;
                    let x = ((t * (12.0 + fk * 3.0) + hash(k, 141) * vw) % (vw + 60.0)) - 30.0;
                    let y = vh * (0.3 + hash(k, 142) * 0.42) + osc(t, 3.5 + fk * 0.4, fk) * 10.0;
                    let p = cx.v(x, y);
                    let a = 0.55 + 0.45 * osc(t, 1.4 + fk * 0.2, fk);
                    crate::poly::circle(p, 1.4 * s, hx(0x9cff70, 0.75 * a));
                    let q = cx.v(x - 4.0 + osc(t, 3.0, fk) * 2.0, y - 3.0);
                    crate::poly::circle(q, 0.8 * s, hx(0xd8ffb0, 0.45 * a));
                }
                for k in 0..9u32 {
                    let fk = k as f32;
                    let x = ((t * (20.0 + fk * 4.0) + hash(k, 151) * vw) % (vw + 80.0)) - 40.0;
                    let y = vh * (0.16 + hash(k, 152) * 0.26) + osc(t, 5.0, fk) * 7.0;
                    let flap = osc(t, 0.32 + fk * 0.02, fk) * 4.0;
                    let p = cx.v(x, y);
                    seg(
                        p + vec2(-3.0 * s, -flap * s),
                        p,
                        1.0 * s,
                        hx(0x0e0a1c, 0.7),
                        hx(0x0e0a1c, 0.7),
                    );
                    seg(
                        p,
                        p + vec2(3.0 * s, -flap * s),
                        1.0 * s,
                        hx(0x0e0a1c, 0.7),
                        hx(0x0e0a1c, 0.7),
                    );
                }
            }
            StageKind::OrbitalStation => {
                for k in 0..3u32 {
                    let fk = k as f32;
                    let x = ((t * (54.0 + fk * 20.0) + fk * 150.0) % (vw + 100.0)) - 50.0;
                    let y = vh * (0.24 + fk * 0.12) + osc(t, 5.0, fk) * 5.0;
                    let head = cx.v(x, y);
                    seg(
                        head,
                        head - vec2(18.0 * s, 1.5 * s),
                        1.8 * s,
                        hx(0xffffff, 0.8),
                        hx(0x50d8ff, 0.0),
                    );
                    crate::poly::circle(head, 1.5 * s, hx(0xffb84a, 0.85));
                }
                additive(g, || {
                    let p = cx.v(vw * 0.5, vh * 0.82);
                    let pulse = 0.55 + 0.45 * osc(t, 2.0, 0.0);
                    fan(
                        p,
                        180.0 * s,
                        16.0 * s,
                        16,
                        hx(0x3ce8ff, 0.07 * pulse),
                        hx(0x3ce8ff, 0.0),
                    );
                });
            }
            _ => {}
        }
    }
}

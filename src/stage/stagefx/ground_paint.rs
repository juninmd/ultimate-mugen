use super::*;

impl StageReact {
    pub(super) fn ground_planks(
        &self,
        cx: &Ctx,
        g: &Gfx,
        col: Color,
        a: f32,
        spacing: f32,
        rows: f32,
    ) {
        let (s, t, cam) = (cx.s, self.t, cx.cam());
        additive(g, || {
            for r in 0..3 {
                let y = 4.0 + r as f32 * rows;
                let x0 = cx.w(cam - 220.0, y);
                let x1 = cx.w(cam + 220.0, y);
                seg(
                    x0,
                    x1,
                    1.1 * s,
                    ca(col, a * (1.0 - r as f32 * 0.25)),
                    ca(col, 0.0),
                );
            }
            let k = ((t * 3.0) as i32).rem_euclid(6);
            let x = cam - 220.0 + k as f32 * 70.0 + ((t * 2.1).sin() * 0.5 + 0.5) * 12.0;
            seg(
                cx.w(x, 2.0),
                cx.w(x + 26.0, 24.0),
                2.0 * s,
                ca(col, 0.06),
                ca(col, 0.0),
            );
            let _ = spacing;
        });
    }

    pub(super) fn ground_wet(
        &self,
        cx: &Ctx,
        g: &Gfx,
        sheen: Color,
        reflect: Color,
        accent: Color,
    ) {
        let (s, t, cam) = (cx.s, self.t, cx.cam());
        let dark = hx(0x05060e, 1.0);
        for k in 0..5u32 {
            let x = cam - 240.0 + hash(k, 21) * 480.0;
            let y = 6.0 + hash(k, 22) * 20.0;
            let p = cx.w(x, y);
            let rx = (26.0 + hash(k, 23) * 46.0) * s;
            fan(p, rx, rx * 0.22, 12, ca(dark, 0.28), ca(dark, 0.0));
            additive(g, || {
                let shimmer = 0.45 + 0.55 * (t * 2.2 + k as f32 * 1.9).sin();
                fan(
                    p,
                    rx * 0.85,
                    rx * 0.17,
                    12,
                    ca(reflect, 0.16 * shimmer),
                    ca(reflect, 0.0),
                );
                fan(
                    p + vec2(rx * 0.2, -1.5 * s),
                    rx * 0.4,
                    rx * 0.07,
                    10,
                    ca(sheen, 0.16 * shimmer),
                    ca(sheen, 0.0),
                );
            });
        }
        additive(g, || {
            for k in 0..4u32 {
                let x = cam - 180.0 + k as f32 * 120.0 + (t * 0.8 + k as f32).sin() * 8.0;
                let y = 3.0 + k as f32 * 9.0;
                let col = if k % 2 == 0 { sheen } else { reflect };
                let a = 0.10 + 0.07 * (t * 2.4 + k as f32).sin();
                seg(
                    cx.w(x, y),
                    cx.w(x + 70.0, y + 1.0),
                    (2.0 + k as f32 * 0.5) * s,
                    ca(col, a),
                    ca(col, 0.0),
                );
            }
            let pulse = 0.6 + 0.4 * (t * 2.0).sin();
            seg(
                cx.w(cam - 260.0, 30.0),
                cx.w(cam + 260.0, 30.0),
                1.6 * s,
                ca(accent, 0.14 * pulse),
                ca(accent, 0.0),
            );
        });
    }

    pub(super) fn ground_water(&self, cx: &Ctx, g: &Gfx, sheen: Color, accent: Color, rings: u32) {
        let (s, t, cam) = (cx.s, self.t, cx.cam());
        additive(g, || {
            for k in 0..rings {
                let fk = k as f32;
                let phase = (t * 0.5 + fk * 0.27).rem_euclid(1.0);
                let x = cam - 230.0 + hash(k, 31) * 460.0;
                let y = 4.0 + hash(k, 32) * 26.0;
                let p = cx.w(x, y);
                let rx = (5.0 + phase * 34.0) * s;
                ring_e(
                    p,
                    rx,
                    rx * 0.22,
                    1.2 * s,
                    ca(
                        if k % 2 == 0 { sheen } else { accent },
                        (1.0 - phase) * 0.22,
                    ),
                );
                fan(
                    p,
                    rx * 1.3,
                    rx * 0.3,
                    12,
                    ca(sheen, (1.0 - phase) * 0.05),
                    ca(sheen, 0.0),
                );
            }
            let drift = (t * 9.0) % 80.0;
            seg(
                cx.w(cam - 220.0 + drift, 14.0),
                cx.w(cam - 90.0 + drift, 15.0),
                1.5 * s,
                ca(sheen, 0.10),
                ca(sheen, 0.0),
            );
        });
    }

    pub(super) fn ground_sand(&self, cx: &Ctx, g: &Gfx, sheen: Color, accent: Color) {
        let (s, t, cam) = (cx.s, self.t, cx.cam());
        additive(g, || {
            for r in 0..3 {
                let y = 5.0 + r as f32 * 9.0;
                let mut prev = cx.w(cam - 230.0, y);
                for k in 1..=12 {
                    let x = cam - 230.0 + k as f32 * 38.3;
                    let wy = y + (x * 0.06 + t * 1.4 + r as f32).sin() * 2.2;
                    let next = cx.w(x, wy);
                    let a = 0.12 * (1.0 - r as f32 * 0.2);
                    seg(
                        prev,
                        next,
                        1.4 * s,
                        ca(if (k + r) % 3 == 0 { accent } else { sheen }, a),
                        ca(sheen, 0.0),
                    );
                    prev = next;
                }
            }
            for k in 0..4u32 {
                let x = ((t * (16.0 + k as f32 * 5.0) + k as f32 * 140.0) % 520.0) + cam - 260.0;
                let y = 8.0 + k as f32 * 6.0;
                let p = cx.w(x, y);
                fan(p, 38.0 * s, 7.0 * s, 10, ca(accent, 0.09), ca(accent, 0.0));
            }
        });
    }

    pub(super) fn ground_stone(&self, cx: &Ctx, g: &Gfx, sheen: Color, accent: Color) {
        let (s, t, cam) = (cx.s, self.t, cx.cam());
        let dark = hx(0x0a0c14, 1.0);
        for r in 0..3 {
            let y = 6.0 + r as f32 * 11.0;
            let start = (cam - 230.0) - (cam - 230.0).rem_euclid(44.0);
            for k in 0..11 {
                let x = start + k as f32 * 44.0;
                let p0 = cx.w(x, y);
                let p1 = cx.w(x + 40.0, y);
                seg(p0, p1, 1.2 * s, ca(dark, 0.26), ca(dark, 0.10));
            }
        }
        additive(g, || {
            let p = cx.w(cam - 180.0 + ((t * 8.0) % 360.0), 12.0);
            fan(p, 54.0 * s, 9.0 * s, 12, ca(sheen, 0.11), ca(sheen, 0.0));
            fan(
                p + vec2(60.0 * s, 8.0 * s),
                30.0 * s,
                5.0 * s,
                10,
                ca(accent, 0.08),
                ca(accent, 0.0),
            );
        });
    }

    pub(super) fn ground_lava(&self, cx: &Ctx, g: &Gfx, accent: Color) {
        let (s, t, cam) = (cx.s, self.t, cx.cam());
        additive(g, || {
            for k in 0..6u32 {
                let x = cam - 200.0 + k as f32 * 70.0 + hash(k, 41) * 22.0;
                let y = 5.0 + hash(k, 42) * 18.0;
                let len = 26.0 + hash(k, 43) * 34.0;
                let glow = 0.45 + 0.55 * (t * (1.8 + hash(k, 44)) + k as f32).sin().abs();
                let a = 0.30 * glow;
                seg(
                    cx.w(x, y),
                    cx.w(x + len, y + 2.0),
                    2.6 * s,
                    ca(accent, a * 0.55),
                    ca(accent, 0.0),
                );
                seg(
                    cx.w(x + 4.0, y),
                    cx.w(x + len * 0.7, y + 1.0),
                    1.0 * s,
                    ca(hx(0xfff0a0, 1.0), a),
                    ca(accent, 0.0),
                );
            }
        });
    }
}

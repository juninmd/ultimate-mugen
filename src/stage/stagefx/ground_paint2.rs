use super::*;

impl StageReact {
    pub(super) fn ground_cobble(&self, cx: &Ctx, g: &Gfx, sheen: Color, accent: Color) {
        let (s, t, cam) = (cx.s, self.t, cx.cam());
        let dark = hx(0x080812, 1.0);
        for k in 0..12u32 {
            let x = cam - 220.0 + (k as f32 * 37.0) + hash(k, 51) * 16.0;
            let y = 5.0 + (k % 3) as f32 * 9.0 + hash(k, 52) * 4.0;
            let p = cx.w(x, y);
            fan(
                p,
                (9.0 + hash(k, 53) * 8.0) * s,
                3.2 * s,
                8,
                ca(dark, 0.20),
                ca(dark, 0.0),
            );
        }
        additive(g, || {
            for k in 0..3u32 {
                let x = cam - 170.0 + k as f32 * 120.0 + (t * 1.1 + k as f32).sin() * 10.0;
                let y = 8.0 + k as f32 * 7.0;
                let col = if k == 1 { accent } else { sheen };
                let a = 0.12 + 0.06 * (t * 2.0 + k as f32).sin();
                fan(cx.w(x, y), 36.0 * s, 6.0 * s, 10, ca(col, a), ca(col, 0.0));
            }
        });
    }

    pub(super) fn ground_marble(
        &self,
        cx: &Ctx,
        g: &Gfx,
        sheen: Color,
        reflect: Color,
        accent: Color,
    ) {
        let (s, t, cam) = (cx.s, self.t, cx.cam());
        additive(g, || {
            let sweep = ((t * 18.0) % 520.0) + cam - 260.0;
            seg(
                cx.w(sweep - 70.0, 3.0),
                cx.w(sweep + 50.0, 30.0),
                2.2 * s,
                ca(sheen, 0.0),
                ca(sheen, 0.16),
            );
            seg(
                cx.w(sweep + 20.0, 6.0),
                cx.w(sweep + 140.0, 28.0),
                4.0 * s,
                ca(reflect, 0.07),
                ca(reflect, 0.0),
            );
            let wave = (t * 0.9).sin() * 10.0;
            seg(
                cx.w(cam - 240.0, 18.0 + wave * 0.2),
                cx.w(cam + 240.0, 19.0 - wave * 0.2),
                1.4 * s,
                ca(accent, 0.10),
                ca(accent, 0.0),
            );
        });
    }

    pub(super) fn ground_ice(&self, cx: &Ctx, g: &Gfx, sheen: Color, reflect: Color) {
        let (s, t, cam) = (cx.s, self.t, cx.cam());
        additive(g, || {
            for k in 0..5u32 {
                let x = cam - 220.0 + k as f32 * 104.0;
                let y = 4.0 + k as f32 * 5.0;
                let tw = 0.4 + 0.6 * (t * 1.8 + k as f32 * 1.4).sin().abs();
                seg(
                    cx.w(x, y),
                    cx.w(x + 46.0, y + 2.0),
                    1.6 * s,
                    ca(sheen, 0.14 * tw),
                    ca(sheen, 0.0),
                );
                seg(
                    cx.w(x + 18.0, y + 12.0),
                    cx.w(x + 40.0, y + 16.0),
                    1.2 * s,
                    ca(reflect, 0.12 * tw),
                    ca(reflect, 0.0),
                );
            }
            let glide = ((t * 12.0) % 560.0) + cam - 280.0;
            fan(
                cx.w(glide, 16.0),
                70.0 * s,
                8.0 * s,
                12,
                ca(sheen, 0.10),
                ca(sheen, 0.0),
            );
        });
    }

    pub(super) fn ground_mosaic(&self, cx: &Ctx, g: &Gfx, sheen: Color, accent: Color) {
        let (s, t, cam) = (cx.s, self.t, cx.cam());
        additive(g, || {
            for k in 0..7u32 {
                let x = cam - 220.0 + k as f32 * 72.0 + ((k as f32 * 1.3).sin() * 16.0);
                let y = 6.0 + (k % 3) as f32 * 9.0;
                let col = match k % 3 {
                    0 => sheen,
                    1 => accent,
                    _ => hx(0xff8a9a, 1.0),
                };
                let a = 0.08 + 0.07 * (t * 1.6 + k as f32).sin().abs();
                let p = cx.w(x, y);
                qd(
                    [
                        p + vec2(-12.0 * s, 0.0),
                        p + vec2(12.0 * s, 0.0),
                        p + vec2(18.0 * s, 5.0 * s),
                        p + vec2(-18.0 * s, 5.0 * s),
                    ],
                    [ca(col, a), ca(col, a), ca(col, 0.0), ca(col, 0.0)],
                );
            }
        });
    }

    pub(super) fn ground_metal(&self, cx: &Ctx, g: &Gfx, sheen: Color, accent: Color) {
        let (s, t, cam) = (cx.s, self.t, cx.cam());
        let dark = hx(0x04070e, 1.0);
        for r in 0..3 {
            let y = 5.0 + r as f32 * 10.0;
            let p0 = cx.w(cam - 230.0, y);
            let p1 = cx.w(cam + 230.0, y);
            seg(p0, p1, 1.3 * s, ca(dark, 0.30), ca(dark, 0.08));
        }
        additive(g, || {
            let pulse = 0.55 + 0.45 * (t * 3.0).sin();
            for k in 0..3u32 {
                let x = cam - 180.0 + k as f32 * 180.0;
                let y = 11.0 + k as f32 * 2.0;
                seg(
                    cx.w(x, y),
                    cx.w(x + 80.0, y),
                    2.4 * s,
                    ca(sheen, 0.16 * pulse),
                    ca(sheen, 0.0),
                );
                seg(
                    cx.w(x + 20.0, y + 8.0),
                    cx.w(x + 90.0, y + 8.0),
                    1.2 * s,
                    ca(accent, 0.12),
                    ca(accent, 0.0),
                );
            }
        });
    }
}

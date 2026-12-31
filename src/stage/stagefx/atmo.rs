use super::*;

struct AtmoSpec {
    light: u32,
    shade: u32,
    speed: f32,
    rays: u32,
}

fn atmo_for(id: &str, kind: StageKind) -> AtmoSpec {
    let s = |light, shade, speed, rays| AtmoSpec {
        light,
        shade,
        speed,
        rays,
    };
    match id {
        "dojo" => s(0xffc080, 0x2a1430, 3.0, 2),
        "neon" => s(0x50d8ff, 0x0c0a24, 4.2, 0),
        "bamboo" => s(0xa0fff0, 0x0c1a18, 2.2, 2),
        "plains" => s(0xffe8b0, 0x3a2a1a, 4.8, 1),
        "spirit" => s(0x70fff0, 0x061420, 2.4, 2),
        "volcano" => s(0xff8030, 0x1a0808, 3.2, 1),
        "brazil" => s(0xffd890, 0x2a1830, 3.4, 1),
        "great_wall" => s(0xffe8c0, 0x1c1c28, 3.6, 2),
        "petra" => s(0xffc090, 0x2a1810, 3.0, 2),
        "christ_redeemer" => s(0xffd0a0, 0x141028, 3.8, 1),
        "texas" => s(0xffc088, 0x281810, 4.2, 1),
        "chichen_itza" => s(0xc8b8ff, 0x0c1020, 2.6, 1),
        "colosseum" => s(0xffd8a0, 0x28180c, 3.4, 2),
        "taj_mahal" => s(0xfff4e8, 0x1a2030, 2.8, 1),
        "pyramids_giza" => s(0xffc870, 0x2a1c10, 3.6, 1),
        "hanging_gardens" => s(0xb8fff0, 0x0c2024, 2.6, 2),
        "temple_artemis" => s(0xb8e8ff, 0x081018, 2.4, 2),
        "statue_zeus" => s(0xffd080, 0x241408, 2.8, 2),
        "mausoleum_halicarnassus" => s(0xffe8c8, 0x201c1c, 3.0, 2),
        "colossus_rhodes" => s(0x90e0ff, 0x08121e, 4.0, 1),
        "lighthouse_alexandria" => s(0xa8d0ff, 0x040814, 3.4, 1),
        "paris" => s(0xffc890, 0x2a1a3c, 3.2, 1),
        "glacier_lagoon" => s(0x6affd0, 0x040a18, 2.2, 0),
        "sky_archipelago" => s(0xfff8e0, 0x2a4a68, 4.0, 1),
        "atlantis_depths" => s(0x50f0e0, 0x020814, 1.8, 2),
        "steampunk_foundry" => s(0xffa050, 0x0c0808, 3.0, 0),
        "haunted_hollow" => s(0xb090ff, 0x080410, 2.4, 1),
        "orbital_station" => s(0x70e8ff, 0x02040c, 2.0, 2),
        "junkyard" => s(0xffc478, 0x2a1820, 3.6, 1),
        "street_bar" => s(0xffcc80, 0x1e1430, 3.0, 0),
        "street_restaurant" => s(0xffd088, 0x0c1028, 2.4, 0),
        "barbershop" => s(0xffc88a, 0x281834, 3.2, 1),
        "football_pitch" => s(0xd8f0ff, 0x0a1830, 3.8, 2),
        _ => match kind {
            StageKind::Dojo => s(0xffc080, 0x2a1430, 3.0, 2),
            StageKind::Neon => s(0x50d8ff, 0x0c0a24, 4.2, 0),
            StageKind::Bamboo => s(0xa0fff0, 0x0c1a18, 2.2, 2),
            StageKind::Plains => s(0xffe8b0, 0x3a2a1a, 4.8, 1),
            StageKind::Spirit => s(0x70fff0, 0x061420, 2.4, 2),
            StageKind::Volcano => s(0xff8030, 0x1a0808, 3.2, 1),
            StageKind::GlacierLagoon => s(0x6affd0, 0x040a18, 2.2, 0),
            StageKind::SkyArchipelago => s(0xfff8e0, 0x2a4a68, 4.0, 1),
            StageKind::AtlantisDepths => s(0x50f0e0, 0x020814, 1.8, 2),
            StageKind::SteampunkFoundry => s(0xffa050, 0x0c0808, 3.0, 0),
            StageKind::HauntedHollow => s(0xb090ff, 0x080410, 2.4, 1),
            StageKind::OrbitalStation => s(0x70e8ff, 0x02040c, 2.0, 2),
            _ => s(0xffe0b0, 0x1c2028, 3.0, 1),
        },
    }
}

impl StageReact {
    pub(super) fn draw_atmo(&self, cx: &Ctx, g: &Gfx, front: bool) {
        let spec = atmo_for(self.stage_id, self.kind);
        let (vw, vh) = cx.view();
        let (s, t) = (cx.s, self.t);
        let light = hx(spec.light, 1.0);
        let shade = hx(spec.shade, 1.0);
        let track = |layer: u32| {
            let span = vw + 420.0;
            let x = ((t * spec.speed * (0.7 + layer as f32 * 0.35) + layer as f32 * 190.0) % span)
                - 210.0;
            let y = vh * (0.2 + (layer % 3) as f32 * 0.13) + (t * 0.4 + layer as f32).sin() * 8.0;
            (x, y)
        };
        if !front {
            for k in 0..3u32 {
                let (x, y) = track(k);
                let p = cx.v(x, y);
                fan(p, 190.0 * s, 46.0 * s, 16, ca(shade, 0.055), ca(shade, 0.0));
                let (x2, y2) = track(k + 10);
                let q = cx.v(x2, y2);
                fan(q, 130.0 * s, 34.0 * s, 14, ca(light, 0.035), ca(light, 0.0));
            }
            additive(g, || {
                for k in 0..spec.rays {
                    let fk = k as f32;
                    let drift = (t * 0.25 + fk * 1.7).sin() * 30.0;
                    let ox = vw * (0.18 + fk * 0.29) + drift;
                    let w = vw * 0.06;
                    let slant = 70.0 + fk * 25.0;
                    let p = |x: f32, y: f32| cx.v(x, y);
                    qd(
                        [
                            p(ox - w, 0.0),
                            p(ox + w, 0.0),
                            p(ox + w + slant, vh * 0.7),
                            p(ox - w + slant, vh * 0.7),
                        ],
                        [
                            ca(light, 0.05),
                            ca(light, 0.05),
                            ca(light, 0.0),
                            ca(light, 0.0),
                        ],
                    );
                }
            });
        } else {
            additive(g, || {
                for k in 0..2u32 {
                    let (x, _y) = track(k + 20);
                    let p = cx.v(x, vh * (0.86 + k as f32 * 0.07));
                    fan(p, 160.0 * s, 14.0 * s, 12, ca(light, 0.045), ca(light, 0.0));
                }
                if self.flicker > 0.35 {
                    let a = (self.flicker - 0.35) * 0.12;
                    fan(
                        cx.v(vw * 0.5, vh * 0.92),
                        vw * 0.6 * s,
                        26.0 * s,
                        16,
                        ca(light, a),
                        ca(light, 0.0),
                    );
                }
            });
        }
    }
}

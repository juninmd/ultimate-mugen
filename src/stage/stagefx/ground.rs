use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pattern {
    Wood,
    WetMetal,
    Pond,
    Sand,
    Stone,
    Lava,
    Cobble,
    Marble,
    Water,
    Ice,
    Mosaic,
    Metal,
    Plaza,
}

struct GroundSpec {
    pattern: Pattern,
    sheen: u32,
    reflect: u32,
    shadow: f32,
    accent: u32,
}

fn spec_for(id: &str, kind: StageKind) -> GroundSpec {
    let s = |pattern, sheen, reflect, shadow, accent| GroundSpec {
        pattern,
        sheen,
        reflect,
        shadow,
        accent,
    };
    match id {
        "dojo" => s(Pattern::Wood, 0xffb060, 0xff8a48, 0.70, 0xffd090),
        "neon" => s(Pattern::WetMetal, 0xff40d0, 0x30e8ff, 0.85, 0xff60d8),
        "bamboo" => s(Pattern::Pond, 0x9cffd0, 0x70e8d0, 0.75, 0xc8ffe8),
        "plains" => s(Pattern::Sand, 0xffe0a0, 0xffc880, 0.55, 0xfff0c0),
        "spirit" => s(Pattern::Stone, 0x60fff0, 0x40d8d0, 0.75, 0x8afff4),
        "volcano" => s(Pattern::Lava, 0xff7a20, 0xff5a10, 0.90, 0xffd060),
        "brazil" => s(Pattern::Cobble, 0xffc060, 0xffa040, 0.65, 0xffe090),
        "great_wall" => s(Pattern::Stone, 0xd8e4f0, 0xb8c8e0, 0.70, 0xfff0d0),
        "petra" => s(Pattern::Sand, 0xffb878, 0xff9a56, 0.75, 0xffd8a0),
        "christ_redeemer" => s(Pattern::Marble, 0xffd090, 0xff7090, 0.60, 0xffe0b0),
        "texas" => s(Pattern::Sand, 0xffc078, 0xd88a48, 0.60, 0xffd890),
        "chichen_itza" => s(Pattern::Stone, 0xc8b8ff, 0x8a6cff, 0.70, 0xf0e0ff),
        "colosseum" => s(Pattern::Sand, 0xffc878, 0xff9a48, 0.75, 0xffe0a0),
        "taj_mahal" => s(Pattern::Water, 0xffffff, 0xd8e8ff, 0.80, 0xfff4e0),
        "pyramids_giza" => s(Pattern::Sand, 0xffb050, 0xff8a2a, 0.70, 0xffd880),
        "hanging_gardens" => s(Pattern::Water, 0xa0f0ff, 0x60d8e8, 0.70, 0xe0fff0),
        "temple_artemis" => s(Pattern::Marble, 0xb8d8e8, 0x8ab8d8, 0.70, 0xffd080),
        "statue_zeus" => s(Pattern::Mosaic, 0xffc860, 0xff9030, 0.65, 0xffe098),
        "mausoleum_halicarnassus" => s(Pattern::Marble, 0xffe8c8, 0xffd0a0, 0.55, 0xffffff),
        "colossus_rhodes" => s(Pattern::WetMetal, 0x88d8f0, 0x50a8d8, 0.85, 0xffc070),
        "lighthouse_alexandria" => s(Pattern::WetMetal, 0x88b8e8, 0xffd070, 0.85, 0xffe8a0),
        "paris" => s(Pattern::Cobble, 0xffb868, 0xff8a90, 0.65, 0xffe0a8),
        "airport3d" => s(Pattern::Metal, 0xffb060, 0xff8060, 0.65, 0xffd890),
        "glacier_lagoon" => s(Pattern::Ice, 0x70f0e0, 0x8a6cff, 0.80, 0xc8fff8),
        "sky_archipelago" => s(Pattern::Plaza, 0xfff0c8, 0x8fd0ff, 0.55, 0xffb8d0),
        "atlantis_depths" => s(Pattern::Mosaic, 0x38d8d0, 0x9cffe8, 0.65, 0xffd88a),
        "steampunk_foundry" => s(Pattern::Metal, 0xff8a2a, 0x3fb8a8, 0.85, 0xffc060),
        "haunted_hollow" => s(Pattern::Cobble, 0x9c8ce0, 0xff8a2a, 0.80, 0x8cff5a),
        "orbital_station" => s(Pattern::Metal, 0x3ce8ff, 0x8ad8ff, 0.65, 0xffb84a),
        "junkyard" => s(Pattern::Sand, 0xffb868, 0xd87c42, 0.72, 0xffd088),
        "street_bar" => s(Pattern::Cobble, 0xffc472, 0xff9452, 0.68, 0xffe29c),
        "street_restaurant" => s(Pattern::Cobble, 0xffc878, 0xffa058, 0.74, 0xffe6a8),
        "barbershop" => s(Pattern::Stone, 0xffc888, 0xff9478, 0.64, 0xffe4b0),
        "football_pitch" => s(Pattern::Plaza, 0x8aff94, 0x46d868, 0.58, 0xf2fff4),
        _ => match kind {
            StageKind::Dojo => s(Pattern::Wood, 0xffb060, 0xff8a48, 0.70, 0xffd090),
            StageKind::Neon => s(Pattern::WetMetal, 0xff40d0, 0x30e8ff, 0.85, 0xff60d8),
            StageKind::Bamboo => s(Pattern::Pond, 0x9cffd0, 0x70e8d0, 0.75, 0xc8ffe8),
            StageKind::Plains => s(Pattern::Sand, 0xffe0a0, 0xffc880, 0.55, 0xfff0c0),
            StageKind::Spirit => s(Pattern::Stone, 0x60fff0, 0x40d8d0, 0.75, 0x8afff4),
            StageKind::Volcano => s(Pattern::Lava, 0xff7a20, 0xff5a10, 0.90, 0xffd060),
            StageKind::GlacierLagoon => s(Pattern::Ice, 0x70f0e0, 0x8a6cff, 0.80, 0xc8fff8),
            StageKind::SkyArchipelago => s(Pattern::Plaza, 0xfff0c8, 0x8fd0ff, 0.55, 0xffb8d0),
            StageKind::AtlantisDepths => s(Pattern::Mosaic, 0x38d8d0, 0x9cffe8, 0.65, 0xffd88a),
            StageKind::SteampunkFoundry => s(Pattern::Metal, 0xff8a2a, 0x3fb8a8, 0.85, 0xffc060),
            StageKind::HauntedHollow => s(Pattern::Cobble, 0x9c8ce0, 0xff8a2a, 0.80, 0x8cff5a),
            StageKind::OrbitalStation => s(Pattern::Metal, 0x3ce8ff, 0x8ad8ff, 0.65, 0xffb84a),
            _ => s(Pattern::Stone, 0xffe0b0, 0xe8b888, 0.55, 0xfff0d0),
        },
    }
}

impl StageReact {
    pub(super) fn draw_ground(&self, cx: &Ctx, g: &Gfx, m: &Match) {
        let spec = spec_for(self.stage_id, self.kind);
        let (s, t, cam) = (cx.s, self.t, cx.cam());
        let shadow = hx(0x04060c, 1.0);
        for f in m
            .fighters
            .iter()
            .filter(|f| !f.is_helper && !f.destroyed && f.alive)
        {
            let lift = (-f.pos.y).clamp(0.0, 220.0);
            let k = (1.0 - lift / 340.0).clamp(0.42, 1.0);
            let c = cx.w(f.pos.x, 0.0);
            fan(
                c,
                (34.0 + 10.0 * k) * s * k,
                8.0 * s * k,
                14,
                ca(shadow, 0.26 * spec.shadow * k),
                ca(shadow, 0.0),
            );
        }
        let sheen = hx(spec.sheen, 1.0);
        let reflect = hx(spec.reflect, 1.0);
        let accent = hx(spec.accent, 1.0);
        let y0 = cx.w(0.0, 0.0).y;
        additive(g, || {
            let pulse = 0.72 + 0.28 * (t * 1.7 + cam * 0.01).sin();
            qd(
                [
                    vec2(cx.w(cam - 300.0, 0.0).x, y0),
                    vec2(cx.w(cam + 300.0, 0.0).x, y0),
                    vec2(cx.w(cam + 300.0, 20.0).x, cx.w(0.0, 20.0).y),
                    vec2(cx.w(cam - 300.0, 20.0).x, cx.w(0.0, 20.0).y),
                ],
                [
                    ca(sheen, 0.10 * pulse),
                    ca(sheen, 0.10 * pulse),
                    ca(reflect, 0.0),
                    ca(reflect, 0.0),
                ],
            );
        });
        match spec.pattern {
            Pattern::Wood => self.ground_planks(cx, g, sheen, 0.16, 26.0, 8.0),
            Pattern::WetMetal => self.ground_wet(cx, g, sheen, reflect, accent),
            Pattern::Pond => self.ground_water(cx, g, sheen, accent, 4),
            Pattern::Sand => self.ground_sand(cx, g, sheen, accent),
            Pattern::Stone => self.ground_stone(cx, g, sheen, accent),
            Pattern::Lava => self.ground_lava(cx, g, accent),
            Pattern::Cobble => self.ground_cobble(cx, g, sheen, accent),
            Pattern::Marble => self.ground_marble(cx, g, sheen, reflect, accent),
            Pattern::Water => self.ground_water(cx, g, sheen, accent, 7),
            Pattern::Ice => self.ground_ice(cx, g, sheen, reflect),
            Pattern::Mosaic => self.ground_mosaic(cx, g, sheen, accent),
            Pattern::Metal => self.ground_metal(cx, g, sheen, accent),
            Pattern::Plaza => self.ground_stone(cx, g, sheen, accent),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_frontier_stage_has_a_dedicated_ground_style() {
        let mut seen = Vec::new();
        for id in crate::stages::frontiers::FRONTIER_IDS {
            let spec = spec_for(id, StageKind::Arena);
            assert!(
                spec.shadow > 0.0 && spec.sheen != 0 && spec.reflect != 0,
                "{id}"
            );
            seen.push(spec.pattern as u8);
        }
        seen.sort();
        seen.dedup();
        assert!(
            seen.len() >= 4,
            "frontier stages should vary their floor treatment"
        );
    }
}

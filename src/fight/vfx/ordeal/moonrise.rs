use super::tones::{BLOOD, MOON, VIOLET};
use super::{quality, tr3, Vfx};

const FACE: f32 = -49.0;
const CHEST: f32 = -52.0;

impl Vfx {
    pub(super) fn mirror_flashes(&mut self, x: f32, dir: f32) {
        self.light(x, FACE, 340.0, 0.5, MOON);
        self.ring(x, FACE, 90.0, 0.4, 4.0, MOON);
        self.spark_burst(x, FACE, dir, quality::count(26), 12.0, MOON, 0.8);
        self.tag(
            x,
            FACE - 80.0,
            tr3("REFLEXO!", "REFLECTED!", "¡REFLEJO!"),
            MOON,
        );
        self.radial = self.radial.max(0.25);
        self.sfx.extend(["super", "swingh"]);
    }

    pub(super) fn shadow_bared(&mut self, x: f32) {
        self.light(x, CHEST, 180.0, 0.4, MOON);
        self.ring(x, CHEST, 64.0, 0.4, 2.6, BLOOD);
        self.dust(x, CHEST, quality::count(12), 36.0, 2.6, VIOLET);
        self.tag(
            x,
            CHEST - 86.0,
            tr3("REVELADO!", "REVEALED!", "¡REVELADO!"),
            MOON,
        );
        self.sfx.push("meter");
    }
}

use super::tones::{AQUA, BLUSH, LAMP, ROSE};
use super::{quality, tr3, Vfx, PI};
use ume_engine::matchs::{Match, IMAGE_STEP};

const FLAME: f32 = -64.0;
const CHEST: f32 = -56.0;

impl Vfx {
    pub(super) fn images_dealt(&mut self, x: f32, m: &Match) {
        self.dust(x, CHEST, quality::count(12), 30.0, 2.6, BLUSH);
        let gaps = m.ordeal.iter().flat_map(|ordeal| ordeal.mirage.gaps());
        for gap in gaps {
            self.dust(x + gap, CHEST, quality::count(12), 30.0, 2.6, BLUSH);
        }
        self.ring(x, CHEST, IMAGE_STEP, 0.5, 2.4, ROSE);
        self.sfx.push("super");
    }

    pub(super) fn image_pops(&mut self, x: f32) {
        self.light(x, CHEST, 240.0, 0.4, ROSE);
        self.debris(x, CHEST, quality::count(20), AQUA);
        self.spark_burst(x, CHEST, 1.0, quality::count(26), 12.0, BLUSH, PI);
        self.ring(x, CHEST, 104.0, 0.4, 4.0, ROSE);
        self.tag(
            x,
            CHEST - 84.0,
            tr3("REFLEXO!", "A REFLECTION!", "¡UN REFLEJO!"),
            ROSE,
        );
        self.trauma = self.trauma.max(0.55);
        self.sfx.extend(["guardbreak", "hitheavy"]);
    }

    pub(super) fn lantern_flares(&mut self, x: f32) {
        self.light(x, FLAME, 420.0, 0.7, LAMP);
        self.ring(x, FLAME, 150.0, 0.6, 4.0, LAMP);
        self.spark_burst(x, FLAME, 1.0, quality::count(24), 9.0, LAMP, PI);
        self.tag(
            x,
            FLAME - 84.0,
            tr3("A VERDADE!", "THE TRUTH!", "¡LA VERDAD!"),
            LAMP,
        );
        self.radial = self.radial.max(0.25);
        self.sfx.extend(["super", "meter"]);
    }
}

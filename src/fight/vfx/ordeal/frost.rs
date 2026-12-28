use super::tones::{EMBER, FROST, ICE};
use super::{quality, tr3, Vfx, PI};

const COALS: f32 = -66.0;
const CHEST: f32 = -52.0;

impl Vfx {
    pub(super) fn fire_starts(&mut self, x: f32) {
        self.light(x, COALS, 260.0, 0.6, EMBER);
        self.spark_burst(x, COALS, 1.0, quality::count(22), 7.0, EMBER, PI);
        self.ring(x, COALS, 70.0, 0.4, 3.0, EMBER);
        self.sfx.push("super");
    }

    pub(super) fn fire_dies(&mut self, x: f32) {
        self.dust(x, COALS, quality::count(16), 40.0, 2.5, [0.72, 0.80, 0.88]);
        self.ring(x, COALS, 56.0, 0.4, 2.4, ICE);
        let call = tr3("FOGO APAGADO!", "FIRE OUT!", "¡FUEGO APAGADO!");
        self.tag(x, COALS - 60.0, call, ICE);
        self.sfx.push("guard");
    }

    pub(super) fn fists_kindle(&mut self, x: f32) {
        self.light(x, CHEST, 180.0, 0.5, EMBER);
        self.spark_burst(x, CHEST, 1.0, quality::count(18), 6.0, EMBER, PI);
        let call = tr3("EM CHAMAS!", "ABLAZE!", "¡EN LLAMAS!");
        self.tag(x, CHEST - 90.0, call, EMBER);
        self.sfx.push("meter");
    }

    pub(super) fn cold_takes(&mut self, x: f32) {
        self.debris(x, CHEST, quality::count(14), [0.62, 0.86, 1.0]);
        self.ring(x, CHEST, 96.0, 0.5, 4.0, FROST);
        self.light(x, CHEST, 220.0, 0.5, ICE);
        let call = tr3("CONGELOU!", "FROZEN!", "¡CONGELADO!");
        self.tag(x, CHEST - 90.0, call, FROST);
        self.trauma = self.trauma.max(0.5);
        self.sfx.extend(["guardbreak", "hitheavy"]);
    }

    pub(super) fn mantle_chips(&mut self, x: f32) {
        self.debris(x, CHEST, quality::count(9), [0.66, 0.88, 1.0]);
        self.spark_burst(x, CHEST, 1.0, quality::count(14), 8.0, EMBER, PI);
        self.ring(x, CHEST, 58.0, 0.3, 3.0, EMBER);
        self.light(x, CHEST, 160.0, 0.3, EMBER);
        self.trauma = self.trauma.max(0.28);
        self.sfx.push("hitheavy");
    }
}

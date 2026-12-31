use super::tones::{INDIGO, PEARL, SAKURA};
use super::{quality, tr3, Vfx, PI};

const CROWN: f32 = -104.0;
const CHEST: f32 = -54.0;

impl Vfx {
    pub(super) fn tree_calls(&mut self, x: f32) {
        self.light(x, CROWN, 320.0, 0.6, SAKURA);
        self.ring(x, CROWN, 150.0, 0.6, 4.0, SAKURA);
        self.debris(x, CROWN, quality::count(26), SAKURA);
        self.dust(x, CROWN, quality::count(14), 60.0, 2.4, PEARL);
        self.tag(
            x,
            CROWN - 62.0,
            tr3("O OLHO VEM!", "THE EYE COMES!", "¡EL OJO VIENE!"),
            PEARL,
        );
        self.sfx.extend(["gust", "meter"]);
    }

    pub(super) fn petals_thin(&mut self, x: f32) {
        self.debris(x, CHEST, quality::count(12), SAKURA);
        self.spark_burst(x, CHEST, 1.0, quality::count(14), 8.0, PEARL, PI);
        self.ring(x, CHEST, 56.0, 0.3, 3.0, SAKURA);
        self.trauma = self.trauma.max(0.28);
        self.sfx.push("hitheavy");
    }

    pub(super) fn eye_catches(&mut self, x: f32) {
        self.light(x, CHEST, 190.0, 0.4, PEARL);
        self.ring(x, CHEST, 74.0, 0.4, 2.8, PEARL);
        self.tag(
            x,
            CHEST - 86.0,
            tr3("NO OLHO!", "IN THE EYE!", "¡EN EL OJO!"),
            PEARL,
        );
        self.sfx.push("meter");
    }

    pub(super) fn storm_flays(&mut self, x: f32) {
        self.glow(x, CHEST, 30.0, 0.2, SAKURA);
        self.spark_burst(x, CHEST, 1.0, quality::count(7), 6.0, SAKURA, PI);
        self.ring(x, CHEST, 34.0, 0.22, 1.8, INDIGO);
        self.sfx.push("tick");
    }
}

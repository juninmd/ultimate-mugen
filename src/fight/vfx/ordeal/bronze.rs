use super::tones::{EMBER, FROST, GOLD};
use super::{quality, tr3, Vfx, PI};

const MOUTH: f32 = -42.0;
const CHEST: f32 = -52.0;

impl Vfx {
    pub(super) fn bell_tolls(&mut self, x: f32) {
        self.light(x, MOUTH, 420.0, 0.8, GOLD);
        self.ring(x, MOUTH, 220.0, 0.9, 5.0, GOLD);
        self.ring(x, MOUTH, 120.0, 0.6, 3.0, GOLD);
        self.dust(x, 0.0, quality::count(14), 60.0, 2.6, [0.9, 0.72, 0.44]);
        self.tag(x, MOUTH - 96.0, tr3("DUELO!", "DUEL!", "¡DUELO!"), GOLD);
        self.trauma = self.trauma.max(0.4);
        self.sfx.extend(["round", "thunder"]);
    }

    pub(super) fn whole_field_cut(&mut self) {
        self.trauma = self.trauma.max(0.8);
        self.radial = self.radial.max(0.45);
        self.sfx.extend(["swingh", "super"]);
    }

    pub(super) fn cut_turned(&mut self, x: f32) {
        self.light(x, CHEST, 380.0, 0.6, FROST);
        self.ring(x, CHEST, 130.0, 0.5, 5.0, FROST);
        self.spark_burst(x, CHEST, 1.0, quality::count(44), 14.0, GOLD, PI);
        self.tag(
            x,
            CHEST - 84.0,
            tr3("APAROU!", "PARRIED!", "¡PARADA!"),
            FROST,
        );
        self.sfx.extend(["perfect", "guardbreak"]);
    }

    pub(super) fn cut_lands(&mut self, x: f32, braced: bool) {
        let call = if braced {
            tr3("CEDO DEMAIS!", "TOO EARLY!", "¡MUY PRONTO!")
        } else {
            tr3("CORTADO!", "CUT DOWN!", "¡CORTADO!")
        };
        self.ring(x, CHEST, 84.0, 0.4, 3.4, EMBER);
        self.spark_burst(x, CHEST, 1.0, quality::count(24), 10.0, EMBER, PI);
        self.tag(x, CHEST - 84.0, call, EMBER);
        self.sfx.push(if braced { "guard" } else { "hitheavy" });
    }
}

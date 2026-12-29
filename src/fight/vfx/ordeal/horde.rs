use super::tones::{BLOOD, EMBER, GOLD};
use super::{quality, tr3, Vfx, PI};

const CHEST: f32 = -50.0;
const TAG: f32 = -118.0;

impl Vfx {
    pub(super) fn guards_sent(&mut self, wave: u8) {
        let call = match wave {
            1 => tr3("GUARDAS!", "GUARDS!", "¡GUARDIAS!"),
            2 => tr3("MAIS GUARDAS!", "MORE GUARDS!", "¡MÁS GUARDIAS!"),
            _ => tr3("A ÚLTIMA ONDA!", "THE LAST WAVE!", "¡LA ÚLTIMA OLEADA!"),
        };
        self.banner(
            call,
            tr3("O TRONO ORDENA", "THE THRONE COMMANDS", "EL TRONO ORDENA"),
            BLOOD,
        );
        self.sfx.extend(["round", "meter"]);
    }

    pub(super) fn guard_falls(&mut self, x: f32, left: u32) {
        self.ring(x, CHEST, 60.0, 0.35, 3.0, GOLD);
        self.spark_burst(x, CHEST, 1.0, quality::count(14), 9.0, EMBER, PI);
        self.dust(x, 0.0, quality::count(8), 40.0, 2.2, [0.6, 0.55, 0.6]);
        if left == 0 {
            self.light(x, CHEST, 380.0, 0.7, GOLD);
            self.tag(
                x,
                TAG,
                tr3("GUARDA VENCIDA!", "GUARD DEFEATED!", "¡GUARDIA VENCIDA!"),
                GOLD,
            );
            self.radial = self.radial.max(0.5);
        }
        self.sfx.push("ko");
    }

    pub(super) fn rope_snaps(&mut self, x: f32) {
        self.spark_burst(x, CHEST, 1.0, quality::count(10), 7.0, EMBER, PI);
        self.sfx.extend(["hitheavy", "swingh"]);
    }

    pub(super) fn chandelier_crashes(&mut self, x: f32) {
        self.light(x, -20.0, 420.0, 0.6, EMBER);
        self.ring(x, -8.0, 130.0, 0.5, 5.0, EMBER);
        self.debris(x, -14.0, quality::count(20), [0.34, 0.32, 0.38]);
        self.spark_burst(x, -14.0, 1.0, quality::count(40), 13.0, EMBER, PI);
        self.dust(x, 0.0, quality::count(18), 110.0, 3.2, [0.62, 0.56, 0.60]);
        self.trauma = self.trauma.max(0.75);
        self.sfx.extend(["thunder", "guardbreak"]);
    }
}

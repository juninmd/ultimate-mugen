use crate::fight::hud::slant;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::poly;
use crate::ui::{hex, Align};
use ume_engine::matchs::{Ordeal, Rite, BASE_W, CRACK_TICKS, STORM_HITS};

const PIP: (f32, f32) = (8.0, 3.2);
const PITCH: f32 = 10.0;
pub(super) const PIPS_AT: (f32, f32) = (BASE_W - 37.0, 38.5);
pub(super) const GAUGE: (f32, f32) = (49.0, 3.2);

struct Words {
    shut: &'static str,
    open: &'static str,
    cold: (&'static str, &'static str),
    edge: &'static str,
    hot: (&'static str, &'static str),
}

fn words(rite: Rite) -> Words {
    match rite {
        Rite::Deck => Words {
            shut: tr3(
                "CORPO DE MARÉ: SÓ UM CANHÃO FERE",
                "BODY OF TIDE: ONLY A CANNON HURTS",
                "CUERPO DE MAREA: SOLO HIERE UN CAÑÓN",
            ),
            open: tr3(
                "CAPITÃO ATINGIDO, ATAQUE!",
                "CAPTAIN HIT, STRIKE!",
                "¡CAPITÁN HERIDO, ATACA!",
            ),
            cold: ("#3c6a78", "#16303c"),
            edge: "#bdf5e4",
            hot: ("#e4fff2", "#25d79c"),
        },
        Rite::Throne => Words {
            shut: tr3(
                "ESCUDO IMPERIAL: QUEBRE OS 3 PILARES",
                "IMPERIAL SHIELD: BREAK THE 3 PILLARS",
                "ESCUDO IMPERIAL: ROMPE LOS 3 PILARES",
            ),
            open: tr3(
                "ESCUDO CAÍDO, ATAQUE!",
                "SHIELD DOWN, STRIKE!",
                "¡ESCUDO CAÍDO, ATACA!",
            ),
            cold: ("#6d3a5c", "#2c1430"),
            edge: "#ffe2a8",
            hot: ("#fff3cf", "#ffab2e"),
        },
        Rite::Whiteout => Words {
            shut: tr3(
                "MANTO DE GELO: GOLPEIE COM O FOGO DA FOGUEIRA",
                "ICE MANTLE: STRIKE WITH THE HEAT OF A BONFIRE",
                "MANTO DE HIELO: GOLPEA CON EL FUEGO DE LA HOGUERA",
            ),
            open: tr3(
                "MANTO DERRETIDO, ATAQUE!",
                "MANTLE MELTED, STRIKE!",
                "¡MANTO DERRETIDO, ATACA!",
            ),
            cold: ("#3d6d94", "#17324f"),
            edge: "#d8f4ff",
            hot: ("#fff0c0", "#ff7a24"),
        },
        Rite::Moonless => Words {
            shut: tr3(
                "SOMBRA: SÓ O LUAR A REVELA",
                "SHADOW: ONLY MOONLIGHT REVEALS IT",
                "SOMBRA: SOLO LA LUNA LA REVELA",
            ),
            open: tr3(
                "SOMBRA PRESA, ATAQUE!",
                "SHADOW PINNED, STRIKE!",
                "¡SOMBRA ATRAPADA, ATACA!",
            ),
            cold: ("#4a3a86", "#180f36"),
            edge: "#dcd0ff",
            hot: ("#ffffff", "#9a7bff"),
        },
        Rite::Mirage => Words {
            shut: tr3(
                "QUATRO IMAGENS: SÓ A VERDADEIRA TEM REFLEXO",
                "FOUR IMAGES: ONLY THE TRUE ONE IS REFLECTED",
                "CUATRO IMÁGENES: SOLO LA VERDADERA SE REFLEJA",
            ),
            open: tr3(
                "MÁSCARA QUEBRADA, ATAQUE!",
                "MASK BROKEN, STRIKE!",
                "¡MÁSCARA ROTA, ATACA!",
            ),
            cold: ("#8a4468", "#3a1a38"),
            edge: "#ffd3e2",
            hot: ("#ffffff", "#ff6f9e"),
        },
        Rite::Toll => Words {
            shut: tr3(
                "ESPÍRITO SERENO: APARE O CORTE DO SINO",
                "CALM SPIRIT: PARRY THE CUT OF THE BELL",
                "ESPÍRITU SERENO: PARA EL CORTE DE LA CAMPANA",
            ),
            open: tr3(
                "GUARDA ABERTA, ATAQUE!",
                "GUARD BROKEN, STRIKE!",
                "¡GUARDIA ABIERTA, ATACA!",
            ),
            cold: ("#7a5230", "#33202a"),
            edge: "#ffe0a8",
            hot: ("#ffffff", "#ffb347"),
        },
        Rite::Bloom => Words {
            shut: tr3(
                "PÉTALAS: LUTE DENTRO DO OLHO",
                "PETALS: FIGHT INSIDE THE EYE",
                "PÉTALOS: LUCHA DENTRO DEL OJO",
            ),
            open: tr3(
                "SEM PÉTALAS, ATAQUE!",
                "NO PETALS LEFT, STRIKE!",
                "¡SIN PÉTALOS, ATACA!",
            ),
            cold: ("#8a3f74", "#2c2050"),
            edge: "#ffd0e8",
            hot: ("#ffffff", "#ff8fc7"),
        },
        _ => Words {
            shut: tr3(
                "ARMADURA DE MAGMA: SÓ O GÊISER RACHA",
                "MAGMA ARMOR: ONLY A GEYSER CRACKS IT",
                "ARMADURA DE MAGMA: SOLO EL GÉISER LA ROMPE",
            ),
            open: tr3(
                "ARMADURA RACHADA, ATAQUE!",
                "ARMOR CRACKED, STRIKE!",
                "¡ARMADURA ROTA, ATACA!",
            ),
            cold: ("#7a4a52", "#3a2430"),
            edge: "#ffd9c0",
            hot: ("#fff3b8", "#ff7a1f"),
        },
    }
}

pub(super) fn hits<P, O>(p: &P, outlined: &O, s: f32, ordeal: &Ordeal)
where
    P: Fn(f32, f32) -> Vec2,
    O: Fn(&str, f32, f32, f32, Color, Align),
{
    let (right, y) = PIPS_AT;
    let full = ordeal.taken >= STORM_HITS;
    let (lit, deep) = if full {
        (hex("#ffffff"), hex("#4fe3d2"))
    } else {
        (hex("#fff0b0"), hex("#ff8a2a"))
    };
    let left = right - f32::from(STORM_HITS) * PITCH;
    for k in 0..STORM_HITS {
        let x = left + f32::from(k) * PITCH;
        poly::solid(
            &slant::grown(p, 1, x, y, PIP.0, PIP.1, 0.7),
            Color::new(0.02, 0.05, 0.08, 0.9),
        );
        let pip = slant::quad(p, 1, x, y, PIP.0, PIP.1);
        if k < ordeal.taken {
            poly::grad_v(&pip, lit, deep);
        } else {
            poly::solid(&pip, Color::new(1.0, 1.0, 1.0, 0.12));
            poly::outline(&pip, 0.35 * s, Color::new(0.56, 1.0, 0.92, 0.6));
        }
    }
    let label = tr3(
        "GOLPES ATÉ O GLOBO",
        "HITS TO THE GLOBE",
        "GOLPES HASTA EL GLOBO",
    );
    outlined(
        label,
        left - 3.0,
        y + 3.4,
        4.4,
        hex("#d9fff8"),
        Align::Right,
    );
}

pub(super) fn armor<P, O>(p: &P, outlined: &O, s: f32, gt: f32, ordeal: &Ordeal)
where
    P: Fn(f32, f32) -> Vec2,
    O: Fn(&str, f32, f32, f32, Color, Align),
{
    let (right, y) = PIPS_AT;
    let left = right - GAUGE.0;
    let open = ordeal.crack as f32 / CRACK_TICKS as f32;
    poly::solid(
        &slant::grown(p, 1, left, y, GAUGE.0, GAUGE.1, 0.7),
        Color::new(0.08, 0.02, 0.02, 0.9),
    );
    let still = crate::tweaks::current().reduce_motion;
    let beat = if still {
        0.5
    } else {
        0.5 + 0.5 * (gt * 12.0).sin()
    };
    let words = words(ordeal.rite);
    let (label, ink) = if ordeal.crack > 0 {
        let long = GAUGE.0 * open;
        poly::grad_v(
            &slant::quad(p, 1, right - long, y, long, GAUGE.1),
            hex(words.hot.0),
            hex(words.hot.1),
        );
        (words.open, poly::lerp_c(hex(words.hot.0), WHITE, beat))
    } else {
        let whole = slant::quad(p, 1, left, y, GAUGE.0, GAUGE.1);
        poly::grad_v(&whole, hex(words.cold.0), hex(words.cold.1));
        let broken = GAUGE.0
            * ordeal
                .shrine
                .broken()
                .max(ordeal.hearth.melted())
                .max(ordeal.mirage.shattered())
                .max(ordeal.bloom.stripped());
        if broken > 0.0 {
            let part = slant::quad(p, 1, right - broken, y, broken, GAUGE.1);
            poly::grad_v(&part, hex(words.hot.0), hex(words.hot.1));
        }
        poly::outline(&whole, 0.35 * s, hex(words.edge));
        (words.shut, hex(words.edge))
    };
    outlined(label, left - 3.0, y + 3.4, 4.4, ink, Align::Right);
}

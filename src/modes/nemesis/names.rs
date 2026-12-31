use super::memory::How;
use crate::i18n::{get, Lang};

const STREET: [&str; 10] = [
    "Tonhão",
    "Navalha",
    "Zé Trovão",
    "Marreta",
    "Beto Pitbull",
    "Cabuloso",
    "Dentinho",
    "Caolho",
    "Sinistro",
    "Tião Medonho",
];

type Epithet = (&'static str, [&'static str; 3]);

const FAIR: [Epithet; 4] = [
    ("jaw", ["Quebra-Queixo", "Jawbreaker", "Rompequijadas"]),
    ("merciless", ["Sem Dó", "Merciless", "Sin Piedad"]),
    ("nightmare", ["Pesadelo", "Nightmare", "Pesadilla"]),
    (
        "bill",
        ["Cobra a Conta", "Debt Collector", "Cobra la Cuenta"],
    ),
];
const CLOCK: Epithet = ("clock", ["Sem Pressa", "No Hurry", "Sin Prisa"]);
const SWIFT: Epithet = ("swift", ["Relâmpago", "Lightning", "Relámpago"]);
const UNTOUCHED: Epithet = ("untouched", ["Intocável", "Untouchable", "Intocable"]);
const HAIR: Epithet = ("hair", ["Osso Duro", "Diehard", "Hueso Duro"]);

pub fn seed(text: &str) -> u32 {
    text.bytes().fold(0x811c_9dc5, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    })
}

pub(super) fn given(id: &str, name: &str, seed: u32) -> String {
    if id.starts_with("npc_") {
        STREET[seed as usize % STREET.len()].into()
    } else {
        name.into()
    }
}

pub(super) fn epithet(how: How, seed: u32) -> &'static str {
    match how {
        How::Clock => CLOCK.0,
        How::Swift => SWIFT.0,
        How::Untouched => UNTOUCHED.0,
        How::Hair => HAIR.0,
        How::Fair => FAIR[seed as usize % FAIR.len()].0,
    }
}

pub fn shown(key: &str) -> &'static str {
    let known = FAIR
        .iter()
        .chain([&CLOCK, &SWIFT, &UNTOUCHED, &HAIR])
        .find(|(id, _)| *id == key)
        .unwrap_or(&FAIR[2]);
    known.1[match get() {
        Lang::Pt => 0,
        Lang::En => 1,
        Lang::Es => 2,
    }]
}

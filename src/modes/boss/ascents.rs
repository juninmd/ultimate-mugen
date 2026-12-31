use super::LocalText;
use ume_engine::matchs::Rite;
use ume_native::extra_forms::ExtraForm;

pub const BOSS_FORMS: usize = 4;

struct Ascent {
    name: LocalText,
    color: &'static str,
    accent: &'static str,
}

const fn up(
    pt: &'static str,
    en: &'static str,
    es: &'static str,
    color: &'static str,
    accent: &'static str,
) -> Ascent {
    Ascent {
        name: LocalText::new(pt, en, es),
        color,
        accent,
    }
}

const COMMON: [Ascent; BOSS_FORMS] = [
    up(
        "Poder Desperto",
        "Awakened Power",
        "Poder Despierto",
        "#ffb43a",
        "#fff2c0",
    ),
    up(
        "Limite Rompido",
        "Broken Limit",
        "Límite Roto",
        "#ff5a3c",
        "#ffe0a0",
    ),
    up(
        "Além do Limite",
        "Beyond the Limit",
        "Más Allá del Límite",
        "#b06bff",
        "#f0e0ff",
    ),
    up(
        "Poder Supremo",
        "Supreme Power",
        "Poder Supremo",
        "#dff8ff",
        "#ffd84a",
    ),
];

const OWN: [(&str, &[Ascent]); 9] = [
    (
        "oboro",
        &[up(
            "Eclipse Infinito",
            "Infinite Eclipse",
            "Eclipse Infinito",
            "#eafcff",
            "#ff2a6a",
        )],
    ),
    (
        "suzume",
        &[up(
            "Lótus do Fim",
            "Lotus of the End",
            "Loto del Fin",
            "#ff4fa0",
            "#fff2c8",
        )],
    ),
    (
        "garan",
        &[
            up(
                "Rei das Cinzas",
                "King of Ashes",
                "Rey de las Cenizas",
                "#ff7a1f",
                "#ffe08a",
            ),
            up(
                "Calamidade Rubra",
                "Crimson Calamity",
                "Calamidad Carmesí",
                "#ff2438",
                "#fff0d0",
            ),
        ],
    ),
    (
        "valdric",
        &[
            up(
                "Coroa de Sangue",
                "Blood Crown",
                "Corona de Sangre",
                "#ff3157",
                "#ffd36b",
            ),
            up(
                "Imperador Eterno",
                "Eternal Emperor",
                "Emperador Eterno",
                "#ffd24a",
                "#ffffff",
            ),
        ],
    ),
    (
        "sylene",
        &[
            up(
                "Zero Absoluto",
                "Absolute Zero",
                "Cero Absoluto",
                "#9fe8ff",
                "#ffffff",
            ),
            up(
                "Imperatriz da Aurora",
                "Aurora Empress",
                "Emperatriz de la Aurora",
                "#7dffcf",
                "#c9a6ff",
            ),
        ],
    ),
    (
        "kaname",
        &[
            up(
                "Lâmina do Vazio",
                "Blade of the Void",
                "Hoja del Vacío",
                "#a58bff",
                "#e8f4ff",
            ),
            up(
                "Alma Desembainhada",
                "Unsheathed Soul",
                "Alma Desenvainada",
                "#f2f6ff",
                "#7cc4ff",
            ),
        ],
    ),
    (
        "marlow",
        &[
            up(
                "Senhor das Marés",
                "Lord of the Tides",
                "Señor de las Mareas",
                "#2fd6c3",
                "#eafff9",
            ),
            up(
                "Fúria do Leviatã",
                "Leviathan's Fury",
                "Furia del Leviatán",
                "#3b7bff",
                "#ffe27a",
            ),
        ],
    ),
    (
        "byakuren",
        &[
            up(
                "Jardim Sem Fim",
                "Endless Garden",
                "Jardín Sin Fin",
                "#ff8fc7",
                "#ffffff",
            ),
            up(
                "Lótus do Juízo",
                "Lotus of Judgment",
                "Loto del Juicio",
                "#ffe9a8",
                "#ff6fae",
            ),
        ],
    ),
    (
        "shion",
        &[
            up(
                "Lua de Sangue",
                "Blood Moon",
                "Luna de Sangre",
                "#ff3b4e",
                "#ffd0c2",
            ),
            up(
                "Eclipse da Alma",
                "Soul Eclipse",
                "Eclipse del Alma",
                "#8a5cff",
                "#f6f0ff",
            ),
        ],
    ),
];

const STORM: Ascent = up(
    "Soberano da Tormenta",
    "Storm Sovereign",
    "Soberano de la Tormenta",
    "#4fe3d2",
    "#fff0b0",
);
const MAGMA: Ascent = up(
    "Titã de Magma",
    "Magma Titan",
    "Titán de Magma",
    "#ff5a1c",
    "#ffe08a",
);
const ABYSS: Ascent = up(
    "Capitão do Abismo",
    "Captain of the Abyss",
    "Capitán del Abismo",
    "#1fe0a8",
    "#eafff4",
);
const DOWNFALL: Ascent = up(
    "Imperador da Queda",
    "Emperor of the Fall",
    "Emperador de la Caída",
    "#ffae2e",
    "#fff2cc",
);
const REGENT: Ascent = up(
    "Regente de Ferro",
    "Iron Regent",
    "Regente de Hierro",
    "#ff3344",
    "#ffe2b8",
);
const WHITEOUT: Ascent = up(
    "Imperatriz da Nevasca",
    "Empress of the Whiteout",
    "Emperatriz de la Ventisca",
    "#8fe6ff",
    "#ffffff",
);
const MOONLESS: Ascent = up(
    "Sombra da Lua Negra",
    "Shadow of the Black Moon",
    "Sombra de la Luna Negra",
    "#9a6bff",
    "#f0eaff",
);
const THOUSAND_MIRRORS: Ascent = up(
    "Dama dos Mil Espelhos",
    "Lady of a Thousand Mirrors",
    "Dama de los Mil Espejos",
    "#ff8fb4",
    "#e8fbff",
);
const LAST_CUT: Ascent = up(
    "Mestre do Último Corte",
    "Master of the Last Cut",
    "Maestro del Último Corte",
    "#ffb347",
    "#fff4dc",
);
const ENDLESS_SPRING: Ascent = up(
    "Primavera Eterna",
    "Endless Spring",
    "Primavera Eterna",
    "#ff8fc7",
    "#fff0f8",
);

fn granted(form: &Ascent) -> ExtraForm {
    ExtraForm {
        name: form.name.shown(),
        color: form.color,
        accent: form.accent,
    }
}

pub fn trial_form(rite: Rite) -> (ExtraForm, &'static str) {
    match rite {
        Rite::Tempest => (granted(&STORM), "storm"),
        Rite::Caldera => (granted(&MAGMA), "fire"),
        Rite::Deck => (granted(&ABYSS), "water"),
        Rite::Bloom => (granted(&ENDLESS_SPRING), "wind"),
        Rite::Toll => (granted(&LAST_CUT), "earth"),
        Rite::Mirage => (granted(&THOUSAND_MIRRORS), "water"),
        Rite::Moonless => (granted(&MOONLESS), "shadow"),
        Rite::Whiteout => (granted(&WHITEOUT), "ice"),
        Rite::Court => (granted(&REGENT), "fire"),
        Rite::Throne => (granted(&DOWNFALL), "light"),
    }
}

pub fn missing_forms(id: &str, owned: usize) -> Vec<ExtraForm> {
    let missing = BOSS_FORMS.saturating_sub(owned);
    let own = OWN
        .iter()
        .find(|(boss, _)| *boss == super::clean_id(id))
        .map_or(&[][..], |(_, forms)| *forms);
    let own = &own[own.len().saturating_sub(missing)..];
    let common = &COMMON[owned.min(BOSS_FORMS)..BOSS_FORMS - own.len()];
    common.iter().chain(own).map(granted).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boss::FINAL_BOSSES;

    #[test]
    fn whoever_the_boss_is_the_ladder_reaches_four_forms() {
        for id in FINAL_BOSSES.into_iter().chain(["umf:garan", "someone_new"]) {
            for owned in 0..=8 {
                let added = missing_forms(id, owned);
                assert_eq!(
                    owned + added.len(),
                    owned.max(BOSS_FORMS),
                    "{id} with {owned}"
                );
                let mut names: Vec<_> = added.iter().map(|form| form.name).collect();
                names.dedup();
                assert_eq!(names.len(), added.len(), "{id} repeats a form");
            }
        }
    }

    #[test]
    fn a_boss_ends_in_its_own_form_and_a_stranger_in_a_common_one() {
        assert_eq!(missing_forms("umf:garan", 2), missing_forms("garan", 2));
        assert_ne!(
            missing_forms("garan", 2).last(),
            missing_forms("someone_new", 2).last()
        );
    }

    #[test]
    fn every_name_is_translated_and_every_color_parses() {
        for form in COMMON
            .iter()
            .chain(OWN.iter().flat_map(|(_, forms)| forms.iter()))
            .chain([
                &STORM,
                &MAGMA,
                &ABYSS,
                &DOWNFALL,
                &REGENT,
                &WHITEOUT,
                &MOONLESS,
                &THOUSAND_MIRRORS,
                &LAST_CUT,
                &ENDLESS_SPRING,
            ])
        {
            assert!(form.name.is_complete());
            for color in [form.color, form.accent] {
                assert!(
                    color.len() == 7 && u32::from_str_radix(&color[1..], 16).is_ok(),
                    "{color}"
                );
            }
        }
    }
}

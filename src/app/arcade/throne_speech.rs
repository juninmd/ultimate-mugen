use super::{cleared, ArcadeBout};
use crate::i18n::tr3;

#[path = "throne_speech_text.rs"]
mod text;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Legacy {
    None,
    Oathkeeper,
    Wanderer,
}

impl Legacy {
    pub(crate) fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Oathkeeper,
            2 => Self::Wanderer,
            _ => Self::None,
        }
    }

    pub(crate) fn key(self) -> u8 {
        match self {
            Self::None => 0,
            Self::Oathkeeper => 1,
            Self::Wanderer => 2,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Oathkeeper => tr3("JURAMENTADO", "OATHKEEPER", "JURAMENTADO"),
            Self::Wanderer => tr3("LENDA ERRANTE", "WANDERING LEGEND", "LEYENDA ERRANTE"),
        }
    }

    pub(crate) fn card_name(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Oathkeeper => tr3("JURAR O TRONO", "SWEAR THE OATH", "JURAR EL TRONO"),
            Self::Wanderer => tr3("VIRAR LENDA", "VANISH INTO LEGEND", "VOLVERSE LEYENDA"),
        }
    }

    pub(crate) fn vow(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Oathkeeper => tr3(
                "Eu fico. Minha forca vira o escudo deles.",
                "I stay. My strength becomes their shield.",
                "Me quedo. Mi fuerza sera su escudo.",
            ),
            Self::Wanderer => tr3(
                "A guerra acabou. Meu nome pertence a estrada.",
                "The war is over. My name belongs to the road.",
                "La guerra termino. Mi nombre pertenece al camino.",
            ),
        }
    }
}

pub(crate) fn prompt() -> &'static str {
    tr3(
        "Que lenda a sua vitoria vai deixar para tras?",
        "What legend will your victory leave behind?",
        "Que leyenda dejara tu victoria?",
    )
}

pub(crate) fn title() -> &'static str {
    tr3("DISCURSO DO TRONO", "THRONE SPEECH", "DISCURSO DEL TRONO")
}

pub(crate) fn conquered_line(hero: &str, boss: &str) -> String {
    if boss.is_empty() {
        return match crate::i18n::get() {
            crate::i18n::Lang::Pt => format!("{hero} encara a cidade que salvou."),
            crate::i18n::Lang::Es => format!("{hero} enfrenta la ciudad que salvo."),
            _ => format!("{hero} faces the city they saved."),
        };
    }
    match crate::i18n::get() {
        crate::i18n::Lang::Pt => format!("Depois de derrubar {boss}, {hero} encara a cidade."),
        crate::i18n::Lang::Es => format!("Tras derribar a {boss}, {hero} enfrenta la ciudad."),
        _ => format!("After toppling {boss}, {hero} faces the city."),
    }
}

pub(crate) fn opening(hero_id: &str) -> &'static str {
    text::opening(hero_id)
}

pub(crate) fn closing(hero_id: &str, legacy: Legacy) -> &'static str {
    match legacy {
        Legacy::Oathkeeper => text::closing_oath(hero_id),
        Legacy::Wanderer => text::closing_wanderer(hero_id),
        Legacy::None => "",
    }
}

pub(crate) fn seal_line(hero: &str, legacy: Legacy) -> String {
    let stamp = tr3("LEGADO SELADO", "LEGACY SEALED", "LEGADO SELLADO");
    format!("{stamp} - {hero} / {}", legacy.label())
}

pub(crate) fn due(record: &[ArcadeBout], legacy: u8, speech_done: bool) -> bool {
    cleared(record) && legacy == 0 && !speech_done
}

#[cfg(test)]
mod tests {
    use super::super::ArcadeBout;
    use super::{closing, due, opening, seal_line, Legacy};

    fn bout(foe: usize, won: bool, boss: bool) -> ArcadeBout {
        ArcadeBout { foe, won, boss }
    }

    #[test]
    fn legacy_round_trips() {
        for v in 0..=2 {
            assert_eq!(Legacy::from_u8(v).key(), v);
        }
        assert_eq!(Legacy::from_u8(9), Legacy::None);
    }

    #[test]
    fn every_known_hero_has_distinct_opening_and_closing() {
        let heroes = [
            "kaito", "shion", "akio", "suzume", "bruno", "sylene", "volta", "lian", "garan",
            "marlow", "kaname", "jin", "daichi", "valdric", "haruki", "byakuren",
        ];
        for id in heroes {
            let op = opening(id);
            let oath = closing(id, Legacy::Oathkeeper);
            let wan = closing(id, Legacy::Wanderer);
            assert!(!op.is_empty(), "{id} opening");
            assert!(!oath.is_empty(), "{id} oath");
            assert!(!wan.is_empty(), "{id} wanderer");
            assert_ne!(oath, wan, "{id} branches must differ");
            for s in [op, oath, wan] {
                assert!(!s.contains("{hero}"), "{id} has placeholder: {s}");
                assert!(!s.contains("{boss}"), "{id} has placeholder: {s}");
            }
        }
    }

    #[test]
    fn unknown_hero_uses_generic_fallback() {
        let op = opening("mystery");
        let oath = closing("mystery", Legacy::Oathkeeper);
        let wan = closing("mystery", Legacy::Wanderer);
        assert!(!op.is_empty());
        assert!(!oath.is_empty());
        assert!(!wan.is_empty());
        assert_ne!(oath, wan);
    }

    #[test]
    fn seal_line_contains_hero_and_title() {
        let line = seal_line("KAITO", Legacy::Oathkeeper);
        assert!(line.contains("KAITO"));
        assert!(line.to_uppercase().contains("OATH") || line.to_uppercase().contains("JURAMENT"));
    }

    #[test]
    fn due_only_for_cleared_unsealed_runs() {
        let clear = vec![bout(1, true, false), bout(9, true, true)];
        let fallen = vec![bout(1, true, false), bout(9, false, true)];
        assert!(due(&clear, 0, false));
        assert!(!due(&fallen, 0, false));
        assert!(!due(&clear, 1, false));
        assert!(!due(&clear, 0, true));
        assert!(!due(&[], 0, false));
    }
}

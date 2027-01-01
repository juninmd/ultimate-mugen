use super::branch;
use super::pact::{self, Pacts};
use crate::i18n::tr3;
use serde::{Deserialize, Serialize};
use ume_native::LocalText;

pub const FILE: &str = "story-true-ending.json";
pub const SEAL: &str = "DAWN BEYOND ECLIPSE";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    #[serde(default)]
    pub unlocked: bool,
    #[serde(default)]
    pub hero: String,
    #[serde(default)]
    pub pacts: Vec<u8>,
    #[serde(default)]
    pub roads: Vec<u8>,
}

pub fn qualifies(pacts: &Pacts, branch_choices: &[u8]) -> bool {
    pact::complete(pacts)
        && pacts.choices.as_slice() == [0, 0, 0]
        && branch_choices == [branch::Road::Alternate.key(), branch::Road::Alternate.key()]
}

pub fn load() -> Record {
    crate::storage::read(FILE)
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn mark(hero: &str, pacts: &Pacts, branch_choices: &[u8]) -> Record {
    let mut record = load();
    if qualifies(pacts, branch_choices) {
        record.unlocked = true;
        if record.hero.is_empty() {
            record.hero = hero.to_string();
        }
        record.pacts = pacts.choices.clone();
        record.roads = branch_choices.to_vec();
        if let Ok(json) = serde_json::to_string(&record) {
            crate::storage::write(FILE, &json);
        }
    }
    record
}

pub fn title() -> &'static str {
    tr3("FINAL SECRETO", "SECRET FINALE", "FINAL SECRETO")
}

pub fn card_name() -> &'static str {
    tr3(
        "AMANHECER ALÉM DO ECLIPSE",
        "DAWN BEYOND ECLIPSE",
        "AMANECER MÁS ALLÁ DEL ECLIPSE",
    )
}

pub fn subtitle() -> &'static str {
    tr3(
        "Capítulo Final · Final Verdadeiro",
        "Final Chapter · True Ending",
        "Capítulo Final · Final Verdadero",
    )
}

pub fn requirement() -> &'static str {
    tr3(
        "Desbloqueado com 3 pactos Lanterna e 2 desvios pela Rota Alternativa.",
        "Unlocked with 3 Lantern pacts and 2 Alternate Road detours.",
        "Desbloqueado con 3 pactos Linterna y 2 desvíos por la Ruta Alternativa.",
    )
}

pub fn epilogue_page() -> LocalText {
    LocalText(
        [
            ("en".to_string(), "By choosing the light and daring to take the hard road, the Eclipse does not merely retreat: it breaks apart. Your hero's name enters legend as the guardian who opened the dawn beyond the night.".to_string()),
            ("pt".to_string(), "Pela escolha da luz e pela coragem de tomar o caminho difícil, o Eclipse não apenas recua: ele se desfaz. O nome do seu herói entra na lenda como o guardião que abriu a alvorada além da noite.".to_string()),
            ("es".to_string(), "Al elegir la luz y atreverse a tomar el camino difícil, el Eclipse no solo retrocede: se deshace. El nombre de tu héroe entra en la leyenda como el guardián que abrió el amanecer más allá de la noche.".to_string()),
        ]
        .into_iter()
        .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pacts(choices: &[u8]) -> Pacts {
        Pacts {
            choices: choices.to_vec(),
        }
    }

    #[test]
    fn qualifies_only_for_all_lantern_and_both_alternate_roads() {
        assert!(qualifies(&pacts(&[0, 0, 0]), &[1, 1]));
        assert!(!qualifies(&pacts(&[0, 0, 1]), &[1, 1]));
        assert!(!qualifies(&pacts(&[0, 0, 0]), &[0, 1]));
        assert!(!qualifies(&pacts(&[0, 0, 0]), &[1, 0]));
        assert!(!qualifies(&pacts(&[0, 0]), &[1, 1]));
        assert!(!qualifies(&pacts(&[0, 0, 0]), &[1]));
    }

    #[test]
    fn text_is_non_empty() {
        assert!(!title().is_empty());
        assert!(!card_name().is_empty());
        assert!(!subtitle().is_empty());
        assert!(!requirement().is_empty());
        assert!(!epilogue_page().is_empty());
    }
}

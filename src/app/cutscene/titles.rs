use crate::i18n::cutscene_lines::{fill, shown};

fn oboro(boss: &str) -> bool {
    !matches!(boss, "garan" | "valdric")
}

pub fn chapter_title(kind: u8, hero: &str, boss: &str, boss_name: &str) -> (&'static str, String) {
    let (hero, name) = (hero.to_uppercase(), boss_name.to_uppercase());
    match kind {
        0 => (shown("PRÓLOGO · CONVOCAÇÃO"), fill("O CAMINHO DE {hero}", &hero, "")),
        1 if oboro(boss) => (shown("ATO FINAL · SALÃO DO ECLIPSE"), shown("DIANTE DE MIKAZUKI OBORO").to_string()),
        1 => {
            let act = if boss == "garan" { "ATO FINAL · PORTÃO DAS CINZAS" } else { "ATO FINAL · TRONO DA ESTRELA RUBRA" };
            (shown(act), fill("DIANTE DE {boss}", "", &name))
        }
        3 => (shown("CLÍMAX · SELO QUEBRADO"), shown("DESPERTAR: ECLIPSE ABSOLUTO").to_string()),
        4 => (shown("CLÍMAX CÓSMICO · DUELO DAS ERAS"), shown("DESPERTAR: ECLIPSE PRIMORDIAL").to_string()),
        5 if oboro(boss) => (shown("O GOLPE DECISIVO · A QUEDA DO ECLIPSE"), shown("A DERROTA DO SOBERANO DO VAZIO").to_string()),
        5 => (shown("O GOLPE DECISIVO"), fill("A QUEDA DE {boss}", "", &name)),
        7 => (shown("ATO FINAL · REFORÇO"), fill("{hero} NÃO LUTA SEM COMPANHIA", &hero, "")),
        _ => (shown("EPÍLOGO · ALVORADA"), fill("A LENDA DE {hero}", &hero, "")),
    }
}

pub fn speaker(form: usize, boss_name: &str) -> String {
    let name = boss_name.to_uppercase();
    match form {
        3 => fill("{boss} · ECLIPSE PRIMORDIAL", "", &name),
        2 => fill("{boss} · ECLIPSE ABSOLUTO", "", &name),
        _ => name,
    }
}

pub fn card(kind: u8, hero: &str, boss: &str, boss_name: &str, ally: &str) -> (String, String) {
    let boss_name = boss_name.to_uppercase();
    match kind {
        0 => (shown("TORNEIO DO ECLIPSE ESCARLATE").to_string(), hero.to_uppercase()),
        3 => (shown("ECLIPSE ABSOLUTO").to_string(), boss_name),
        4 => (shown("ECLIPSE PRIMORDIAL").to_string(), boss_name),
        7 => (ally.to_uppercase(), shown("ENTRA NA LUTA").to_string()),
        2 => (shown("A ALVORADA CHEGOU").to_string(), hero.to_uppercase()),
        _ => (crate::i18n::stage_names::shown(crate::stages::finale::arena(boss, 1).name).to_uppercase(), boss_name),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_boss_is_announced_by_name_and_place() {
        for (boss, name) in [("garan", "Garan"), ("valdric", "Valdric")] {
            for kind in [1, 5] {
                let (_, line) = chapter_title(kind, "Kaito", boss, name);
                assert!(line.contains(&name.to_uppercase()), "scene {kind} of {boss} says {line}");
            }
        }
        assert_ne!(card(1, "Kaito", "garan", "Garan", "").0, card(1, "Kaito", "oboro", "Oboro", "").0);
    }
}

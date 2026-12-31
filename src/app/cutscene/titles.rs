use crate::app::arcade::AUDIENCE;
use crate::boss::{clean_id, final_arena, phase_name, phases};
use crate::gfx::Color;
use crate::i18n::{stage_names, tr3};
use crate::ui::hex;
use ume_engine::matchs::Rite;

fn arena_upper(boss: &str) -> String {
    stage_names::shown(final_arena(boss, 1).name).to_uppercase()
}

fn trial_arena_upper(boss: &str, phase: usize) -> String {
    stage_names::shown(final_arena(boss, phase).name).to_uppercase()
}

pub fn trial_act(boss: &str, phase: usize) -> String {
    let act = if phase < phases(boss) {
        tr3(
            "ARCADE · PENÚLTIMO ATO",
            "ARCADE · SECOND TO LAST ACT",
            "ARCADE · PENÚLTIMO ACTO",
        )
    } else {
        tr3(
            "ARCADE · ÚLTIMO ATO",
            "ARCADE · LAST ACT",
            "ARCADE · ÚLTIMO ACTO",
        )
    };
    format!("{act}: {}", phase_upper(boss, phase))
}

fn phase_upper(boss: &str, phase: usize) -> String {
    phase_name(boss, phase).map_or_else(
        || {
            crate::i18n::fill(
                crate::i18n::tr3("FASE {phase}", "PHASE {phase}", "FASE {phase}"),
                &[("phase", &phase.to_string())],
            )
        },
        |name| name.shown().to_uppercase(),
    )
}

pub fn chapter_title(kind: u8, hero: &str, boss: &str, boss_name: &str) -> (String, String) {
    let (hero, name, id) = (
        hero.to_uppercase(),
        boss_name.to_uppercase(),
        clean_id(boss),
    );
    match kind {
        0 => (
            tr3(
                "PRÓLOGO · CONVOCAÇÃO",
                "PROLOGUE · CALLING",
                "PRÓLOGO · CONVOCATORIA",
            )
            .to_string(),
            format!(
                "{} {hero}",
                tr3("O CAMINHO DE", "THE PATH OF", "EL CAMINO DE")
            ),
        ),
        1 if id == "oboro" => (
            tr3(
                "ATO FINAL · SALÃO DO ECLIPSE",
                "FINAL ACT · HALL OF THE ECLIPSE",
                "ACTO FINAL · SALÓN DEL ECLIPSE",
            )
            .to_string(),
            tr3(
                "DIANTE DE MIKAZUKI OBORO",
                "BEFORE MIKAZUKI OBORO",
                "ANTE MIKAZUKI OBORO",
            )
            .to_string(),
        ),
        1 => (
            format!(
                "{} · {}",
                tr3("ATO FINAL", "FINAL ACT", "ACTO FINAL"),
                arena_upper(id)
            ),
            format!("{} {name}", tr3("DIANTE DE", "BEFORE", "ANTE")),
        ),
        3 => (
            tr3(
                "CLÍMAX · SELO QUEBRADO",
                "CLIMAX · SHATTERED SEAL",
                "CLÍMAX · SELLO ROTO",
            )
            .to_string(),
            format!(
                "{}: {}",
                tr3("DESPERTAR", "AWAKENING", "DESPERTAR"),
                phase_upper(id, 2)
            ),
        ),
        4 => (
            tr3(
                "CLÍMAX CÓSMICO · DUELO DAS ERAS",
                "COSMIC CLIMAX · DUEL OF AGES",
                "CLÍMAX CÓSMICO · DUELO DE LAS ERAS",
            )
            .to_string(),
            format!(
                "{}: {}",
                tr3("DESPERTAR", "AWAKENING", "DESPERTAR"),
                phase_upper(id, 3)
            ),
        ),
        AUDIENCE => (
            format!(
                "{} · {}",
                tr3("PENÚLTIMO ATO", "SECOND TO LAST ACT", "PENÚLTIMO ACTO"),
                trial_arena_upper(id, phases(id) - 1)
            ),
            format!(
                "{} {name}",
                tr3("AUDIÊNCIA COM", "AN AUDIENCE WITH", "AUDIENCIA CON")
            ),
        ),
        21 => (
            format!(
                "{} · {}",
                tr3("ATO DERRADEIRO", "THE LAST ACT", "ÚLTIMO ACTO"),
                trial_arena_upper(id, phases(id))
            ),
            format!(
                "{}: {}",
                tr3("DESPERTAR", "AWAKENING", "DESPERTAR"),
                phase_upper(id, phases(id))
            ),
        ),
        5 if id == "oboro" => (
            tr3(
                "O GOLPE DECISIVO · A QUEDA DO ECLIPSE",
                "THE DECISIVE BLOW · FALL OF THE ECLIPSE",
                "EL GOLPE DECISIVO · LA CAÍDA DEL ECLIPSE",
            )
            .to_string(),
            tr3(
                "A DERROTA DO SOBERANO DA TORMENTA",
                "THE DEFEAT OF THE STORM SOVEREIGN",
                "LA DERROTA DEL SOBERANO DE LA TORMENTA",
            )
            .to_string(),
        ),
        5 => (
            tr3("O GOLPE DECISIVO", "THE DECISIVE BLOW", "EL GOLPE DECISIVO").to_string(),
            format!("{} {name}", tr3("A QUEDA DE", "THE FALL OF", "LA CAÍDA DE")),
        ),
        7 => (
            tr3(
                "ATO FINAL · REFORÇO",
                "FINAL ACT · REINFORCEMENT",
                "ACTO FINAL · REFUERZO",
            )
            .to_string(),
            format!(
                "{hero} {}",
                tr3(
                    "NÃO LUTA SEM COMPANHIA",
                    "DOES NOT FIGHT ALONE",
                    "NO LUCHA SOLO"
                )
            ),
        ),
        10 => (
            tr3("ENCONTRO DE ROTA", "ROUTE ENCOUNTER", "ENCUENTRO DE RUTA").to_string(),
            format!("{} {name}", tr3("DIANTE DE", "BEFORE", "ANTE")),
        ),
        _ => (
            tr3("EPÍLOGO · ALVORADA", "EPILOGUE · DAWN", "EPÍLOGO · ALBA").to_string(),
            format!(
                "{} {hero}",
                tr3("A LENDA DE", "THE LEGEND OF", "LA LEYENDA DE")
            ),
        ),
    }
}

pub fn speaker(form: usize, boss: &str, boss_name: &str) -> String {
    let name = boss_name.to_uppercase();
    if form >= 2 {
        if let Some(phase) = phase_name(boss, form) {
            return format!("{name} · {}", phase.shown().to_uppercase());
        }
    }
    name
}

pub fn tone(boss: &str, form: usize) -> Option<Color> {
    let ink = match (crate::boss::rite(boss, form), form) {
        (Some(Rite::Caldera), _) => "#ff8a2b",
        (Some(Rite::Deck), _) => "#3df0b8",
        (Some(Rite::Court), _) => "#ff5a5f",
        (Some(Rite::Throne), _) => "#ffb640",
        (Some(Rite::Whiteout), _) => "#9fe8ff",
        (Some(Rite::Moonless), _) => "#c9b4ff",
        (Some(Rite::Mirage), _) => "#ffb3cb",
        (Some(Rite::Toll), _) => "#ffd07a",
        (Some(Rite::Bloom), _) => "#ff9fd0",
        (_, 4) => "#4fe3d2",
        (_, 3) => "#00f0ff",
        (_, 2) => "#ffbe3d",
        _ => return None,
    };
    Some(hex(ink))
}

pub fn card(kind: u8, hero: &str, boss: &str, boss_name: &str, ally: &str) -> (String, String) {
    let boss_name = boss_name.to_uppercase();
    let id = clean_id(boss);
    match kind {
        0 => (
            tr3(
                "TORNEIO DO ECLIPSE ESCARLATE",
                "SCARLET ECLIPSE TOURNAMENT",
                "TORNEO DEL ECLIPSE ESCARLATA",
            )
            .to_string(),
            hero.to_uppercase(),
        ),
        3 => (phase_upper(id, 2), boss_name),
        4 => (phase_upper(id, 3), boss_name),
        21 => (phase_upper(id, phases(id)), boss_name),
        AUDIENCE => (phase_upper(id, phases(id) - 1), boss_name),
        7 => (
            ally.to_uppercase(),
            tr3("ENTRA NA LUTA", "JOINS THE FIGHT", "ENTRA EN LA LUCHA").to_string(),
        ),
        2 => (
            tr3("A ALVORADA CHEGOU", "DAWN HAS COME", "LLEGÓ EL ALBA").to_string(),
            hero.to_uppercase(),
        ),
        _ => (
            stage_names::shown(final_arena(id, 1).name).to_uppercase(),
            boss_name,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boss::FINAL_BOSSES;

    #[test]
    fn each_boss_is_announced_by_name_and_place() {
        for boss in FINAL_BOSSES {
            let name = boss.to_uppercase();
            let (_, first) = chapter_title(1, "Kaito", boss, boss);
            assert!(first.contains(&name), "scene 1 of {boss} says {first}");
            let (_, last) = chapter_title(5, "Kaito", boss, boss);
            assert!(
                last.contains(&name) || boss == "oboro",
                "scene 5 of {boss} says {last}"
            );
            if boss != "oboro" {
                assert_ne!(
                    card(1, "Kaito", boss, boss, "").0,
                    card(1, "Kaito", "oboro", "oboro", "").0
                );
            }
        }
    }

    #[test]
    fn the_speaker_shows_the_phase_name_for_multi_phase_bosses() {
        let line = speaker(2, "suzume", "Suzume");
        assert!(line.contains("SUZUME"));
        assert!(line.len() > "SUZUME".len());
        assert_eq!(speaker(1, "suzume", "Suzume"), "SUZUME");
    }
}

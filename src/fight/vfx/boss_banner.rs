use crate::i18n::{fighter_lines, tr3};
use ume_engine::fighter::Fighter;

const FIRST_CHALLENGE_FORM: u8 = 2;
const CLIMAX_FORM: u8 = 3;

pub(super) fn title(form: u8) -> (&'static str, [f32; 3]) {
    if form >= CLIMAX_FORM {
        return (tr3("CLÍMAX SUPREMO", "SUPREME CLIMAX", "CLÍMAX SUPREMO"), [0.15, 0.92, 1.0]);
    }
    if form >= FIRST_CHALLENGE_FORM {
        return (tr3("DESAFIO FINAL", "FINAL CHALLENGE", "DESAFÍO FINAL"), [1.0, 0.78, 0.22]);
    }
    (tr3("CHEFE FINAL", "FINAL BOSS", "JEFE FINAL"), [1.0, 0.15, 0.3])
}

pub(super) fn name_line(boss: &Fighter) -> String {
    let name = boss.def.display_name.to_uppercase();
    let form = fighter_lines::shown(boss.active_form_name()).to_uppercase();
    if boss.form < FIRST_CHALLENGE_FORM || form.is_empty() {
        return name;
    }
    format!("{name} · {form}")
}

pub(super) fn form_line(boss: &Fighter) -> String {
    let rank = if boss.form >= CLIMAX_FORM {
        tr3("FORMA SUPREMA DE", "SUPREME FORM OF", "FORMA SUPREMA DE")
    } else {
        tr3("FORMA FINAL DE", "FINAL FORM OF", "FORMA FINAL DE")
    };
    format!("{rank} {}", boss.def.display_name.to_uppercase())
}

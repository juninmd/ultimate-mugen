use super::store::{affinity, Record};
use crate::i18n::{fill, tr3};

fn names<'a>(hero: &'a str, rival: &'a str) -> [(&'a str, &'a str); 2] {
    [("hero", hero), ("boss", rival)]
}

pub fn consequence_line(record: &Record, hero_won: bool, hero: &str, rival: &str) -> String {
    let n = names(hero, rival);
    if hero_won && record.vow > 0 {
        return fill(
            tr3(
                "A dívida foi paga. {boss} reconhece {hero} e jura um pacto de apoio na próxima encruzilhada.",
                "The debt is paid. {boss} acknowledges {hero} and swears a vow of support at the next crossroads.",
                "La deuda está saldada. {boss} reconoce a {hero} y jura un pacto de apoyo en la próxima encrucijada.",
            ),
            &n,
        );
    }
    if hero_won {
        return fill(
            tr3(
                "A vitória de {hero} encerra o duelo, mas {boss} guarda o nome para a próxima volta.",
                "{hero}'s win ends the duel, but {boss} keeps the name for the next round.",
                "La victoria de {hero} cierra el duelo, pero {boss} guarda el nombre para la próxima vuelta.",
            ),
            &n,
        );
    }
    fill(
        tr3(
            "A derrota deixa uma dívida aberta: {boss} vai voltar para cobrar a revanche de {hero}.",
            "Defeat leaves an open debt: {boss} will return to claim a rematch from {hero}.",
            "La derrota deja una deuda abierta: {boss} volverá a cobrar la revancha de {hero}.",
        ),
        &n,
    )
}

pub fn debt_intro(hero: &str, rival: &str) -> String {
    let n = names(hero, rival);
    fill(
        tr3(
            "Você não escapou da última vez, {hero}. Vim cobrar aquela revanche.",
            "You didn't escape last time, {hero}. I came to collect that rematch.",
            "No escapaste la última vez, {hero}. Vine a cobrar esa revancha.",
        ),
        &n,
    )
}

pub fn debt_reply(hero: &str, rival: &str) -> String {
    let n = names(hero, rival);
    fill(
        tr3(
            "Então acerte as contas, {boss}. Desta vez eu fecho essa história.",
            "Then settle it, {boss}. This time I close this story.",
            "Entonces ajusta cuentas, {boss}. Esta vez cierro esta historia.",
        ),
        &n,
    )
}

pub fn vow_line(hero: &str, rival: &str) -> String {
    let n = names(hero, rival);
    fill(
        tr3(
            "{boss} cumpriu o pacto: \"Quando {hero} chamar, minha lâmina entra na luta.\"",
            "{boss} kept the vow: \"When {hero} calls, my blade enters the fight.\"",
            "{boss} cumplió el pacto: \"Cuando {hero} llame, mi espada entrará en la lucha.\"",
        ),
        &n,
    )
}

pub fn affinity_fill(record: &Record) -> usize {
    ((affinity(record) + 6) as usize).min(12)
}

pub fn affinity_label(record: &Record) -> &'static str {
    let score = affinity(record);
    if score >= 4 {
        tr3("vínculo de aço", "steel bond", "vínculo de acero")
    } else if score >= 1 {
        tr3("respeito em alta", "rising respect", "respeto en alza")
    } else if score <= -4 {
        tr3("rivalidade feroz", "fierce rivalry", "rivalidad feroz")
    } else if score <= -1 {
        tr3("faísca de revanche", "rematch spark", "chispa de revancha")
    } else {
        tr3(
            "equilíbrio instável",
            "uneasy balance",
            "equilibrio inestable",
        )
    }
}

pub fn affinity_meter(record: &Record) -> String {
    let filled = affinity_fill(record);
    let mut bar = String::from("[");
    for i in 0..12 {
        bar.push(if i < filled { '#' } else { '-' });
    }
    bar.push(']');
    format!("{bar} {}", affinity_label(record))
}

pub fn rematch_chapter_title() -> &'static str {
    tr3(
        "A Dívida da Revanche",
        "The Rematch Debt",
        "La Deuda de la Revancha",
    )
}

pub fn rematch_chapter_subtitle() -> &'static str {
    tr3(
        "Uma derrota antiga bate à porta do acampamento.",
        "An old defeat knocks on the camp door.",
        "Una derrota antigua llama a la puerta del campamento.",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modes::rivalry::store::{Bond, Record};

    fn rec(debt: u8, vow: u8, wins: u8, losses: u8, bond: Bond) -> Record {
        Record {
            hero: "k".into(),
            rival: "a".into(),
            meetings: 2,
            wins,
            losses,
            bond,
            debt,
            vow,
        }
    }

    #[test]
    fn debt_loss_promises_rematch() {
        let line = consequence_line(&rec(1, 0, 0, 1, Bond::Neutral), false, "Kaito", "Akio");
        assert!(line.contains("Akio"));
        assert!(
            line.to_lowercase().contains("rematch") || line.to_lowercase().contains("revanche")
        );
    }

    #[test]
    fn vow_win_names_support() {
        let line = consequence_line(&rec(0, 1, 2, 0, Bond::Respect), true, "Kaito", "Akio");
        assert!(line.contains("Akio"));
        assert!(
            line.to_lowercase().contains("vow")
                || line.to_lowercase().contains("pacto")
                || line.to_lowercase().contains("jura")
        );
    }

    #[test]
    fn affinity_meter_reflects_score() {
        let low = affinity_meter(&rec(2, 0, 0, 3, Bond::Grudge));
        let high = affinity_meter(&rec(0, 2, 3, 0, Bond::Respect));
        assert!(low.contains('['));
        assert!(high.contains('['));
        assert_ne!(low, high);
    }

    #[test]
    fn debt_ambush_lines_name_both_fighters() {
        let taunt = debt_intro("Kaito", "Akio");
        let reply = debt_reply("Kaito", "Akio");
        assert!(taunt.contains("Kaito"));
        assert!(
            taunt.to_lowercase().contains("rematch") || taunt.to_lowercase().contains("revanche")
        );
        assert!(reply.contains("Akio"));
        assert!(!taunt.contains("{hero}") && !reply.contains("{boss}"));
    }

    #[test]
    fn rematch_chapter_copy_is_localized() {
        assert!(!rematch_chapter_title().trim().is_empty());
        assert!(!rematch_chapter_subtitle().trim().is_empty());
    }
}

use super::{pg, Page};
use crate::i18n::tr3;
use crate::modes::rivalry;

fn fill(template: &str, pairs: &[(&str, &str)]) -> String {
    crate::i18n::fill(template, pairs)
}

pub(super) fn encounter(hero_id: &str, rival_id: &str) -> Option<crate::boss::story::RivalEncounter> {
    let clean = crate::boss::clean_id(rival_id);
    crate::boss::story::encounters(hero_id).iter().find(|encounter| encounter.rival == clean).copied()
}

pub(super) fn script(hero_id: &str, hero: &str, rival_id: &str, rival_name: &str) -> Vec<Page> {
    let names = [("hero", hero), ("boss", rival_name)];
    let rival_clean = crate::boss::clean_id(rival_id);
    let hero_clean = crate::boss::clean_id(hero_id);
    let record = rivalry::record_for(&hero_clean, &rival_clean);
    let (taunt, reply, narrator) = if record.meetings == 0 {
        let encounter = encounter(hero_id, rival_id);
        let taunt = encounter.map_or_else(
            || {
                fill(
                    tr3(
                        "Você não passa de mim, {hero}. Desista enquanto ainda está de pé.",
                        "You're not getting past me, {hero}. Give up while you're still standing.",
                        "No pasarás de mí, {hero}. Ríndete mientras sigues de pie.",
                    ),
                    &names,
                )
            },
            |encounter| encounter.taunt.filled(hero, rival_name),
        );
        let reply = encounter.map_or_else(
            || {
                fill(
                    tr3(
                        "Guarde sua confiança. Eu vou abrir caminho com as minhas próprias mãos!",
                        "Keep your confidence. I will carve my way through with my own hands!",
                        "Guarda tu confianza. ¡Me abriré camino con mis propias manos!",
                    ),
                    &names,
                )
            },
            |encounter| encounter.reply.filled(hero, rival_name),
        );
        let narrator = fill(
            tr3(
                "O confronto começa antes mesmo do primeiro golpe.",
                "The clash begins before the first blow is even thrown.",
                "El enfrentamiento comienza antes del primer golpe.",
            ),
            &names,
        );
        (taunt, reply, narrator)
    } else if record.debt > 0 {
        (
            rivalry::vendetta::debt_intro(hero, rival_name),
            rivalry::vendetta::debt_reply(hero, rival_name),
            rivalry::lines::pre_narrator(&record, hero, rival_name),
        )
    } else {
        (
            rivalry::lines::pre_taunt(&record, hero, rival_name),
            rivalry::lines::pre_reply(&record, hero, rival_name),
            rivalry::lines::pre_narrator(&record, hero, rival_name),
        )
    };
    vec![
        pg(0, fill(tr3("Um rival bloqueia o caminho de {hero}: {boss}.", "A rival blocks {hero}'s path: {boss}.", "Un rival bloquea el camino de {hero}: {boss}."), &names)),
        pg(2, taunt),
        pg(1, reply),
        pg(0, narrator),
    ]
}

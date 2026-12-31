use super::store::{Bond, Record};
use crate::i18n::{fill, tr3};

fn names<'a>(hero: &'a str, rival: &'a str) -> [(&'a str, &'a str); 2] {
    [("hero", hero), ("boss", rival)]
}

pub fn post_reaction(record: &Record, hero_won: bool, hero: &str, rival: &str) -> String {
    let n = names(hero, rival);
    match (hero_won, record.bond) {
        (true, Bond::Respect) => fill(
            tr3(
                "Você me superou de novo, {hero}... e isso só me faz querer te alcançar.",
                "You surpassed me again, {hero}... and that only makes me want to catch up.",
                "Me superaste de nuevo, {hero}... y eso solo me hace querer alcanzarte.",
            ),
            &n,
        ),
        (true, Bond::Grudge) => fill(
            tr3(
                "Droga, {hero}! Comemore hoje — porque eu vou treinar até virar esse placar.",
                "Damn it, {hero}! Celebrate today — because I'll train until I turn this around.",
                "¡Maldición, {hero}! Celebra hoy — porque entrenaré hasta darle vuelta a esto.",
            ),
            &n,
        ),
        (true, Bond::Neutral) => fill(
            tr3(
                "Você venceu desta vez, {hero}. Não vou esquecer esse golpe.",
                "You won this time, {hero}. I won't forget that hit.",
                "Ganaste esta vez, {hero}. No olvidaré ese golpe.",
            ),
            &n,
        ),
        (false, Bond::Respect) => fill(
            tr3(
                "Levante-se, {hero}. Eu sei que você volta mais forte — e eu estarei esperando.",
                "Get up, {hero}. I know you'll come back stronger — and I'll be waiting.",
                "Levántate, {hero}. Sé que volverás más fuerte — y estaré esperando.",
            ),
            &n,
        ),
        (false, Bond::Grudge) => fill(
            tr3(
                "Viu só, {hero}? Ficar no meu caminho tem preço. Tente de novo se tiver coragem.",
                "See, {hero}? Standing in my way has a price. Try again if you have the nerve.",
                "¿Ves, {hero}? Cruzarte en mi camino tiene un precio. Inténtalo de nuevo si te atreves.",
            ),
            &n,
        ),
        (false, Bond::Neutral) => fill(
            tr3(
                "Hoje foi meu dia, {hero}. Mas o caminho até Oboro não acaba aqui pra você.",
                "Today was my day, {hero}. But the road to Oboro doesn't end here for you.",
                "Hoy fue mi día, {hero}. Pero el camino a Oboro no termina aquí para ti.",
            ),
            &n,
        ),
    }
}

pub fn post_prompt(hero: &str, rival: &str) -> String {
    let n = names(hero, rival);
    fill(
        tr3(
            "O duelo termina, mas o vínculo entre {hero} e {boss} ainda será definido.",
            "The duel ends, but the bond between {hero} and {boss} is still being defined.",
            "El duelo termina, pero el vínculo entre {hero} y {boss} aún se está definiendo.",
        ),
        &n,
    )
}

pub fn choice_respect() -> &'static str {
    tr3("Respeitar", "Show respect", "Respetar")
}

pub fn choice_defy() -> &'static str {
    tr3("Provocar", "Defy", "Provocar")
}

pub fn choice_silent() -> &'static str {
    tr3("Seguir em silêncio", "Stay silent", "Seguir en silencio")
}

pub fn post_closing(bond: Bond, hero: &str, rival: &str) -> String {
    let n = names(hero, rival);
    match bond {
        Bond::Respect => fill(
            tr3(
                "Entre {hero} e {boss} nasce um respeito que nem a derrota apaga.",
                "Between {hero} and {boss}, a respect forms that not even defeat can erase.",
                "Entre {hero} y {boss} nace un respeto que ni la derrota puede borrar.",
            ),
            &n,
        ),
        Bond::Grudge => fill(
            tr3(
                "A promessa fica no ar: {hero} e {boss} ainda vão acertar as contas.",
                "The promise hangs in the air: {hero} and {boss} will settle this again.",
                "La promesa queda en el aire: {hero} y {boss} volverán a ajustar cuentas.",
            ),
            &n,
        ),
        Bond::Neutral => fill(
            tr3(
                "Sem palavras, {hero} segue em frente — mas {boss} não sai da memória.",
                "Without words, {hero} moves on — but {boss} won't be forgotten.",
                "Sin palabras, {hero} sigue adelante — pero {boss} no será olvidado.",
            ),
            &n,
        ),
    }
}

pub fn ending_line(record: &Record, hero: &str, rival: &str) -> String {
    let n = names(hero, rival);
    match record.bond {
        Bond::Respect => fill(
            tr3(
                "No fim da jornada, {hero} carrega também o respeito de {boss} — prova de que rivalidade pode virar legado.",
                "At journey's end, {hero} also carries {boss}'s respect — proof that rivalry can become legacy.",
                "Al final del viaje, {hero} también lleva el respeto de {boss} — prueba de que la rivalidad puede volverse legado.",
            ),
            &n,
        ),
        Bond::Grudge => fill(
            tr3(
                "Mesmo com o Eclipse superado, o nome de {boss} ainda ecoa como uma promessa de revanche para {hero}.",
                "Even with the Eclipse overcome, {boss}'s name still echoes as a promise of rematch for {hero}.",
                "Incluso con el Eclipse superado, el nombre de {boss} aún resuena como promesa de revancha para {hero}.",
            ),
            &n,
        ),
        Bond::Neutral => fill(
            tr3(
                "Entre as cicatrizes da jornada, {hero} lembra de {boss} — um rival que ajudou a forjar a vitória.",
                "Among the journey's scars, {hero} remembers {boss} — a rival who helped forge the victory.",
                "Entre las cicatrices del viaje, {hero} recuerda a {boss} — un rival que ayudó a forjar la victoria.",
            ),
            &n,
        ),
    }
}

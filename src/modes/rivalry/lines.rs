use super::store::{Bond, Record};
use crate::i18n::{fill, tr3};

fn names<'a>(hero: &'a str, rival: &'a str) -> [(&'a str, &'a str); 2] {
    [("hero", hero), ("boss", rival)]
}

pub fn pre_taunt(record: &Record, hero: &str, rival: &str) -> String {
    let n = names(hero, rival);
    if record.meetings == 0 {
        return fill(
            tr3(
                "Então é você no meu caminho, {hero}. Vamos ver se a fama aguenta o primeiro golpe.",
                "So you're the one in my way, {hero}. Let's see if the hype survives the first hit.",
                "Así que tú eres quien bloquea mi camino, {hero}. Veamos si la fama aguenta el primer golpe.",
            ),
            &n,
        );
    }
    match record.bond {
        Bond::Grudge => fill(
            tr3(
                "Você voltou, {hero}. Desta vez eu não deixo nenhuma dívida em aberto.",
                "You came back, {hero}. This time I leave no debt unsettled.",
                "Volviste, {hero}. Esta vez no dejo ninguna deuda pendiente.",
            ),
            &n,
        ),
        Bond::Respect if record.losses > record.wins => fill(
            tr3(
                "Eu te devo uma, {hero}. Respeito não apaga a conta — vamos acertar isso.",
                "I owe you one, {hero}. Respect doesn't erase the score — let's settle it.",
                "Te debo una, {hero}. El respeto no borra la cuenta — vamos a saldarla.",
            ),
            &n,
        ),
        Bond::Respect => fill(
            tr3(
                "Bom te ver de novo, {hero}. Mostre o quanto cresceu desde o nosso último combate.",
                "Good to see you again, {hero}. Show me how much you've grown since our last fight.",
                "Qué bueno verte de nuevo, {hero}. Muéstrame cuánto creciste desde nuestro último combate.",
            ),
            &n,
        ),
        Bond::Neutral if record.wins > record.losses => fill(
            tr3(
                "Você já me derrubou antes, {hero}. Não espere que eu cometa o mesmo erro.",
                "You've knocked me down before, {hero}. Don't expect me to make the same mistake.",
                "Ya me derribaste antes, {hero}. No esperes que cometa el mismo error.",
            ),
            &n,
        ),
        Bond::Neutral if record.losses > record.wins => fill(
            tr3(
                "Da última vez eu te venci, {hero}. Prove que foi só falta de sorte.",
                "I beat you last time, {hero}. Prove it wasn't just bad luck.",
                "La última vez te vencí, {hero}. Demuestra que no fue solo mala suerte.",
            ),
            &n,
        ),
        Bond::Neutral => fill(
            tr3(
                "Nosso placar ainda está em aberto, {hero}. Hoje alguém vai sair na frente.",
                "Our score is still open, {hero}. Today someone takes the lead.",
                "Nuestro marcador sigue abierto, {hero}. Hoy alguien tomará la ventaja.",
            ),
            &n,
        ),
    }
}

pub fn pre_reply(record: &Record, hero: &str, rival: &str) -> String {
    let n = names(hero, rival);
    if record.meetings == 0 {
        return fill(
            tr3(
                "Se você é o muro no meu caminho, {boss}, então eu vou aprender seu nome na marra.",
                "If you're the wall in my path, {boss}, then I'll learn your name the hard way.",
                "Si eres el muro en mi camino, {boss}, entonces aprenderé tu nombre a golpes.",
            ),
            &n,
        );
    }
    match record.bond {
        Bond::Grudge => fill(
            tr3(
                "Guarde suas palavras, {boss}. O que ficou entre nós se resolve agora.",
                "Save your words, {boss}. What stands between us gets settled now.",
                "Guarda tus palabras, {boss}. Lo que quedó entre nosotros se resuelve ahora.",
            ),
            &n,
        ),
        Bond::Respect => fill(
            tr3(
                "Eu também não esqueci, {boss}. Vamos ver quem leva a próxima.",
                "I haven't forgotten either, {boss}. Let's see who takes the next one.",
                "Yo tampoco lo olvidé, {boss}. Veamos quién se lleva la próxima.",
            ),
            &n,
        ),
        Bond::Neutral => fill(
            tr3(
                "Sem promessas, {boss}. Só o nosso melhor, aqui e agora.",
                "No promises, {boss}. Just our best, here and now.",
                "Sin promesas, {boss}. Solo lo mejor de ambos, aquí y ahora.",
            ),
            &n,
        ),
    }
}

pub fn pre_narrator(record: &Record, hero: &str, rival: &str) -> String {
    let n = names(hero, rival);
    if record.meetings == 0 {
        return fill(
            tr3(
                "Pela primeira vez, {hero} e {boss} cruzam os punhos — uma rivalidade nasce.",
                "For the first time, {hero} and {boss} cross fists — a rivalry is born.",
                "Por primera vez, {hero} y {boss} cruzan puños — nace una rivalidad.",
            ),
            &n,
        );
    }
    match record.bond {
        Bond::Respect => fill(
            tr3(
                "O reencontro entre {hero} e {boss} carrega respeito — e uma conta a acertar.",
                "The rematch between {hero} and {boss} carries respect — and a score to settle.",
                "El reencuentro entre {hero} y {boss} trae respeto — y una cuenta pendiente.",
            ),
            &n,
        ),
        Bond::Grudge => fill(
            tr3(
                "A rivalidade entre {hero} e {boss} voltou mais afiada do que nunca.",
                "The rivalry between {hero} and {boss} returns sharper than ever.",
                "La rivalidad entre {hero} y {boss} vuelve más afilada que nunca.",
            ),
            &n,
        ),
        Bond::Neutral => fill(
            tr3(
                "{hero} e {boss} se reencontram. O passado pesa, mas o próximo golpe pesa mais.",
                "{hero} and {boss} meet again. The past weighs heavy, but the next blow weighs more.",
                "{hero} y {boss} se reencuentran. El pasado pesa, pero el próximo golpe pesa más.",
            ),
            &n,
        ),
    }
}

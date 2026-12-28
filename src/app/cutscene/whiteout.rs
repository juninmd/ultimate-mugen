use super::story::clean_id;
use super::{pg, Page};
use crate::i18n::cutscene_lines::fill;

pub(super) fn script(hero_id: &str, boss: &str) -> Vec<Page> {
    let vow = match clean_id(hero_id) {
        "garan" => "Eu já queimei este reino uma vez. A segunda vai ser mais fácil.",
        "marlow" => "Frio? Já dormi amarrado num mastro no meio do ártico!",
        "kaname" => "Conheço o inverno desde criança. Ele também se curva diante de uma chama.",
        _ => "Então eu levo o fogo até você. Um golpe de cada vez.",
    };
    vec![
        pg(0, fill("O salão da coroa glacial se parte. {boss} abre os braços, e a aurora inteira desce em forma de nevasca.", "", boss)),
        pg(2, "Você derreteu a minha coroa. Então eu serei o próprio inverno."),
        pg(0, "Uma corte branca cresce do gelo. Entre as muralhas, só três fogueiras continuam acesas."),
        pg(2, "Ajoelhe-se diante da Imperatriz da Nevasca! Mãos frias jamais tocarão o meu manto!"),
        pg(1, vow),
        pg(0, "Fique perto de uma fogueira até os punhos pegarem fogo e golpeie o manto antes que o calor acabe. O vendaval apaga as chamas: ataque a fogueira para reacender. Parado no frio, você congela."),
        pg(2, "Que a última coisa que você ouça seja o silêncio da neve."),
    ]
}

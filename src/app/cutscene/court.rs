use super::story::clean_id;
use super::{pg, Page};
use crate::i18n::cutscene_lines::fill;

pub(super) fn script(hero_id: &str, boss: &str) -> Vec<Page> {
    let vow = match clean_id(hero_id) {
        "sylene" => "Reis que lutam sentados costumam cair junto com a cadeira.",
        "marlow" => "Uma tripulação inteira contra um só? Isso é quase justo... para eles!",
        "bruno" => "Pode mandar todo mundo! Eu almocei bem hoje!",
        _ => "Então eu vou passar por todos eles, até você ter que se levantar.",
    };
    vec![
        pg(0, fill("{boss} recua, limpa o sangue do rosto e estala os dedos. As portas do fundo do salão se abrem.", "", boss)),
        pg(2, "Já me diverti o bastante com as minhas próprias mãos. Um príncipe não corre atrás de plebeus."),
        pg(0, fill("Lá no fundo, no alto da escadaria, {boss} se senta no trono de ferro para assistir.", "", boss)),
        pg(2, "Guardas! Tragam essa cabeça até o meu trono. E não tenham pressa... eu quero ver."),
        pg(1, vow),
        pg(0, "A guarda vem em ondas e ataca de todos os lados. Os golpes dela tiram vida, mas não param você: continue batendo. Atraia o grupo para baixo de um lustre e bata na corda para derrubá-lo em cima deles."),
        pg(2, "Comecem."),
    ]
}

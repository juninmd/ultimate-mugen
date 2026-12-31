use super::story::clean_id;
use super::{pg, Page};
use crate::i18n::cutscene_lines::fill;

pub(super) fn script(hero_id: &str, boss: &str) -> Vec<Page> {
    let vow = match clean_id(hero_id) {
        "bruno" => "Só boxe? Agora sim você está lutando na minha casa!",
        "kaname" | "shion" | "byakuren" => {
            "Lâmina, vento ou deus, tanto faz. Eu só preciso chegar perto o bastante."
        }
        "jin" | "garan" => "Você tirou o meu fogo da luta. Não tirou os meus punhos!",
        _ => "Punhos e pernas, então. Foi assim que eu comecei, e é assim que isso termina.",
    };
    vec![
        pg(0, fill("O vazio primordial se parte. Há um instante de silêncio, e então o vento começa a girar em torno do corpo caído de {boss}.", "", boss)),
        pg(2, "A lua, o sol, o vazio... eram só cascas. Você acaba de quebrar a última que ainda me prendia a um corpo."),
        pg(0, "O céu inteiro desaba em espiral. Portões e colunas são arrancados do chão, e do salão só resta o olho do furacão."),
        pg(2, "Eu sou a tormenta! Magia, energia, técnicas secretas... nada disso fere o vento. Venha com as mãos nuas!"),
        pg(1, vow),
        pg(0, "Os para-raios se acendem antes de cada golpe do céu. Pule quando o chão faiscar, abaixe quando o vento cortar, corra quando as nuvens brilharem."),
        pg(2, "Cinco golpes. É tudo o que eu concedo antes de varrer você do meu céu!"),
    ]
}

use super::story::clean_id;
use super::{pg, Page};
use crate::i18n::cutscene_lines::fill;

pub(super) fn script(hero_id: &str, boss: &str) -> Vec<Page> {
    let vow = match clean_id(hero_id) {
        "shion" => "Conheço todos os seus truques, Suzume. A sua sombra sempre foi honesta.",
        "bruno" => "Quatro de você? Finalmente uma briga justa!",
        "sylene" => "O gelo também reflete. Aprendi cedo a não confiar em reflexos.",
        _ => "Não preciso adivinhar. Só preciso olhar para a água.",
    };
    vec![
        pg(0, fill("O lótus se fecha sobre o templo. Quando se abre de novo, há quatro de {boss}.", "", boss)),
        pg(2, "O último selo não guardava uma técnica. Guardava um jardim."),
        pg(0, "Um lago imóvel se estende ao amanhecer, cercado de espelhos. A água não sabe mentir."),
        pg(2, "Curve-se à Dama dos Mil Espelhos! Escolha bem qual de mim você quer ferir!"),
        pg(1, vow),
        pg(0, "Só a verdadeira tem reflexo no lago: é nela que você deve bater. Uma imagem golpeada explode em estilhaços. Na dúvida, ataque uma lanterna de pedra: a luz revela a verdade por alguns segundos."),
        pg(2, "Olhe bem para mim. Para qual delas, aliás?"),
    ]
}

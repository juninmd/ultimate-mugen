use super::story::clean_id;
use super::{pg, Page};
use crate::i18n::cutscene_lines::fill;

pub(super) fn script(hero_id: &str, boss: &str) -> Vec<Page> {
    let vow = match clean_id(hero_id) {
        "jin" => "Fogo contra fogo não resolve nada. Então eu vou usar o fogo da sua própria casa!",
        "marlow" => {
            "Já afundei navios maiores que você, demônio. Basta escolher onde a onda quebra!"
        }
        "sylene" => "Toda pedra quente racha quando o choque vem do lugar certo.",
        _ => "Se nada do que eu tenho fere você, vou usar o que está debaixo dos seus pés.",
    };
    vec![
        pg(0, fill("O Portão das Cinzas desaba. {boss} cai de joelhos, e a rocha inteira cede sob o peso dele.", "", boss)),
        pg(2, "Você quebrou meus chifres de guerra... mas esqueceu em cima de quê este portão foi construído."),
        pg(0, "O chão despenca até a garganta do vulcão. Lá embaixo, acorrentado, bate um coração de magma do tamanho de uma fortaleza."),
        pg(2, "Mil anos acorrentado a ele! Agora o sangue dele é o meu! Bata, corte, queime... esta pele não sente mais nada!"),
        pg(1, vow),
        pg(0, "Os respiros do chão fervem antes de explodir. Pule a onda de lava, abaixe quando o ar queimar e atraia o titã para cima do gêiser."),
        pg(2, "Fique parado, inseto. Eu vou até você!"),
    ]
}

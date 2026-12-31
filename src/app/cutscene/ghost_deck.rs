use super::story::clean_id;
use super::{pg, Page};
use crate::i18n::cutscene_lines::fill;

pub(super) fn script(hero_id: &str, boss: &str) -> Vec<Page> {
    let vow = match clean_id(hero_id) {
        "garan" => "Eu devoro demônios no café da manhã. Um polvo não vai fazer falta.",
        "bruno" => "Nunca treinei tiro ao alvo, mas um alvo desse tamanho até eu acerto!",
        "sylene" => "O mar inteiro congela quando a artilharia certa fala primeiro.",
        _ => {
            "Se os meus golpes atravessam você, os canhões do seu próprio navio não vão atravessar."
        }
    };
    vec![
        pg(0, fill("O convés se parte ao meio. {boss} afunda rindo, e o mar fica quieto demais.", "", boss)),
        pg(2, "Um capitão afunda com o navio... mas quem disse que o navio afunda sozinho?"),
        pg(0, "Das profundezas sobe um navio fantasma nos braços do kraken, com os canhões ainda carregados há duzentos anos."),
        pg(2, "Agora eu sou a maré! Seus golpes passam por mim como chuva no oceano!"),
        pg(1, vow),
        pg(0, "Pule a onda que varre o convés, abaixe quando o mastro girar e fuja dos tentáculos. Bata em um canhão com a luz verde para dispará-lo no capitão."),
        pg(2, "Todos a bordo! A última viagem é só de ida."),
    ]
}

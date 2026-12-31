use super::story::clean_id;
use super::{pg, Page};
use crate::i18n::cutscene_lines::fill;

pub(super) fn script(hero_id: &str, boss: &str) -> Vec<Page> {
    let vow = match clean_id(hero_id) {
        "kaname" | "sylene" => {
            "Esperei o inverno inteiro para ver esta primavera, Byakuren. Ela termina hoje."
        }
        "marlow" => "Já atravessei tempestades piores com metade do navio!",
        "garan" => "Flores também queimam, nobre.",
        _ => "Toda tempestade tem um centro calmo. É lá que eu vou te esperar.",
    };
    vec![
        pg(0, fill("A lâmina branca se quebra nas mãos de {boss}. Nenhum pedaço chega ao chão: todos viram pétalas.", "", boss)),
        pg(2, "Você cortou a minha espada. Agora procure por ela em mil lugares."),
        pg(0, "Uma cerejeira antiga floresce de uma só vez, e uma tempestade de lâminas cor-de-rosa cobre o mundo."),
        pg(2, "Mil pétalas, mil lâminas. Só há silêncio no olho, e ele também é meu!"),
        pg(1, vow),
        pg(0, "As pétalas o protegem e cortam quem fica fora do olho da tempestade. Golpeie uma cerejeira para trazer o olho até ela. Dentro dele, cada golpe seu arranca pétalas, até não sobrar nenhuma."),
        pg(2, "Dispersem-se."),
    ]
}

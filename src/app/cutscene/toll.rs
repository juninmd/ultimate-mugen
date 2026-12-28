use super::story::clean_id;
use super::{pg, Page};
use crate::i18n::cutscene_lines::fill;

pub(super) fn script(hero_id: &str, boss: &str) -> Vec<Page> {
    let vow = match clean_id(hero_id) {
        "shion" => "Esperei a vida toda por um golpe assim, Kaname. Não vou desperdiçar.",
        "garan" => "Um golpe só? Ótimo, eu nunca precisei de dois!",
        "suzume" => "Eu caço no escuro. Esperar o momento certo é tudo o que eu sei fazer.",
        _ => "Então vou respirar fundo e escutar o sino.",
    };
    vec![
        pg(0, fill("O gelo do santuário se parte em silêncio. {boss} embainha a espada e caminha para o pôr do sol.", "", boss)),
        pg(2, "Basta de estações. Um duelo de verdade cabe inteiro num único golpe."),
        pg(0, "Num campo onde mil espadas foram deixadas de pé, um sino de bronze espera pelo último duelo."),
        pg(2, "Quando o sino tocar, eu cortarei este campo inteiro. Mostre que não vai piscar!"),
        pg(1, vow),
        pg(0, "Nenhum golpe seu o alcança. Golpeie um sino para chamar o duelo e só recue quando o círculo se fechar: defender no último instante apara o corte e abre a guarda dele. Cedo demais só amortece."),
        pg(2, "O sino vai tocar. Respire."),
    ]
}

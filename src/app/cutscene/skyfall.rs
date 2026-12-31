use super::story::clean_id;
use super::{pg, Page};
use crate::i18n::cutscene_lines::fill;

pub(super) fn script(hero_id: &str, boss: &str) -> Vec<Page> {
    let vow = match clean_id(hero_id) {
        "sylene" => {
            "O seu império já queimou a minha casa. Hoje eu assisto ao seu cair, pilar por pilar."
        }
        "marlow" => "Três pilares e uma coroa? Já saqueei palácios com mais segurança que isso!",
        "bruno" => "Demolição? Ah, isso eu sei fazer de olhos fechados!",
        _ => "Então eu não preciso tocar em você. Só preciso derrubar o que segura você.",
    };
    vec![
        pg(0, fill("Sem um guarda de pé, {boss} se levanta do trono. O salão imperial se solta da torre e começa a despencar do céu.", "", boss)),
        pg(2, "Um imperador não se rende. Se a coroa cai, o império cai junto... em cima de você!"),
        pg(0, "Três pilares acendem entre as ruínas, e a estrela rubra se abre lá no alto. Um escudo de luz se fecha em volta do príncipe."),
        pg(2, "Contemple o Imperador da Queda! Enquanto meus pilares estiverem de pé, nenhuma mão plebeia me toca!"),
        pg(1, vow),
        pg(0, "Quebre os três pilares para derrubar o escudo. Corra do laser que desce do céu, pule a onda de choque e abaixe da lança. Se o laser passar por um pilar, ele também racha."),
        pg(2, "Ajoelhe-se enquanto ainda há chão."),
    ]
}

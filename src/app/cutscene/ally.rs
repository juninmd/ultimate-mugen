use super::{pg, Page};
use crate::i18n::cutscene_lines::fill;

pub fn arrival_script(ally_id: &str, hero: &str) -> Vec<Page> {
    let greetings = [
        "Você não vai enfrentar isso sem companhia. Eu cubro a sua retaguarda.",
        "Cheguei na hora boa? Então chega de conversa. Vamos derrubar esse trono!",
        "Agradeça depois da vitória. Agora, olhos na luta.",
    ];
    let pick = ally_id.bytes().map(usize::from).sum::<usize>() % greetings.len();
    vec![
        pg(0, fill("Passos ecoam atrás de {hero}. Alguém atravessou o torneio inteiro só para chegar a tempo.", hero, "")),
        pg(3, greetings[pick]),
        pg(1, "Então vamos juntos. Dois contra o destino é uma conta muito melhor!"),
    ]
}

pub fn farewell_page(hero: &str, ally: &str) -> Page {
    pg(
        0,
        fill(
            "{hero} e {boss} deixam a arena lado a lado, e o mundo aprende os dois nomes.",
            hero,
            ally,
        ),
    )
}

use super::story::clean_id;
use super::{pg, Page};
use crate::i18n::cutscene_lines::fill;

pub(super) fn script(hero_id: &str, boss: &str) -> Vec<Page> {
    let vow = match clean_id(hero_id) {
        "kaito" => "Sombra nenhuma existe sem luz, Shion. É ela que vai entregar você.",
        "suzume" => "Eu danço no escuro desde antes de você empunhar uma espada.",
        "garan" => "Então eu acendo a noite inteira se for preciso!",
        _ => "Se a lua mostra você, é só esperar a lua.",
    };
    vec![
        pg(0, fill("O altar se apaga. {boss} dá um passo para trás e não sobra nada dele além da própria sombra.", "", boss)),
        pg(2, "Você venceu a lâmina. Agora lute contra a noite que a forjou."),
        pg(0, "A lua negra se abre sobre um santuário esquecido. Três feixes de luar vagam entre os espelhos de bronze."),
        pg(2, "Eu sou a Sombra da Lua Negra! Ninguém corta o que não consegue ver!"),
        pg(1, vow),
        pg(0, "Só o luar mostra onde ele está: ataque quando um feixe passar por cima dele. Ou espere o feixe chegar a um espelho e golpeie o espelho: o reflexo prende a sombra. Fora da luz, nenhum golpe acerta."),
        pg(2, "Quando a luz passar, eu já vou estar atrás de você."),
    ]
}

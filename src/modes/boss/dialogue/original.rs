use super::{pg, Page};
use crate::i18n::cutscene_lines::fill;

fn phase_script(boss_id: &str, hero: &str) -> Vec<Page> {
    let hero = hero.to_string();
    let boss = boss_id.to_string();
    match boss_id {
        "garan" => vec![
            pg(0, crate::i18n::fill(crate::i18n::tr3(
                "O oni cambaleia pela primeira vez. As correntes do Portão das Cinzas começam a se romper.",
                "The oni staggers for the first time. The chains of the Gate of Ashes begin to snap.",
                "El oni titubea por primera vez. Las cadenas del Portal de las Cenizas empiezan a romperse.",
            ), &[("hero", &hero), ("boss", &boss)])),
            pg(2, crate::i18n::tr3(
                "Você... me fez ajoelhar? Então quebre a última corrente e veja o que existe do outro lado!",
                "You... made me kneel? Then break the last chain and see what lies on the other side!",
                "¿Tú... me hiciste arrodillar? ¡Entonces rompe la última cadena y mira qué hay al otro lado!",
            )),
            pg(0, crate::i18n::tr3(
                "O céu sobre o vulcão escurece. Chamas violetas e frias despertam sob a cratera.",
                "The sky over the volcano darkens. Cold violet flames awaken beneath the crater.",
                "El cielo sobre el volcán se oscurece. Llamas violetas y frías despiertan bajo el cráter.",
            )),
            pg(2, crate::i18n::tr3(
                "Contemple o ONI LIBERTO! O fogo frio não deixará nem cinzas da sua ousadia!",
                "Behold the UNSEALED ONI! The cold fire will leave not even ashes of your audacity!",
                "¡Contempla al ONI DESATADO! ¡El fuego frío no dejará ni cenizas de tu audacia!",
            )),
            pg(1, crate::i18n::tr3(
                "Se o portão abrir de vez, eu o fecho com as minhas próprias mãos!",
                "If the gate opens for good, I will close it with my own hands!",
                "¡Si el portal se abre del todo, lo cerraré con mis propias manos!",
            )),
            pg(2, crate::i18n::tr3(
                "Queime no abismo infernal, mortal!",
                "Burn in the infernal abyss, mortal!",
                "¡Arde en el abismo infernal, mortal!",
            )),
        ],
        _ => vec![
            pg(0, crate::i18n::fill(crate::i18n::tr3(
                "A armadura imperial racha, mas o príncipe ainda se recusa a cair diante de {hero}.",
                "The imperial armor cracks, but the prince still refuses to fall before {hero}.",
                "La armadura imperial se agrieta, pero el príncipe aún se niega a caer ante {hero}.",
            ), &[("hero", &hero), ("boss", &boss)])),
            pg(2, crate::i18n::tr3(
                "Insolente! Você ousou riscar o brasão da minha casa?",
                "Insolent! You dared scratch the crest of my house?",
                "¡Insolente! ¿Te atreviste a rayar el escudo de mi casa?",
            )),
            pg(0, crate::i18n::tr3(
                "O salão escarlate incendeia com o ki do império extinto. A coroa flutua sobre o trono.",
                "The scarlet hall ignites with the ki of the fallen empire. The crown floats above the throne.",
                "El salón escarlata se incendia con el ki del imperio extinto. La corona flota sobre el trono.",
            )),
            pg(2, crate::i18n::tr3(
                "Erga-se, ASCENSÃO IMPERIAL! Nenhum plebeu tocará esta coroa!",
                "Rise, IMPERIAL ASCENSION! No commoner will touch this crown!",
                "¡Álzate, ASCENSIÓN IMPERIAL! ¡Ningún plebeyo tocará esta corona!",
            )),
            pg(1, crate::i18n::tr3(
                "Sua coroa já perdeu o brilho, príncipe. Agora cai a armadura!",
                "Your crown has already lost its shine, prince. Now the armor falls!",
                "Tu corona ya perdió su brillo, príncipe. ¡Ahora cae la armadura!",
            )),
            pg(2, crate::i18n::tr3(
                "Ajoelhe-se ou seja apagado pela estrela rubra!",
                "Kneel or be erased by the red star!",
                "¡Arrodíllate o sé borrado por la estrella roja!",
            )),
        ],
    }
}

pub(super) fn script_kind(
    kind: u8,
    hero: &str,
    hero_quote: &str,
    boss_id: &str,
    boss_name: &str,
    boss_line: &str,
) -> Option<Vec<Page>> {
    match boss_id {
        "garan" | "valdric" if kind == 3 => Some(phase_script(boss_id, hero)),
        "garan" | "valdric" | "oboro" => Some(script(
            kind, hero, hero_quote, boss_id, boss_name, boss_line,
        )),
        _ => None,
    }
}

pub(super) fn script(
    kind: u8,
    hero: &str,
    hero_quote: &str,
    boss_id: &str,
    boss_name: &str,
    boss_line: &str,
) -> Vec<Page> {
    let first = hero.split_whitespace().next().unwrap_or(hero).to_string();
    let clean_boss = boss_id.strip_prefix("umf:").unwrap_or(boss_id);
    match kind {
        0 => vec![
            pg(0, "O Torneio do Eclipse Escarlate reúne os maiores lutadores de todas as eras."),
            pg(0, "Mas diz a lenda que, no fim do caminho, aguarda um adversário que nunca perdeu — e nunca precisou lutar de verdade."),
            pg(1, "Não importa quem me espera no final. Eu vou até o fim."),
        ],
        1 => match clean_boss {
            "garan" => vec![
                pg(0, "Oito rivais caíram. O chão treme e chamas sulfúricas devoram o horizonte."),
                pg(2, if boss_line.is_empty() { "Seu medo tem um gosto... delicioso." } else { boss_line }),
                pg(1, "Um oni milenar... seu reinado de terror termina aqui!"),
                pg(2, fill("{boss}. Aquele que transformará sua carne e ossos em cinzas.", "", boss_name)),
                pg(1, "Pode vir com tudo. Não tenho medo de fogo."),
                pg(2, "Então queime no abismo infernal!"),
            ],
            "valdric" => vec![
                pg(0, "Oito rivais caíram. A fortaleza imperial de Neo-Metropolis se ergue impenetrável."),
                pg(2, if boss_line.is_empty() { "Um príncipe não luta com plebeus. Hoje abro exceção." } else { boss_line }),
                pg(1, "Valdric Morn... sua sede de tirania acaba neste ringue."),
                pg(2, fill("{boss}. Curve-se diante da superioridade absoluta da coroa imperial!", "", boss_name)),
                pg(1, "Coroas caem, e a sua não é diferente."),
                pg(2, "Audacioso. Mas a história não perdoa rebeldes fracos!"),
            ],
            _ => vec![
                pg(0, "Oito rivais caíram. O salão final se abre sob uma lua vermelha."),
                pg(2, if boss_line.is_empty() { "Você chegou até aqui... exatamente como eu havia previsto." } else { boss_line }),
                pg(1, "Quem é você?"),
                pg(2, fill("{boss}. Aquele que já viu o fim desta luta antes mesmo de ela começar.", "", boss_name)),
                pg(1, "Então vai ver você perder também."),
                pg(2, "Que adorável. Mostre-me... o que existe depois do final."),
            ],
        },
        5 => match clean_boss {
            "garan" => vec![
                pg(0, fill("Com um rugido que cala os vulcões, {hero} rompe a guarda do oni e acerta o golpe decisivo no peito de {boss}!", hero, boss_name)),
                pg(1, "O fogo que você roubou deste mundo volta para casa. Apague-se!"),
                pg(2, "Meus chifres... minhas chamas... como um mortal faz um oni ajoelhar?"),
                pg(0, "As correntes do portão se partem. As labaredas violetas se quebram em brasas e somem no ar."),
                pg(0, "A lava endurece em silêncio. Pela primeira vez em mil anos, o sol toca o Portão das Cinzas."),
                pg(2, "O frio... então era assim... o amanhecer..."),
            ],
            "valdric" => vec![
                pg(0, fill("{hero} atravessa a chuva de lanças carmesim e atinge {boss} diante do próprio trono!", hero, boss_name)),
                pg(1, "Esta sala vai lembrar de quem ficou de pé. E não vai ser você!"),
                pg(2, "De joelhos... no meu próprio salão? Isto não estava... no protocolo..."),
                pg(0, "A estrela rubra se apaga. A armadura imperial se desfaz em estilhaços sobre o mármore."),
                pg(0, "Lá fora, os holofotes da cidade se desligam um a um, e a manhã entra pelas janelas do trono."),
                pg(2, "Guarde a coroa... Ela pesa mais... do que parece..."),
            ],
            _ => vec![
                pg(2, "Impossível... eu havia previsto cada movimento seu..."),
                pg(1, if hero_quote.is_empty() { "Você previu o que eu faria. Não o quanto eu queria vencer.".to_string() } else { hero_quote.to_string() }),
                pg(0, "A lua vermelha se parte em mil pedaços de luz."),
                pg(0, fill("O torneio chegou ao fim — e uma nova lenda nasce: {hero}.", &first, "")),
            ],
        },
        _ => match clean_boss {
            "garan" => vec![
                pg(2, "O portão de cinzas... está se fechando... desgraçado!..."),
                pg(1, if hero_quote.is_empty() { "Volte para as profundezas de onde nunca deveria ter saído.".to_string() } else { hero_quote.to_string() }),
                pg(0, "As chamas vulcânicas se extinguem sob o amanhecer límpido."),
                pg(0, fill("O tormento foi banido — e a lenda de {hero} é forjada na vitória.", &first, "")),
            ],
            "valdric" => vec![
                pg(2, "Como pode um príncipe herdeiro sucumbir diante de tamanha insolência?..."),
                pg(1, if hero_quote.is_empty() { "Seu orgulho cego foi sua ruína, príncipe.".to_string() } else { hero_quote.to_string() }),
                pg(0, "Os canhões imperiais silenciam perante a bravura incontestável."),
                pg(0, fill("O império caiu — e um novo campeão desponta triunfante: {hero}.", &first, "")),
            ],
            _ => vec![
                pg(2, "Impossível... eu havia previsto cada movimento seu..."),
                pg(1, if hero_quote.is_empty() { "Você previu o que eu faria. Não o quanto eu queria vencer.".to_string() } else { hero_quote.to_string() }),
                pg(0, "A lua vermelha se parte em mil pedaços de luz."),
                pg(0, fill("O torneio chegou ao fim — e uma nova lenda nasce: {hero}.", &first, "")),
            ],
        },
    }
}

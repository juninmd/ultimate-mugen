use crate::i18n::{tr3, Lang};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Path {
    Guardian,
    Conqueror,
}

impl Path {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            1 => Some(Self::Guardian),
            2 => Some(Self::Conqueror),
            _ => None,
        }
    }

    pub fn key(self) -> u8 {
        match self {
            Self::Guardian => 1,
            Self::Conqueror => 2,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Guardian => tr3("GUARDIÃO", "GUARDIAN", "GUARDIÁN"),
            Self::Conqueror => tr3("CONQUISTADOR", "CONQUEROR", "CONQUISTADOR"),
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::Guardian => tr3(
                "Poupe o rival caído e transforme a vitória em lenda.",
                "Spare the fallen rival and turn victory into legend.",
                "Perdona al rival caído y convierte la victoria en leyenda.",
            ),
            Self::Conqueror => tr3(
                "Tome o trono e faça a cidade lembrar seu nome.",
                "Take the throne and make the city remember your name.",
                "Toma el trono y haz que la ciudad recuerde tu nombre.",
            ),
        }
    }
}

pub fn prompt() -> &'static str {
    tr3(
        "O chefe caiu. Que lenda você vai escrever?",
        "The boss has fallen. What legend will you write?",
        "El jefe cayó. ¿Qué leyenda vas a escribir?",
    )
}

pub fn boss_last_words(boss: &str) -> String {
    match crate::i18n::system::language() {
        Lang::Pt => format!("{boss}: Acabou... então este é o futuro que eu não vi."),
        Lang::Es => format!("{boss}: Se acabó... así que este es el futuro que no vi."),
        _ => format!("{boss}: It's over... so this is the future I never saw."),
    }
}

pub fn hero_answer(hero: &str, path: Path) -> String {
    match (path, crate::i18n::system::language()) {
        (Path::Guardian, Lang::Pt) => format!("{hero}: Levanta-te. A luta acabou, mas a cidade ainda precisa de nós."),
        (Path::Guardian, Lang::Es) => format!("{hero}: Levántate. La pelea terminó, pero la ciudad aún nos necesita."),
        (Path::Guardian, _) => format!("{hero}: Get up. The fight is over, but the city still needs us."),
        (Path::Conqueror, Lang::Pt) => format!("{hero}: O trono é meu agora. Que todos lembrem quem venceu."),
        (Path::Conqueror, Lang::Es) => format!("{hero}: El trono es mío ahora. Que todos recuerden quién ganó."),
        (Path::Conqueror, _) => format!("{hero}: The throne is mine now. Let everyone remember who won."),
    }
}

struct EndingText {
    guardian: [&'static str; 3],
    conqueror: [&'static str; 3],
}

fn text_for(id: &str) -> EndingText {
    match id {
        "kaito" => EndingText {
            guardian: [
                "Kaito baixa os punhos e oferece a mão ao rival caído. O dragão vence sem odiar.",
                "Nos becos reconstruídos, seu nome vira promessa: força para proteger, nunca para humilhar.",
                "Kaito treina uma nova geração, e o eclipse vira apenas uma história de superação.",
            ],
            conqueror: [
                "Kaito toma o topo da torre e o céu responde com um trovão de aprovação.",
                "As gangues se curvam ao novo rei dos punhos; a cidade aprende a temer seu nome.",
                "No trono de ferro, Kaito sorri: o dragão não salvou o mundo — ele o conquistou.",
            ],
        },
        "shion" => EndingText {
            guardian: [
                "Shion embainha a lâmina e some nas sombras, deixando o inimigo vivo para mudar.",
                "Seu silêncio vira abrigo; os fracos sabem que uma sombra os vigia.",
                "A lenda de Shion não é sangue, é misericórdia afiada.",
            ],
            conqueror: [
                "Shion guarda a lâmina só depois que o último rival jura lealdade.",
                "Do submundo ao topo, cada rua aprende o preço de desafiar sua sombra.",
                "A noite ganha uma nova dona, e o nome Shion é sussurrado com medo.",
            ],
        },
        "akio" => EndingText {
            guardian: [
                "Akio desarma o trovão e ajuda o rival a ficar de pé.",
                "A cidade volta a brilhar, e ele corre pelos telhados como um raio guardião.",
                "O futuro que Akio protege é veloz, livre e cheio de luz.",
            ],
            conqueror: [
                "Akio ergue o punho e a tempestade reclama a cidade como arena.",
                "Ninguém corre mais rápido que o novo campeão; desafiar Akio vira loucura.",
                "O relâmpago não salva — ele domina o horizonte.",
            ],
        },
        "suzume" => EndingText {
            guardian: [
                "Suzume fecha o leque e deixa o vento carregar a guerra embora.",
                "As ruas florescem onde antes havia medo, e seu nome vira canção.",
                "Ela dança no amanhecer, guardiã de uma paz conquistada no fio da lâmina.",
            ],
            conqueror: [
                "Suzume abre o leque sobre a cidade como uma bandeira de guerra.",
                "Os rivais caem em silêncio, e o vento espalha sua fama implacável.",
                "A flor mais bela do torneio também é a mais temida.",
            ],
        },
        "bruno" => EndingText {
            guardian: [
                "Bruno estende a mão ao adversário e a plateia explode em respeito.",
                "O campeão volta às ruas para ensinar que lutar também é cuidar.",
                "Seu cinturão invisível agora pesa como promessa: proteger os seus.",
            ],
            conqueror: [
                "Bruno levanta os braços; a arena inteira canta o nome do novo dono.",
                "Cada rua vira ringue, e nenhum desafiante aguenta seu impacto.",
                "O campeão não defendeu o título — ele tomou a cidade inteira.",
            ],
        },
        "sylene" => EndingText {
            guardian: [
                "Sylene quebra o gelo do ódio e deixa o rival partir com vida.",
                "Seu reinado frio vira refúgio para quem não tinha mais para onde ir.",
                "A rainha do inverno prova que poder também pode aquecer.",
            ],
            conqueror: [
                "Sylene congela o caminho de volta e reivindica a coroa do torneio.",
                "A cidade aprende a curvar-se sob sua aurora implacável.",
                "No trono de cristal, Sylene reina sem pedir permissão.",
            ],
        },
        "volta" => EndingText {
            guardian: [
                "Volta desliga a sobrecarga e puxa o rival para fora da fumaça.",
                "A energia que antes destruía agora acende as luzes da cidade.",
                "Ele vira o faísca que protege, não a que queima tudo.",
            ],
            conqueror: [
                "Volta deixa a corrente correr; a cidade inteira sente seu choque.",
                "Nenhum sistema resiste quando ele decide tomar o controle.",
                "O novo rei elétrico sorri: o futuro agora está na tomada dele.",
            ],
        },
        "lian" => EndingText {
            guardian: [
                "Lian respira fundo e oferece chá ao inimigo derrotado.",
                "A força suave dela reconstrói o que a guerra quebrou.",
                "Seu nome vira lição: vencer sem perder a alma.",
            ],
            conqueror: [
                "Lian fecha o punho e o templo reconhece uma nova mestra.",
                "Quem duvidou da sua calma descobre o peso da sua fúria.",
                "A cidade curva-se ao equilíbrio imposto por Lian.",
            ],
        },
        "garan" => EndingText {
            guardian: [
                "Garan planta o pé no chão e para a luta antes que vire ruína.",
                "A montanha que esmagava agora sustenta os que ficaram.",
                "Seu poder vira muralha, e a cidade dorme em paz.",
            ],
            conqueror: [
                "Garan ergue o punho como um terremoto e toma o território.",
                "Nenhuma muralha fica de pé quando ele decide avançar.",
                "O titã conquista a cidade com o peso do próprio nome.",
            ],
        },
        "marlow" => EndingText {
            guardian: [
                "Marlow guarda a arma e paga a dívida da cidade com sua vitória.",
                "O fora da lei vira lenda por escolher proteger em vez de fugir.",
                "No pôr do sol, ele cavalga como guardião das ruas.",
            ],
            conqueror: [
                "Marlow gira o revólver e reclama o prêmio que ninguém ousa negar.",
                "A cidade vira seu território, e cada esquina conhece seu passo.",
                "O fora da lei virou rei — e não pretende devolver a coroa.",
            ],
        },
        "kaname" => EndingText {
            guardian: [
                "Kaname embainha a katana antes do golpe final e honra o duelo.",
                "Seu caminho de espada vira proteção para os inocentes.",
                "A lâmina descansa, mas a lenda de sua honra permanece.",
            ],
            conqueror: [
                "Kaname embainha a katana apenas quando o trono está vazio.",
                "Sua técnica perfeita corta qualquer pretensão rival.",
                "O espadachim conquista a cidade com um único olhar.",
            ],
        },
        "jin" => EndingText {
            guardian: [
                "Jin apaga as chamas e oferece abrigo a quem perdeu tudo.",
                "O fogo dele vira fogueira de esperança nas noites difíceis.",
                "A cidade aprende que até o fogo pode proteger.",
            ],
            conqueror: [
                "Jin deixa as chamas subirem e marca seu nome nas ruínas.",
                "Os rivais entendem tarde demais que provocaram um incêndio.",
                "O trono arde, e Jin reina entre as brasas.",
            ],
        },
        "daichi" => EndingText {
            guardian: [
                "Daichi bate o pé no chão e ergue uma muralha para os fracos.",
                "A terra responde ao seu coração, firme e generoso.",
                "Ele vira o alicerce de uma cidade que voltou a acreditar.",
            ],
            conqueror: [
                "Daichi faz o chão tremer e toma o campo como seu domínio.",
                "Quem enfrenta sua força descobre o peso de uma montanha.",
                "O campeão da terra ergue um reino onde só os fortes ficam de pé.",
            ],
        },
        "valdric" => EndingText {
            guardian: [
                "Valdric fecha o grimório e recusa o poder que destruiria a todos.",
                "A escuridão recua, e até ele encontra um caminho de redenção.",
                "O lorde caído vira guardião de um pacto novo.",
            ],
            conqueror: [
                "Valdric abre o grimório e reivindica a noite para si.",
                "A cidade se curva ao soberano que derrotou o próprio destino.",
                "Das sombras, Valdric constrói um império sem amanhecer.",
            ],
        },
        "haruki" => EndingText {
            guardian: [
                "Haruki sorri, ajuda o rival e promete um torneio mais justo.",
                "Sua vitória inspira cada lutador de rua a levantar de novo.",
                "O herói da cidade prova que grandeza também é bondade.",
            ],
            conqueror: [
                "Haruki sorri, mas seus olhos já buscam o próximo trono.",
                "A vitória vira fome, e a cidade vira seu campo de prova.",
                "O novo campeão não quer paz — quer todos os desafios.",
            ],
        },
        "oboro" => EndingText {
            guardian: [
                "Oboro vê o futuro e escolhe quebrar o ciclo de ódio.",
                "O eclipse se desfaz em luz, e a cidade ganha uma segunda chance.",
                "Até o senhor das sombras aprende a proteger o amanhã.",
            ],
            conqueror: [
                "Oboro fecha o punho e aceita o eclipse como coroa.",
                "O futuro que ele viu agora pertence apenas a ele.",
                "A cidade entra na era de Oboro, e ninguém apaga sua sombra.",
            ],
        },
        "byakuren" => EndingText {
            guardian: [
                "Byakuren espalha pétalas sobre o campo e encerra a guerra com graça.",
                "Sua lâmina floresce em proteção, e o povo volta a respirar.",
                "A beleza da vitória está em poupar o que ainda pode viver.",
            ],
            conqueror: [
                "Byakuren faz as pétalas caírem como sentença sobre a arena.",
                "Elegante e implacável, ele toma o lugar mais alto do torneio.",
                "A cidade aprende a temer a tempestade de pétalas.",
            ],
        },
        _ => EndingText {
            guardian: [
                "O campeão abaixa a guarda e escolhe proteger quem ficou pelo caminho.",
                "A vitória vira legado, e a cidade encontra um novo guardião.",
                "Seu nome ecoa não pelo medo, mas pela esperança.",
            ],
            conqueror: [
                "O campeão sobe ao topo e reclama o direito de comandar.",
                "A cidade aprende o nome de quem não veio só para vencer.",
                "Com o trono conquistado, uma nova era começa sob seu punho.",
            ],
        },
    }
}

pub fn ending_lines(id: &str, path: Path) -> [&'static str; 3] {
    let t = text_for(id.strip_prefix("umf:").unwrap_or(id));
    match path {
        Path::Guardian => t.guardian,
        Path::Conqueror => t.conqueror,
    }
}

pub fn final_line(hero: &str, path: Path) -> String {
    match (path, crate::i18n::system::language()) {
        (Path::Guardian, Lang::Pt) => format!("FIM — {hero} tornou-se o Guardião da Cidade."),
        (Path::Guardian, Lang::Es) => format!("FIN — {hero} se convirtió en el Guardián de la Ciudad."),
        (Path::Guardian, _) => format!("THE END — {hero} became the City's Guardian."),
        (Path::Conqueror, Lang::Pt) => format!("FIM — {hero} conquistou o trono das ruas."),
        (Path::Conqueror, Lang::Es) => format!("FIN — {hero} conquistó el trono de las calles."),
        (Path::Conqueror, _) => format!("THE END — {hero} conquered the street throne."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_round_trips() {
        assert_eq!(Path::from_u8(1), Some(Path::Guardian));
        assert_eq!(Path::from_u8(2), Some(Path::Conqueror));
        assert_eq!(Path::from_u8(0), None);
        assert_eq!(Path::Guardian.key(), 1);
        assert_eq!(Path::Conqueror.key(), 2);
    }

    #[test]
    fn every_builtin_has_three_lines_per_path() {
        for id in [
            "kaito", "shion", "akio", "suzume", "bruno", "sylene", "volta",
            "lian", "garan", "marlow", "kaname", "jin", "daichi", "valdric",
            "haruki", "oboro", "byakuren", "unknown",
        ] {
            let g = ending_lines(id, Path::Guardian);
            let c = ending_lines(id, Path::Conqueror);
            assert!(g.iter().all(|l| !l.is_empty()), "{id} guardian");
            assert!(c.iter().all(|l| !l.is_empty()), "{id} conqueror");
            assert_ne!(g, c, "{id} branches must differ");
        }
    }

    #[test]
    fn prompt_and_answers_are_localized() {
        assert!(!prompt().is_empty());
        let b = boss_last_words("Oboro");
        assert!(b.contains("Oboro"));
        let a = hero_answer("Kaito", Path::Guardian);
        assert!(a.contains("Kaito"));
        let f = final_line("Kaito", Path::Conqueror);
        assert!(f.contains("Kaito"));
    }

    #[test]
    fn labels_and_hints_exist() {
        for p in [Path::Guardian, Path::Conqueror] {
            assert!(!p.label().is_empty());
            assert!(!p.hint().is_empty());
        }
    }
}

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
        (Path::Guardian, Lang::Pt) => {
            format!("{hero}: Levanta-te. A luta acabou, mas a cidade ainda precisa de nós.")
        }
        (Path::Guardian, Lang::Es) => {
            format!("{hero}: Levántate. La pelea terminó, pero la ciudad aún nos necesita.")
        }
        (Path::Guardian, _) => {
            format!("{hero}: Get up. The fight is over, but the city still needs us.")
        }
        (Path::Conqueror, Lang::Pt) => {
            format!("{hero}: O trono é meu agora. Que todos lembrem quem venceu.")
        }
        (Path::Conqueror, Lang::Es) => {
            format!("{hero}: El trono es mío ahora. Que todos recuerden quién ganó.")
        }
        (Path::Conqueror, _) => {
            format!("{hero}: The throne is mine now. Let everyone remember who won.")
        }
    }
}

struct EndingText {
    guardian: [&'static str; 3],
    conqueror: [&'static str; 3],
}

const VARIANTS: [EndingText; 4] = [
    EndingText {
        guardian: [
            "O campeão baixa a guarda e oferece a mão ao rival caído. A vitória não precisa de ódio.",
            "Nas ruas reconstruídas, seu nome vira promessa: força para proteger, nunca para humilhar.",
            "A lenda nasce do gesto simples: vencer e ainda assim deixar o amanhã de pé.",
        ],
        conqueror: [
            "O campeão toma o topo e a cidade inteira sente o peso do novo nome.",
            "Os rivais se calam; desafiar o novo dono das ruas vira aviso de perigo.",
            "O trono foi conquistado no punho, e a era que começa carrega sua marca.",
        ],
    },
    EndingText {
        guardian: [
            "A luta termina, mas a mão estendida mostra quem realmente venceu.",
            "Quem antes tremia encontra abrigo na sombra do novo guardião.",
            "A cidade aprende que o maior golpe é o que poupa o futuro.",
        ],
        conqueror: [
            "Sem hesitar, o vencedor reclama a coroa que sobrou da batalha.",
            "Cada esquina repete a mesma história: ninguém parou essa subida.",
            "O campeão não queria só vencer — queria ser lembrado para sempre.",
        ],
    },
    EndingText {
        guardian: [
            "O último golpe vira silêncio, e o silêncio vira misericórdia.",
            "A vitória acende luz nas ruas que a guerra tinha apagado.",
            "O nome do campeão ecoa como promessa de proteção.",
        ],
        conqueror: [
            "O último golpe decide mais que a luta: decide quem manda.",
            "A fumaça baixa e só um nome fica de pé sobre a arena.",
            "A cidade ganha um soberano forjado no impacto.",
        ],
    },
    EndingText {
        guardian: [
            "O vencedor escolhe parar antes que a vitória vire ruína.",
            "Com o perigo vencido, a força vira escudo para quem ficou.",
            "A lenda que fica não é de medo, é de esperança.",
        ],
        conqueror: [
            "O vencedor não para: ele sobe um degrau acima de todos.",
            "O medo abre caminho, e o trono das ruas encontra dono.",
            "A nova era começa com um nome que ninguém ousa desafiar.",
        ],
    },
];

fn variant(id: &str) -> usize {
    let id = id.strip_prefix("umf:").unwrap_or(id);
    let hash = id
        .bytes()
        .fold(0u32, |acc, b| acc.wrapping_mul(31).wrapping_add(b as u32));
    (hash as usize) % VARIANTS.len()
}

pub fn ending_lines(id: &str, path: Path) -> [&'static str; 3] {
    let t = &VARIANTS[variant(id)];
    match path {
        Path::Guardian => t.guardian,
        Path::Conqueror => t.conqueror,
    }
}

pub fn final_line(hero: &str, path: Path) -> String {
    match (path, crate::i18n::system::language()) {
        (Path::Guardian, Lang::Pt) => format!("FIM — {hero} tornou-se o Guardião da Cidade."),
        (Path::Guardian, Lang::Es) => {
            format!("FIN — {hero} se convirtió en el Guardián de la Ciudad.")
        }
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
    fn every_variant_has_three_lines_per_path() {
        for id in ["alpha", "beta", "gamma", "delta", "unknown", "umf:test"] {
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
        let b = boss_last_words("Boss");
        assert!(b.contains("Boss"));
        let a = hero_answer("Hero", Path::Guardian);
        assert!(a.contains("Hero"));
        let f = final_line("Hero", Path::Conqueror);
        assert!(f.contains("Hero"));
    }

    #[test]
    fn labels_and_hints_exist() {
        for p in [Path::Guardian, Path::Conqueror] {
            assert!(!p.label().is_empty());
            assert!(!p.hint().is_empty());
        }
    }

    #[test]
    fn variant_is_deterministic() {
        assert_eq!(variant("umf:alpha"), variant("alpha"));
        assert_eq!(
            ending_lines("x", Path::Guardian),
            ending_lines("x", Path::Guardian)
        );
    }
}

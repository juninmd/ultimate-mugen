use super::fate::{Names, Pick, ANSWER, FORK, PACT, VERDICT};
use crate::app::arcade::fate::{
    Mood, CALM_ROAD_LIFE, HARD_ROAD_ATTACK, PACT_ATTACK, PACT_TOLL, REFUSAL_LIFE, SEIZED_ATTACK,
};
use crate::gfx::Color;
use crate::i18n::{fill, tr3};
use crate::ui::hex;

pub(super) struct Offer {
    pub title: String,
    pub effect: String,
    pub color: Color,
    pub pick: Pick,
    pub face: Option<usize>,
}

pub(super) struct Road {
    pub who: usize,
    pub name: String,
    pub strength: i32,
    pub hard: bool,
}

const GOLD: &str = "#ffcc33";
const BLOOD: &str = "#ff5a5f";
const DAWN: &str = "#7fe3c4";
const DUSK: &str = "#c08bff";

fn offer(names: &Names, title: &str, effect: &str, number: i8, color: &str, pick: Pick) -> Offer {
    let effect = fill(
        &names.told(effect),
        &[
            ("number", &number.to_string()),
            ("toll", &PACT_TOLL.to_string()),
        ],
    );
    Offer {
        title: title.to_string(),
        effect,
        color: hex(color),
        pick,
        face: None,
    }
}

fn road(names: &Names, side: usize, road: &Road) -> Offer {
    let (effect, gain, color) = if road.hard {
        (
            tr3(
                "FORÇA {strength}. Estrada difícil: vencer dá +{number}% de ataque até o fim.",
                "POWER {strength}. The hard road: a win gives +{number}% attack until the end.",
                "FUERZA {strength}. Camino difícil: ganar da +{number}% de ataque hasta el final.",
            ),
            HARD_ROAD_ATTACK,
            BLOOD,
        )
    } else {
        (
            tr3(
                "FORÇA {strength}. Estrada calma: vencer dá +{number}% de vida até o fim.",
                "POWER {strength}. The calm road: a win gives +{number}% life until the end.",
                "FUERZA {strength}. Camino tranquilo: ganar da +{number}% de vida hasta el final.",
            ),
            CALM_ROAD_LIFE,
            DAWN,
        )
    };
    let effect = fill(effect, &[("strength", &road.strength.to_string())]);
    Offer {
        face: Some(road.who),
        ..offer(
            names,
            &road.name.to_uppercase(),
            &effect,
            gain,
            color,
            Pick::Road(side),
        )
    }
}

pub(super) fn offers(kind: u8, names: &Names, roads: &[Road]) -> Vec<Offer> {
    match kind {
        VERDICT => vec![
            offer(
                names,
                tr3("ESTENDER A MÃO", "HOLD OUT A HAND", "TENDER LA MANO"),
                tr3(
                    "{rival} jura ajudar e levanta você uma vez na batalha final.",
                    "{rival} swears to help and raises you once in the final battle.",
                    "{rival} jura ayudar y te levanta una vez en la batalla final.",
                ),
                0,
                DAWN,
                Pick::Spare,
            ),
            offer(
                names,
                tr3("TOMAR A FORÇA", "TAKE THE STRENGTH", "TOMAR LA FUERZA"),
                tr3(
                    "+{number}% de ataque até o fim. {rival} nunca vai ajudar você.",
                    "+{number}% attack until the end. {rival} will never help you.",
                    "+{number}% de ataque hasta el final. {rival} nunca te ayudará.",
                ),
                SEIZED_ATTACK,
                BLOOD,
                Pick::Seize,
            ),
        ],
        ANSWER => vec![
            offer(
                names,
                tr3("PROVOCAR", "TAUNT BACK", "PROVOCAR"),
                tr3(
                    "{boss} perde a cabeça: bate mais forte e se protege pior.",
                    "{boss} loses their temper: hits harder and guards worse.",
                    "{boss} pierde la cabeza: pega más fuerte y se protege peor.",
                ),
                0,
                BLOOD,
                Pick::Answer(Mood::Provoked),
            ),
            offer(
                names,
                tr3("RESPEITAR", "SHOW RESPECT", "RESPETAR"),
                tr3(
                    "Duelo de honra: vocês dois começam com a energia cheia.",
                    "A duel of honor: you both start with full energy.",
                    "Duelo de honor: ambos empiezan con la energía llena.",
                ),
                0,
                GOLD,
                Pick::Answer(Mood::Respected),
            ),
            offer(
                names,
                tr3("FICAR EM SILÊNCIO", "STAY SILENT", "GUARDAR SILENCIO"),
                tr3(
                    "{boss} hesita: luta pior, mas aguenta mais golpes.",
                    "{boss} hesitates: fights worse, but lasts longer.",
                    "{boss} duda: pelea peor, pero aguanta más golpes.",
                ),
                0,
                DUSK,
                Pick::Answer(Mood::Silent),
            ),
        ],
        FORK => roads
            .iter()
            .enumerate()
            .map(|(side, one)| road(names, side, one))
            .collect(),
        PACT => vec![
            offer(
                names,
                tr3("RECUSAR", "REFUSE", "RECHAZAR"),
                tr3(
                    "+{number}% de vida até o fim. Quem jurou ajudar continua com você.",
                    "+{number}% life until the end. Those who swore to help stay with you.",
                    "+{number}% de vida hasta el final. Quienes juraron ayudar siguen contigo.",
                ),
                REFUSAL_LIFE,
                DAWN,
                Pick::Pact(false),
            ),
            offer(
                names,
                tr3("ACEITAR O PACTO", "ACCEPT THE PACT", "ACEPTAR EL PACTO"),
                tr3(
                    "+{number}% de ataque. Contra {boss}: {toll}% menos vida e nenhum aliado.",
                    "+{number}% attack. Against {boss}: {toll}% less life and no allies.",
                    "+{number}% de ataque. Contra {boss}: {toll}% menos vida y ningún aliado.",
                ),
                PACT_ATTACK,
                DUSK,
                Pick::Pact(true),
            ),
        ],
        _ => vec![
            offer(
                names,
                tr3("QUEBRAR O TRONO", "BREAK THE THRONE", "ROMPER EL TRONO"),
                tr3(
                    "Ninguém mais senta aqui. O final é de quem subiu com você.",
                    "Nobody sits here again. The ending belongs to those who climbed with you.",
                    "Nadie más se sienta aquí. El final es de quienes subieron contigo.",
                ),
                0,
                DAWN,
                Pick::Throne(false),
            ),
            offer(
                names,
                tr3("SENTAR NO TRONO", "TAKE THE THRONE", "SENTARSE EN EL TRONO"),
                tr3(
                    "{hero} vira a sombra do trono e espera você na próxima subida.",
                    "{hero} becomes the shadow of the throne and waits for you on the next climb.",
                    "{hero} se vuelve la sombra del trono y te espera en la próxima subida.",
                ),
                0,
                DUSK,
                Pick::Throne(true),
            ),
        ],
    }
}

use super::interlude::{RIVAL, SHADE};
use super::{pg, story, Page};
use crate::i18n::{fill, tr3};

pub(crate) const POSSESSION: u8 = 16;
pub(crate) const CHAMPION_PICK: u8 = 17;
pub(crate) const CHALLENGER: u8 = 18;
pub(crate) const TOGETHER: u8 = 19;
pub(crate) const FREED: u8 = 20;

const HERO_REPLY: usize = 4;

pub(super) fn is(kind: u8) -> bool {
    (POSSESSION..=FREED).contains(&kind)
}

pub(super) struct Names<'a> {
    pub hero_id: &'a str,
    pub hero: &'a str,
    pub boss: &'a str,
    pub puppet: &'a str,
    pub eclipse: bool,
}

impl Names<'_> {
    fn force(&self, eclipse: (u8, &str), shadow: &str) -> Page {
        self.say(eclipse.0, if self.eclipse { eclipse.1 } else { shadow })
    }

    fn say(&self, who: u8, text: &str) -> Page {
        pg(
            who,
            fill(
                text,
                &[
                    ("hero", self.hero),
                    ("boss", self.boss),
                    ("puppet", self.puppet),
                ],
            ),
        )
    }
}

pub(super) fn script(kind: u8, names: &Names) -> Vec<Page> {
    match kind {
        POSSESSION => vec![
            names.force(
                (
                    0,
                    tr3(
                        "{boss} cai de joelhos. A lua, não.",
                        "{boss} falls to one knee. The moon does not.",
                        "{boss} cae de rodillas. La luna, no.",
                    ),
                ),
                tr3(
                    "{boss} cai de joelhos. A sombra, não.",
                    "{boss} falls to one knee. The shadow does not.",
                    "{boss} cae de rodillas. La sombra, no.",
                ),
            ),
            names.say(
                2,
                tr3(
                    "Obrigado, {hero}. Eu procurava um corpo que soubesse vencer.",
                    "Thank you, {hero}. I was looking for a body that knows how to win.",
                    "Gracias, {hero}. Yo buscaba un cuerpo que supiera ganar.",
                ),
            ),
            names.say(
                1,
                tr3(
                    "Minhas mãos... elas não me obedecem mais!",
                    "My hands... they no longer obey me!",
                    "Mis manos... ¡ya no me obedecen!",
                ),
            ),
            names.force(
                (
                    0,
                    tr3(
                        "O eclipse entra pelos olhos de {hero}. E fica.",
                        "The eclipse enters through the eyes of {hero}. And it stays.",
                        "El eclipse entra por los ojos de {hero}. Y se queda.",
                    ),
                ),
                tr3(
                    "A sombra entra pelos olhos de {hero}. E fica.",
                    "The shadow enters through the eyes of {hero}. And it stays.",
                    "La sombra entra por los ojos de {hero}. Y se queda.",
                ),
            ),
            names.say(
                2,
                tr3(
                    "Agora {hero} luta por mim. Quem vai erguer a mão contra o próprio herói?",
                    "Now {hero} fights for me. Who will raise a hand against their own hero?",
                    "Ahora {hero} pelea por mí. ¿Quién levantará la mano contra su propio héroe?",
                ),
            ),
        ],
        CHALLENGER => vec![
            names.say(
                0,
                tr3(
                    "{hero} pisa na arena em que ninguém mais quis entrar.",
                    "{hero} steps into the arena no one else would enter.",
                    "{hero} pisa la arena en la que nadie más quiso entrar.",
                ),
            ),
            names.say(
                1,
                tr3(
                    "{puppet}, eu sei que você está aí dentro. Desculpe pelo que vem agora.",
                    "{puppet}, I know you are in there. I am sorry for what comes next.",
                    "{puppet}, sé que estás ahí dentro. Perdón por lo que viene ahora.",
                ),
            ),
            names.force(
                (
                    SHADE,
                    tr3(
                        "Ninguém aqui atende por esse nome. Só o eclipse.",
                        "No one here answers to that name. Only the eclipse.",
                        "Aquí nadie responde a ese nombre. Solo el eclipse.",
                    ),
                ),
                tr3(
                    "Ninguém aqui atende por esse nome. Só a sombra.",
                    "No one here answers to that name. Only the shadow.",
                    "Aquí nadie responde a ese nombre. Solo la sombra.",
                ),
            ),
        ],
        TOGETHER => vec![
            names.say(
                0,
                tr3(
                    "{puppet} cai. Por um segundo, os olhos voltam a ser os de antes.",
                    "{puppet} falls. For one second, those eyes are the same as before.",
                    "{puppet} cae. Por un segundo, sus ojos vuelven a ser los de antes.",
                ),
            ),
            names.force(
                (
                    2,
                    tr3(
                        "Ainda não. Um eclipse não acaba na primeira sombra.",
                        "Not yet. An eclipse does not end with the first shadow.",
                        "Todavía no. Un eclipse no termina con la primera sombra.",
                    ),
                ),
                tr3(
                    "Ainda não. Uma sombra não some no primeiro golpe.",
                    "Not yet. A shadow does not fade with the first blow.",
                    "Todavía no. Una sombra no se va con el primer golpe.",
                ),
            ),
            Page {
                who: 1,
                text: story::awakening_script(names.hero_id, names.hero)
                    .swap_remove(HERO_REPLY)
                    .text,
            },
            names.say(
                SHADE,
                tr3(
                    "De pé... outra vez...",
                    "On my feet... again...",
                    "De pie... otra vez...",
                ),
            ),
            names.say(
                0,
                tr3(
                    "{boss} e {puppet}, lado a lado. Desta vez, é preciso derrubar os dois.",
                    "{boss} and {puppet}, side by side. This time both of them must fall.",
                    "{boss} y {puppet}, lado a lado. Esta vez hay que derribar a los dos.",
                ),
            ),
        ],
        _ => vec![
            names.force(
                (
                    0,
                    tr3(
                        "As correntes do eclipse se partem. {hero} respira de novo.",
                        "The chains of the eclipse snap. {hero} breathes again.",
                        "Las cadenas del eclipse se rompen. {hero} vuelve a respirar.",
                    ),
                ),
                tr3(
                    "As correntes da sombra se partem. {hero} respira de novo.",
                    "The chains of the shadow snap. {hero} breathes again.",
                    "Las cadenas de la sombra se rompen. {hero} vuelve a respirar.",
                ),
            ),
            names.say(
                RIVAL,
                tr3(
                    "Que bom ter você de volta. Mas ainda não acabou.",
                    "Good to have you back. But it is not over yet.",
                    "Qué bueno tenerte de vuelta. Pero esto aún no termina.",
                ),
            ),
            names.say(
                1,
                tr3(
                    "Você já fez a sua parte. O resto desta luta é meu.",
                    "You have done your part. The rest of this fight is mine.",
                    "Ya hiciste tu parte. El resto de esta pelea es mío.",
                ),
            ),
        ],
    }
}

pub(super) fn chapter(kind: u8, names: &Names) -> (String, String) {
    let (act, scene) = match kind {
        POSSESSION => (
            tr3(
                "ATO FINAL · A POSSESSÃO",
                "FINAL ACT · THE POSSESSION",
                "ACTO FINAL · LA POSESIÓN",
            ),
            tr3(
                "O CORPO DE {hero}",
                "THE BODY OF {hero}",
                "EL CUERPO DE {hero}",
            ),
        ),
        CHALLENGER => (
            tr3(
                "ATO FINAL · O RESGATE",
                "FINAL ACT · THE RESCUE",
                "ACTO FINAL · EL RESCATE",
            ),
            tr3(
                "{hero} CONTRA {puppet}",
                "{hero} AGAINST {puppet}",
                "{hero} CONTRA {puppet}",
            ),
        ),
        TOGETHER => (
            tr3(
                "ATO FINAL · DOIS CONTRA UM",
                "FINAL ACT · TWO AGAINST ONE",
                "ACTO FINAL · DOS CONTRA UNO",
            ),
            tr3(
                "{boss} E {puppet}",
                "{boss} AND {puppet}",
                "{boss} Y {puppet}",
            ),
        ),
        _ => (
            tr3(
                "ATO FINAL · A VOLTA",
                "FINAL ACT · THE RETURN",
                "ACTO FINAL · EL REGRESO",
            ),
            tr3(
                "{hero} ABRE OS OLHOS",
                "{hero} OPENS THEIR EYES",
                "{hero} ABRE LOS OJOS",
            ),
        ),
    };
    let upper = [names.hero, names.boss, names.puppet].map(str::to_uppercase);
    (
        act.to_string(),
        fill(
            scene,
            &[
                ("hero", &upper[0]),
                ("boss", &upper[1]),
                ("puppet", &upper[2]),
            ],
        ),
    )
}

pub(super) fn card(kind: u8, names: &Names) -> (String, String) {
    let (title, sub) = match kind {
        POSSESSION => (
            tr3("O CORPO ROUBADO", "THE STOLEN BODY", "EL CUERPO ROBADO"),
            names.hero,
        ),
        CHALLENGER => (tr3("O RESGATE", "THE RESCUE", "EL RESCATE"), names.hero),
        TOGETHER => (
            tr3("DOIS CONTRA UM", "TWO AGAINST ONE", "DOS CONTRA UNO"),
            names.boss,
        ),
        _ => (tr3("LIVRE", "FREE", "LIBRE"), names.hero),
    };
    (title.to_string(), sub.to_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAMES: Names = Names {
        hero_id: "kfm",
        hero: "Champion",
        boss: "Villain",
        puppet: "Hero",
        eclipse: true,
    };

    #[test]
    fn every_scene_of_the_possession_names_who_is_who() {
        for kind in [POSSESSION, CHALLENGER, TOGETHER, FREED] {
            let pages = script(kind, &NAMES);
            assert!((3..=5).contains(&pages.len()));
            assert!(
                pages
                    .iter()
                    .all(|page| !page.text.is_empty() && !page.text.contains(['{', '}'])),
                "scene {kind}"
            );
            let (chapter, card) = (chapter(kind, &NAMES), card(kind, &NAMES));
            assert!(!chapter.1.contains('{') && !card.0.is_empty() && !card.1.is_empty());
        }
    }

    #[test]
    fn the_stolen_body_speaks_with_its_own_voice() {
        let speakers = |kind| {
            script(kind, &NAMES)
                .iter()
                .map(|page| page.who)
                .collect::<Vec<_>>()
        };
        assert!(speakers(CHALLENGER).contains(&SHADE) && speakers(TOGETHER).contains(&SHADE));
        assert!(
            !speakers(FREED).contains(&SHADE),
            "once free, the hero speaks as the hero"
        );
    }

    #[test]
    fn only_the_master_of_the_eclipse_talks_about_it() {
        let speaks_of_it = |eclipse| {
            let names = Names { eclipse, ..NAMES };
            [POSSESSION, CHALLENGER, TOGETHER, FREED].map(|kind| {
                script(kind, &names)
                    .iter()
                    .any(|page| page.text.to_lowercase().contains("eclipse"))
            })
        };
        assert_eq!(speaks_of_it(true), [true; 4]);
        assert_eq!(speaks_of_it(false), [false; 4]);
    }
}

use crate::i18n::Lang;
use super::pact::{blurb, ending, label, Ending, Pacts};
use super::StoryRun;

fn format_choice(stage: usize, side: u8) -> String {
    let label = label(stage, side);
    let blurb = blurb(stage, side);
    if label.is_empty() || blurb.is_empty() {
        return String::new();
    }
    format!("{} – {}", label, blurb)
}

fn ending_name(pacts: &Pacts, lang: Lang) -> &'static str {
    match ending(pacts) {
        Ending::Lantern => match lang {
            Lang::Pt => "Lanterna",
            Lang::Es => "Linterna",
            _ => "Lantern",
        },
        Ending::Iron => match lang {
            Lang::Pt => "Ferro",
            Lang::Es => "Hierro",
            _ => "Iron",
        },
        Ending::Shadow => match lang {
            Lang::Pt => "Sombra",
            Lang::Es => "Sombra",
            _ => "Shadow",
        },
    }
}

pub fn title(lang: Lang) -> &'static str {
    match lang {
        Lang::Pt => "TRANSMISSÃO CAÍDA",
        Lang::Es => "TRANSMISIÓN CAÍDA",
        _ => "FALLEN TRANSMISSION",
    }
}

pub fn pact_summary(pacts: &Pacts, _run: &StoryRun, lang: Lang) -> String {
    let mut lines = Vec::new();
    for stage in 0..super::pact::PACT_STAGES {
        if let Some(side) = pacts.choice(stage) {
            let choice = format_choice(stage, side);
            if !choice.is_empty() {
                lines.push(choice);
            }
        }
    }
    let ending = ending_name(pacts, lang);
    if !lines.is_empty() {
        let prefix = match lang {
            Lang::Pt | Lang::Es => "Resultado:",
            Lang::En => "Result:",
        };
        lines.push(format!("{prefix} {}", ending));
    }
    lines.join("\n")
}

pub fn boss_last_words(stage: usize, lang: Lang) -> &'static str {
    match (stage, lang) {
        (0, Lang::Pt) => "\"O porto era só a porta... o dono da rua já ouviu seu nome.\"",
        (0, Lang::Es) => {
            "\"El puerto era solo la puerta... el dueño de la calle ya oyó tu nombre.\""
        }
        (0, _) => {
            "\"The harbor was only the gate... the one who owns these streets heard your name.\""
        }
        (1, Lang::Pt) => "\"Você apagou as luzes daqui... mas os olhos de cima nunca piscam.\"",
        (1, Lang::Es) => {
            "\"Apagaste las luces de aquí... pero los ojos de arriba nunca parpadean.\""
        }
        (1, _) => "\"You cut the lights here... but the eyes above never blink.\"",
        (2, Lang::Pt) => "\"O bambu quebra, o caminho não. A montanha vai engolir seu passo.\"",
        (2, Lang::Es) => "\"El bambú se rompe, el camino no. La montaña tragará tu paso.\"",
        (2, _) => "\"Bamboo breaks, the path does not. The mountain will swallow your steps.\"",
        (3, Lang::Pt) => "\"Este fogo era só brasas. O que espera no topo queima nome e memória.\"",
        (3, Lang::Es) => {
            "\"Este fuego era solo brasas. Lo que espera arriba quema nombre y memoria.\""
        }
        (3, _) => "\"This fire was only embers. What waits above burns names and memory.\"",
        (4, Lang::Pt) => {
            "\"Você venceu a luta... mas a guerra vai lembrar do que você escolheu ser.\""
        }
        (4, Lang::Es) => "\"Ganaste la pelea... pero la guerra recordará lo que elegiste ser.\"",
        (4, _) => "\"You won the fight... but the war will remember what you chose to be.\"",
        (_, Lang::Pt) => "\"A rua cai em silêncio... por enquanto.\"",
        (_, Lang::Es) => "\"La calle cae en silencio... por ahora.\"",
        (_, _) => "\"The street falls silent... for now.\"",
    }
}

pub fn street_reaction(
    stage: usize,
    pact_side: Option<u8>,
    mercy: Option<bool>,
    lang: Lang,
) -> &'static str {
    if stage == 4 {
        return match (mercy, lang) {
            (Some(true), Lang::Pt) => {
                "Os becos comentam: o campeão venceu sem apagar a última faísca."
            }
            (Some(true), Lang::Es) => {
                "Los callejones murmuran: el campeón ganó sin apagar la última chispa."
            }
            (Some(true), _) => {
                "The alleys whisper: the champion won without snuffing the last spark."
            }
            (Some(false), Lang::Pt) => {
                "Os becos comentam: o campeão fechou a guerra com punho de ferro."
            }
            (Some(false), Lang::Es) => {
                "Los callejones murmuran: el campeón cerró la guerra con puño de hierro."
            }
            (Some(false), _) => "The alleys whisper: the champion ended the war with an iron fist.",
            (None, Lang::Pt) => "Os becos comentam: o campeão ficou de pé quando tudo queimou.",
            (None, Lang::Es) => {
                "Los callejones murmuran: el campeón siguió en pie cuando todo ardió."
            }
            (None, _) => "The alleys whisper: the champion stood when everything burned.",
        };
    }
    match (pact_side, lang) {
        (Some(0), Lang::Pt) => {
            "A vizinhança abre caminho. A fama de quem protege corre mais rápido que o medo."
        }
        (Some(0), Lang::Es) => {
            "El vecindario abre camino. La fama de quien protege corre más rápido que el miedo."
        }
        (Some(0), _) => "The neighborhood makes way. A protector's name travels faster than fear.",
        (Some(1), Lang::Pt) => {
            "As ruas se calam. Seu nome pesa, e ninguém quer ser o próximo alvo."
        }
        (Some(1), Lang::Es) => {
            "Las calles callan. Tu nombre pesa, y nadie quiere ser el próximo objetivo."
        }
        (Some(1), _) => {
            "The streets go quiet. Your name weighs heavy, and no one wants to be next."
        }
        (_, Lang::Pt) => "A notícia corre de esquina em esquina: mais um chefe caiu.",
        (_, Lang::Es) => "La noticia corre de esquina en esquina: otro jefe cayó.",
        (_, _) => "Word spreads corner to corner: another boss is down.",
    }
}

pub fn defeat_taunt(stage: usize, lang: Lang) -> &'static str {
    match (stage, lang) {
        (0, Lang::Pt) => "\"Levanta não. O porto já escolheu quem manda.\"",
        (0, Lang::Es) => "\"No te levantes. El puerto ya eligió quién manda.\"",
        (0, _) => "\"Stay down. The harbor already chose who rules.\"",
        (1, Lang::Pt) => "\"Neon apaga fraco. Volta quando souber brilhar.\"",
        (1, Lang::Es) => "\"El neón apaga a los débiles. Vuelve cuando sepas brillar.\"",
        (1, _) => "\"Neon burns out the weak. Come back when you know how to shine.\"",
        (2, Lang::Pt) => "\"A montanha ouviu sua queda. Ela não vai esquecer.\"",
        (2, Lang::Es) => "\"La montaña oyó tu caída. No la olvidará.\"",
        (2, _) => "\"The mountain heard you fall. It won't forget.\"",
        (3, Lang::Pt) => "\"O vulcão não guarda cinzas de covarde.\"",
        (3, Lang::Es) => "\"El volcán no guarda cenizas de cobardes.\"",
        (3, _) => "\"The volcano keeps no ashes of cowards.\"",
        (4, Lang::Pt) => "\"Tão perto do trono... e ainda tão pequeno.\"",
        (4, Lang::Es) => "\"Tan cerca del trono... y aún tan pequeño.\"",
        (4, _) => "\"So close to the throne... and still so small.\"",
        (_, Lang::Pt) => "\"A rua não tem dó de quem hesita.\"",
        (_, Lang::Es) => "\"La calle no perdona a quien duda.\"",
        (_, _) => "\"The street has no mercy for hesitation.\"",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_words_cover_every_stage_and_locale() {
        for stage in 0..5 {
            for lang in [Lang::Pt, Lang::En, Lang::Es] {
                let line = boss_last_words(stage, lang);
                assert!(!line.is_empty(), "stage {stage} lang {lang:?}");
            }
        }
    }

    #[test]
    fn reaction_reflects_pact_choice() {
        let calm = street_reaction(0, Some(0), None, Lang::En);
        let fear = street_reaction(0, Some(1), None, Lang::En);
        let none = street_reaction(0, None, None, Lang::En);
        assert_ne!(calm, fear);
        assert_ne!(calm, none);
        assert_ne!(fear, none);
        assert!(calm.contains("protector"));
        assert!(fear.contains("heavy"));
    }

    #[test]
    fn final_stage_reaction_reflects_mercy() {
        let spare = street_reaction(4, None, Some(true), Lang::En);
        let finish = street_reaction(4, None, Some(false), Lang::En);
        let unset = street_reaction(4, None, None, Lang::En);
        assert_ne!(spare, finish);
        assert_ne!(spare, unset);
        assert!(spare.contains("spark"));
        assert!(finish.contains("iron fist"));
    }

    #[test]
    fn titles_are_localized() {
        assert_eq!(title(Lang::Pt), "TRANSMISSÃO CAÍDA");
        assert_eq!(title(Lang::Es), "TRANSMISIÓN CAÍDA");
        assert_eq!(title(Lang::En), "FALLEN TRANSMISSION");
    }

    #[test]
    fn pact_summary_shows_choices_and_ending() {
        use super::super::pact::Pacts;
        let pacts = Pacts { choices: vec![0, 1, 0] };
        let lang = Lang::En;
        let summary = pact_summary(&pacts, &StoryRun::default(), lang);
        assert!(summary.contains("HAND HIM OVER"), "summary does not contain HAND HIM OVER:\n{}", summary);
        assert!(summary.contains("CHASE THE BOSS"), "summary does not contain CHASE THE BOSS:\n{}", summary);
        assert!(summary.contains("SEND THE WORD"), "summary does not contain SEND THE WORD:\n{}", summary);
        assert!(summary.contains("Iron"), "summary does not contain Iron:\n{}", summary);
    }

    #[test]
    fn defeat_taunts_cover_every_stage() {
        for stage in 0..5 {
            for lang in [Lang::Pt, Lang::En, Lang::Es] {
                let line = defeat_taunt(stage, lang);
                assert!(!line.is_empty(), "stage {stage} lang {lang:?}");
            }
        }
    }
}

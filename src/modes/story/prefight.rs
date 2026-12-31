use super::{Phase, StoryRun, STAGES};
use crate::i18n::tr3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    Boss,
    Hero,
}

pub const PAGES: usize = 4;

pub fn pending(run: &StoryRun) -> bool {
    run.phase == Phase::Intro && run.is_boss_fight() && run.prefight < PAGES
}

fn clean_id(id: &str) -> &str {
    id.trim_start_matches("umf:")
        .rsplit('/')
        .next()
        .unwrap_or(id)
}

fn stage_boss(stage: usize, page: usize) -> &'static str {
    match (stage, page) {
        (0, 0) => tr3(
            "Então foi você que derrubou meus vigias. Os becos me pertencem, intruso.",
            "So you're the one who dropped my lookouts. These alleys belong to me, intruder.",
            "Así que tú derribaste a mis vigías. Estos callejones me pertenecen, intruso.",
        ),
        (0, 2) => tr3(
            "Cada esquina aqui cobra um preço. E hoje você vai pagar com o corpo.",
            "Every corner here charges a price. Today you pay with your body.",
            "Cada esquina aquí cobra un precio. Y hoy pagarás con el cuerpo.",
        ),
        (1, 0) => tr3(
            "O último trem já partiu. Quem desce a estes trilhos não volta para a superfície.",
            "The last train is gone. Whoever steps on these tracks doesn't return to the surface.",
            "El último tren ya se fue. Quien baja a estas vías no vuelve a la superficie.",
        ),
        (1, 2) => tr3(
            "O metrô é meu reino de ferro. Aqui embaixo, seu nome não ecoa.",
            "The subway is my iron kingdom. Down here, your name carries no echo.",
            "El metro es mi reino de hierro. Aquí abajo, tu nombre no hace eco.",
        ),
        (2, 0) => tr3(
            "Você pisa no meu bambuzal como se a floresta não tivesse dentes.",
            "You step into my bamboo grove as if this forest had no teeth.",
            "Pisas mi bambuzal como si este bosque no tuviera colmillos.",
        ),
        (2, 2) => tr3(
            "O vento daqui corta antes da lâmina. Poucos veem o segundo golpe.",
            "The wind here cuts before the blade. Few ever see the second strike.",
            "El viento aquí corta antes que la hoja. Pocos ven el segundo golpe.",
        ),
        (3, 0) => tr3(
            "Fumaça, aço e ordem. Esta usina moe heróis até virarem sucata.",
            "Smoke, steel, and order. This plant grinds heroes into scrap.",
            "Humo, acero y orden. Esta planta muele héroes hasta volverlos chatarra.",
        ),
        (3, 2) => tr3(
            "Meu chefe construiu este império com medo. Você é só mais uma faísca.",
            "My boss built this empire on fear. You're just another spark.",
            "Mi jefe construyó este imperio con miedo. Solo eres otra chispa.",
        ),
        (4, 0) => tr3(
            "Cinco andares de capangas, {hero}. E você ainda respira.",
            "Five floors of thugs, {hero}. And you are still breathing.",
            "Cinco pisos de matones, {hero}. Y sigues respirando.",
        ),
        (4, 2) => tr3(
            "Esta cidade é minha. Você é só barulho na minha cobertura.",
            "This city is mine. You are just noise on my rooftop.",
            "Esta ciudad es mía. Solo eres ruido en mi azotea.",
        ),
        (_, 0) => tr3(
            "Você chegou longe demais. Aqui é o meu território.",
            "You've come too far. This is my territory.",
            "Has llegado demasiado lejos. Este es mi territorio.",
        ),
        _ => tr3(
            "Vire as costas agora, ou eu enterro você aqui.",
            "Turn back now, or I bury you here.",
            "Da la vuelta ahora, o te entierro aquí.",
        ),
    }
}

fn pick(hero_id: &str, n: usize) -> usize {
    let id = clean_id(hero_id);
    let hash = id
        .bytes()
        .fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    (hash as usize) % n.max(1)
}

fn hero_reply(stage: usize, hero_id: &str) -> &'static str {
    let v = pick(hero_id, 3);
    match (stage, v) {
        (0, 0) => tr3(
            "Medo não governa rua nenhuma quando eu estou nela.",
            "Fear rules no street while I'm standing on it.",
            "El miedo no gobierna ninguna calle mientras yo esté en ella.",
        ),
        (0, 1) => tr3(
            "Então abre espaço. Eu vim cobrar a taxa de volta.",
            "Then make room. I came to collect that toll back.",
            "Entonces haz espacio. Vine a cobrar ese peaje de vuelta.",
        ),
        (0, _) => tr3(
            "Se este beco é seu, veio a hora de despejar o dono.",
            "If this alley is yours, it's time to evict the owner.",
            "Si este callejón es tuyo, es hora de desalojar al dueño.",
        ),
        (1, 0) => tr3(
            "Trilho ou não, eu te encontro em qualquer túnel.",
            "Tracks or not, I'll find you in any tunnel.",
            "Vías o no, te encontraré en cualquier túnel.",
        ),
        (1, 1) => tr3(
            "Sem volta? Ótimo. Assim eu não preciso segurar nada.",
            "No way back? Good. Then I don't have to hold anything back.",
            "¿Sin vuelta? Bien. Así no tengo que contenerme.",
        ),
        (1, _) => tr3(
            "Se não há volta, então só existe avançar por cima de você.",
            "If there's no way back, then the only way is through you.",
            "Si no hay vuelta, entonces solo queda pasar por encima de ti.",
        ),
        (2, 0) => tr3(
            "A floresta tem dentes, mas eu sei por onde passar.",
            "The forest has teeth, but I know where to step.",
            "El bosque tiene colmillos, pero yo sé por dónde pasar.",
        ),
        (2, 1) => tr3(
            "Eu já ouvi o seu segundo golpe antes de você pensar nele.",
            "I heard your second strike before you even thought of it.",
            "Oí tu segundo golpe antes de que lo pensaras.",
        ),
        (2, _) => tr3(
            "Então me mostra esse golpe. Eu não vim aqui para desviar para sempre.",
            "Then show me that strike. I didn't come here to dodge forever.",
            "Entonces muéstrame ese golpe. No vine aquí a esquivar para siempre.",
        ),
        (3, 0) => tr3(
            "Faísca? Eu sou a sobrecarga que vai apagar essa usina.",
            "A spark? I'm the overload that's going to shut this plant down.",
            "¿Una chispa? Soy la sobrecarga que va a apagar esta planta.",
        ),
        (3, 1) => tr3(
            "Império nenhum fica de pé quando o chão decide tremer.",
            "No empire stands when the ground decides to shake.",
            "Ningún imperio se mantiene cuando el suelo decide temblar.",
        ),
        (3, _) => tr3(
            "Máquinas não me assustam. Quem puxa as alavancas sangra igual.",
            "Machines don't scare me. Whoever pulls the levers bleeds the same.",
            "Las máquinas no me asustan. Quien mueve las palancas sangra igual.",
        ),
        _ => tr3(
            "Então vamos resolver isso agora.",
            "Then let's settle this now.",
            "Entonces vamos a resolver esto ahora.",
        ),
    }
}

fn hero_resolve(stage: usize, hero_id: &str) -> &'static str {
    let v = pick(hero_id, 3);
    match (stage, v) {
        (0, 0) => tr3(
            "Uma boa direita resolve conversa de dono de rua.",
            "One good right hand settles any street-owner talk.",
            "Una buena derecha arregla cualquier charla de dueño de calle.",
        ),
        (0, 1) => tr3(
            "Preço alto demais. Vou renegociar no soco.",
            "Price is too steep. I'll renegotiate with my fists.",
            "Precio demasiado alto. Voy a renegociar a golpes.",
        ),
        (0, _) => tr3(
            "Primeiro você. Depois eu subo.",
            "You first. Then I climb.",
            "Primero tú. Después subo yo.",
        ),
        (1, 0) => tr3(
            "Então segura: o próximo impacto cai no seu peito.",
            "Then brace yourself: the next hit lands on your chest.",
            "Entonces prepárate: el próximo impacto cae en tu pecho.",
        ),
        (1, 1) => tr3(
            "Seu reino de ferro vai cair antes de me parar.",
            "Your iron kingdom will fall before it stops me.",
            "Tu reino de hierro caerá antes de detenerme.",
        ),
        (1, _) => tr3(
            "Eu faço meu nome ecoar na marra.",
            "I'll make my name echo the hard way.",
            "Haré que mi nombre resuene por las malas.",
        ),
        (2, 0) => tr3(
            "Nenhuma emboscada escapa de quem enxerga o céu.",
            "No ambush escapes someone who can see the sky.",
            "Ninguna emboscada escapa a quien puede ver el cielo.",
        ),
        (2, 1) => tr3(
            "Um golpe calmo basta quando acerta o lugar certo.",
            "One calm strike is enough when it lands in the right place.",
            "Un golpe calmado basta cuando acierta en el lugar correcto.",
        ),
        (2, _) => tr3(
            "Então olha bem. O primeiro já vai ser o último.",
            "Then watch closely. The first one will be the last.",
            "Entonces mira bien. El primero ya será el último.",
        ),
        (3, 0) => tr3(
            "Pode trazer a usina inteira. Eu seguro.",
            "Bring the whole plant. I can hold it.",
            "Trae toda la planta. Yo la aguanto.",
        ),
        (3, 1) => tr3(
            "Hora de desligar você da tomada.",
            "Time to unplug you.",
            "Hora de desconectarte.",
        ),
        (3, _) => tr3(
            "Então apaga essa fumaça. Eu estou passando.",
            "Then clear that smoke. I'm coming through.",
            "Entonces despeja ese humo. Voy pasando.",
        ),
        (4, 0) => tr3(
            "Então desça desse trono. A noite não pertence a você.",
            "Then come down from that throne. The night is not yours.",
            "Entonces baja de ese trono. La noche no te pertenece.",
        ),
        (4, 1) => tr3(
            "Cidade pequena demais para dois monstros. Some você.",
            "City's too small for two monsters. You're the one who goes.",
            "Ciudad demasiado pequeña para dos monstruos. Tú desapareces.",
        ),
        (4, _) => tr3(
            "Então vamos ver quem faz mais barulho.",
            "Then let's see who makes more noise.",
            "Entonces veamos quién hace más ruido.",
        ),
        (_, _) => tr3("Acabou a conversa.", "Talk is over.", "Se acabó la charla."),
    }
}

pub fn line_for(run: &StoryRun, hero_id: &str, page: usize) -> (Speaker, String) {
    let stage = run.stage.min(STAGES.len().saturating_sub(1));
    match page {
        0 | 2 => (Speaker::Boss, stage_boss(stage, page).to_string()),
        1 => {
            if stage >= STAGES.len().saturating_sub(1) {
                (
                    Speaker::Hero,
                    super::pact::rooftop_template(run).to_string(),
                )
            } else {
                (Speaker::Hero, hero_reply(stage, hero_id).to_string())
            }
        }
        _ => (Speaker::Hero, hero_resolve(stage, hero_id).to_string()),
    }
}

pub fn line(run: &StoryRun, page: usize) -> (Speaker, String) {
    line_for(run, "", page)
}

pub fn fill(text: &str, hero: &str, boss: &str) -> String {
    text.replace("{hero}", hero).replace("{boss}", boss)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dialogue_gates_every_boss_intro() {
        let mut run = StoryRun::default();
        assert!(!pending(&run));
        run.wave = run.stage_wave_count();
        assert!(pending(&run));
        run.prefight = PAGES;
        assert!(!pending(&run));
    }

    #[test]
    fn final_boss_still_gates() {
        let mut run = StoryRun::default();
        run.stage = STAGES.len() - 1;
        run.wave = run.stage_def().waves.len();
        assert!(pending(&run));
    }

    #[test]
    fn every_stage_has_all_pages_filled() {
        for stage in 0..STAGES.len() {
            let mut run = StoryRun::default();
            run.stage = stage;
            run.wave = run.stage_wave_count();
            for page in 0..PAGES {
                let (speaker, text) = line(&run, page);
                let expected = if page == 0 || page == 2 {
                    Speaker::Boss
                } else {
                    Speaker::Hero
                };
                assert_eq!(speaker, expected);
                let filled = fill(&text, "Hero", "Boss");
                assert!(!filled.is_empty());
                assert!(!filled.contains("{hero}"));
                assert!(!filled.contains("{boss}"));
            }
        }
    }

    #[test]
    fn character_specific_lines_vary_by_hero_id() {
        let mut run = StoryRun::default();
        run.stage = 0;
        run.wave = run.stage_wave_count();
        let samples = [
            "alpha", "bravo", "charlie", "delta", "echo", "foxtrot", "golf",
        ];
        let lines: Vec<String> = samples.iter().map(|id| line_for(&run, id, 1).1).collect();
        assert!(lines.iter().all(|l| !l.is_empty()));
        let unique: std::collections::BTreeSet<&str> = lines.iter().map(String::as_str).collect();
        assert!(
            unique.len() >= 2,
            "expected hero-specific variation, got {:?}",
            unique
        );
    }

    #[test]
    fn final_boss_page_one_keeps_pact_flavor() {
        let mut run = StoryRun::default();
        run.stage = STAGES.len() - 1;
        run.wave = run.stage_wave_count();
        let (speaker, text) = line_for(&run, "hero_alpha", 1);
        assert_eq!(speaker, Speaker::Hero);
        assert!(!text.is_empty());
    }
}

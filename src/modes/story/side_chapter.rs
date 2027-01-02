use super::branch::{self, Road};
use super::pact;
use super::{Phase, StoryRun};

pub const SEEN_BITS: u8 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Pact(usize),
    Road(usize),
    Rematch,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub kind: Kind,
    pub title: String,
    pub subtitle: String,
    pub hero: String,
    pub guest: String,
    pub lines: Vec<String>,
    pub reward_life: f32,
    pub reward_score: i64,
    pub stamp: String,
}

pub fn pending(run: &StoryRun, hero_id: &str) -> Option<Kind> {
    if run.phase != Phase::Cleared || run.campfire != super::campfire::DONE {
        return None;
    }
    let cleared = run.stage.checked_sub(1)?;
    if cleared < pact::PACT_STAGES {
        let bit = cleared as u8;
        if run.pacts.choice(cleared).is_some() && run.side_seen & (1 << bit) == 0 {
            return Some(Kind::Pact(cleared));
        }
    }
    if let Some(point) = branch::point_index(cleared) {
        let bit = (pact::PACT_STAGES + point) as u8;
        if run.branch_choices.len() == point + 1 && run.side_seen & (1 << bit) == 0 {
            return Some(Kind::Road(point));
        }
    }
    super::side_chapter_rematch::pending_bit(run, hero_id)
}

pub fn mark_seen(run: &mut StoryRun, kind: Kind) {
    let bit = match kind {
        Kind::Pact(i) => i as u8,
        Kind::Road(i) => (pact::PACT_STAGES + i) as u8,
        Kind::Rematch => super::side_chapter_rematch::BIT,
    };
    if bit < SEEN_BITS {
        run.side_seen |= 1 << bit;
    }
}

pub fn apply_reward(run: &mut StoryRun, scene: &Scene) {
    run.life = (run.life + scene.reward_life).clamp(0.0, 1.0);
    run.score += scene.reward_score;
}

pub fn scene(run: &StoryRun, hero_id: &str, hero_name: &str) -> Option<Scene> {
    let kind = pending(run, hero_id)?;
    Some(build(kind, run, hero_id, hero_name))
}

pub fn build(kind: Kind, run: &StoryRun, hero_id: &str, hero_name: &str) -> Scene {
    let id = hero_id.strip_prefix("umf:").unwrap_or(hero_id);
    let hero = hero_name.trim();
    let hero = if hero.is_empty() { "Fighter" } else { hero };
    match kind {
        Kind::Pact(stage) => pact_scene(stage, run.pacts.choice(stage).unwrap_or(0), id, hero),
        Kind::Road(point) => road_scene(
            point,
            run.branch_choices.get(point).copied().unwrap_or(0),
            id,
            hero,
        ),
        Kind::Rematch => super::side_chapter_rematch::build(hero_id, hero),
    }
}

fn pact_scene(stage: usize, side: u8, id: &str, hero: &str) -> Scene {
    let guest = match (stage, side) {
        (0, 0) => tr3("Mestre Ryo", "Master Ryo", "Maestro Ryo"),
        (0, _) => tr3("Razor", "Razor", "Razor"),
        (1, 0) => tr3("Shion", "Shion", "Shion"),
        (1, _) => tr3("Phantom", "Phantom", "Phantom"),
        (2, 0) => tr3("Suzume", "Suzume", "Suzume"),
        _ => tr3("O Vigia", "The Watcher", "El Vigía"),
    };
    let (title, subtitle) = pact_title(stage, side);
    let lines = pact_lines(stage, side, id, hero, guest);
    let (reward_life, reward_score) = match (stage, side) {
        (0, 0) => (0.05, 250),
        (0, _) => (0.0, 600),
        (1, 0) => (0.06, 300),
        (1, _) => (0.0, 900),
        (2, 0) => (0.08, 400),
        _ => (0.0, 1000),
    };
    let stamp = tr3("CAPÍTULO LATERAL", "SIDE CHAPTER", "CAPÍTULO LATERAL").to_string();
    Scene { kind: Kind::Pact(stage), title, subtitle, hero: hero.to_string(), guest: guest.to_string(), lines, reward_life, reward_score, stamp }
}

fn pact_title(stage: usize, side: u8) -> (String, String) {
    match (stage, side) {
        (0, 0) => (
            tr3("A Lanterna do Órfão", "The Orphan's Lantern", "La Linterna del Huérfano")
            .into(),
            tr3("Um pacto de misericórdia abre uma porta.", "A pact of mercy opens a door.", "Un pacto de piedad abre una puerta.")
            .into(),
        ),
        (0, _) => (
            tr3("O Aviso de Razor", "Razor's Warning", "La Advertencia de Razor")
            .into(),
            tr3("A ameaça escolhida responde na sombra.", "The chosen threat answers from the shadows.", "La amenaza elegida responde desde la sombra.")
            .into(),
        ),
        (1, 0) => (
            tr3("O Juramento do Beco", "The Alley Oath", "El Juramento del Callejón")
            .into(),
            tr3("Uma aliada lembra por que você luta.", "An ally remembers why you fight.", "Una aliada recuerda por qué luchas.")
            .into(),
        ),
        (1, _) => (tr3("Rastro Fantasma", "Phantom Trail", "Rastro Fantasma").into(), tr3("O risco atrai olhos perigosos.", "Risk draws dangerous eyes.", "El riesgo atrae miradas peligrosas.") .into(),),
        (2, 0) => (
            tr3("Promessa de Suzume", "Suzume's Promise", "La Promesa de Suzume")
            .into(),
            tr3("A calma antes do chefe vira força.", "Calm before the boss becomes strength.", "La calma antes del jefe se vuelve fuerza.")
            .into(),
        ),
        _ => (
            tr3("Sombra no Telhado", "Shadow on the Rooftop", "Sombra en la Azotea")
            .into(),
            tr3("O caminho duro cobra seu preço.", "The hard road takes its toll.", "El camino duro cobra su precio.")
            .into(),
        ),
    }
}

fn pact_lines(stage: usize, side: u8, id: &str, hero: &str, guest: &str) -> Vec<String> {
    let me = hero_line(id, hero);
    match (stage, side) {
        (0, 0) => vec![format!("{guest}: {}", tr3("Você poupou os fracos. A cidade percebe.", "You spared the weak. The city notices.", "Perdonaste a los débiles. La ciudad lo nota.")),
            me,
            format!("{guest}: {}", tr3("Leve isto. Uma luz pequena ainda guia.", "Take this. A small light still guides.", "Toma esto. Una luz pequeña aún guía."))],
        (0, _) => vec![format!("{guest}: {}", tr3("Então você escolheu o sangue. Eu respeito.", "So you chose blood. I respect it.", "Así que elegiste sangre. Lo respeto.")),
            me,
            format!("{guest}: {}", tr3("Mas na próxima esquina, eu também vou lutar.", "But at the next corner, I'll be fighting too.", "Pero en la próxima esquina, yo también pelearé."))],
        (1, 0) => vec![format!("{guest}: {}", tr3("Eu vi você chamar ajuda. Isso não é fraqueza.", "I saw you call for help. That is not weakness.", "Te vi pedir ayuda. Eso no es debilidad.")),
            me,
            format!("{guest}: {}", tr3("Quando o chefe cair, lembre de quem ficou ao seu lado.", "When the boss falls, remember who stood with you.", "Cuando caiga el jefe, recuerda quién estuvo a tu lado."))],
        (1, _) => vec![format!("{guest}: {}", tr3("Você farejou perigo por pontos. Corajoso.", "You chased danger for points. Bold.", "Fuiste tras el peligro por puntos. Valiente.")),
            me,
            format!("{guest}: {}", tr3("Só não confunda coragem com pressa.", "Just don't confuse courage with haste.", "Solo no confundas valor con prisa."))],
        (2, 0) => vec![format!("{guest}: {}", tr3("A rua ficou quieta por sua causa.", "The street went quiet because of you.", "La calle quedó en silencio por ti.")),
            me,
            format!("{guest}: {}", tr3("Respira. O último ato precisa de coração inteiro.", "Breathe. The last act needs your whole heart.", "Respira. El último acto necesita todo tu corazón."))],
        _ => vec![format!("{guest}: {}", tr3("Você pegou o atalho mais sombrio.", "You took the darkest shortcut.", "Tomaste el atajo más oscuro.")),
            me,
            format!("{guest}: {}", tr3("Se sobreviver, ninguém vai duvidar de você.", "If you survive, no one will doubt you.", "Si sobrevives, nadie dudará de ti."))],
    }
}

fn road_scene(point: usize, road: u8, id: &str, hero: &str) -> Scene {
    let road = Road::from_u8(road).unwrap_or(Road::Main);
    let guest = match (point, road) {
        (0, Road::Main) => tr3("O Mensageiro", "The Messenger", "El Mensajero"),
        (0, Road::Alternate) => tr3("A Batedora", "The Scout", "La Exploradora"),
        (_, Road::Main) => tr3("O Veterano", "The Veteran", "El Veterano"),
        (_, Road::Alternate) => tr3("A Caçadora", "The Huntress", "La Cazadora"),
    };
    let title = match road {
        Road::Main => tr3("A Estrada Direta", "The Straight Road", "El Camino Directo"),
        Road::Alternate => tr3("O Desvio Perigoso", "The Dangerous Detour", "El Desvío Peligroso"),
    }
    .to_string();
    let subtitle = match (point, road) {
        (0, Road::Main) => tr3("Você manteve o foco no alvo.", "You kept your eyes on the target.", "Mantuviste la mirada en el objetivo.")
        .into(),
        (0, Road::Alternate) => tr3("O desvio promete glória e cicatrizes.", "The detour promises glory and scars.", "El desvío promete gloria y cicatrices.")
        .into(),
        (_, Road::Main) => tr3("Sem desvios, só a verdade da luta.", "No detours, only the truth of the fight.", "Sin desvíos, solo la verdad de la pelea.")
        .into(),
        (_, Road::Alternate) => tr3("O caminho longo revela outro inimigo.", "The long road reveals another enemy.", "El camino largo revela otro enemigo.")
        .into(),
    };
    let me = hero_line(id, hero);
    let lines = match road {
        Road::Main => vec![format!("{guest}: {}", tr3("Você não se distraiu. Isso assusta seus inimigos.", "You didn't get distracted. That scares your enemies.", "No te distrajiste. Eso asusta a tus enemigos.")),
            me,
            format!("{guest}: {}", tr3("Siga. O chefe já sente seus passos.", "Go on. The boss can already feel your steps.", "Sigue. El jefe ya siente tus pasos."))],
        Road::Alternate => vec![format!("{guest}: {}", tr3("Poucos pegam esse desvio. Menos ainda voltam.", "Few take this detour. Fewer come back.", "Pocos toman este desvío. Menos regresan.")),
            me,
            format!("{guest}: {}", tr3("Mas os que voltam carregam uma história maior.", "But those who return carry a bigger story.", "Pero quienes regresan traen una historia más grande."))],
    };
    let (reward_life, reward_score) = match road {
        Road::Main => (0.04, 200),
        Road::Alternate => (0.0, 500),
    };
    let stamp = tr3("CAPÍTULO LATERAL", "SIDE CHAPTER", "CAPÍTULO LATERAL").to_string();
    Scene { kind: Kind::Road(point), title, subtitle, hero: hero.to_string(), guest: guest.to_string(), lines, reward_life, reward_score, stamp }
}

fn hero_line(id: &str, hero: &str) -> String {
    match id {
        "kfm" | "kungfumaster" => tr3("Kung Fu Man: Eu escuto. Mas minha resposta é no ringue.", "Kung Fu Man: I hear you. But my answer is in the ring.", "Kung Fu Man: Te escucho. Pero mi respuesta está en el ring.")
        .to_string(),
        "kyo" => format!("{hero}: {}", tr3("Chama ou sombra, eu passo por cima.", "Flame or shadow, I'm going through.", "Llama o sombra, voy a pasar.")),
        "iori" => format!("{hero}: {}", tr3("Saia do meu caminho antes que eu esqueça a misericórdia.", "Get out of my way before I forget mercy.", "Fuera de mi camino antes de que olvide la piedad.")),
        "terry" => format!("{hero}: {}", tr3("Ok! Mais uma história pra contar na South Town.", "OK! Another story to tell in South Town.", "¡Ok! Otra historia para contar en South Town.")),
        "mai" => format!("{hero}: {}", tr3("Estilo e coragem. É assim que eu venço.", "Style and courage. That's how I win.", "Estilo y coraje. Así es como gano.")),
        _ => format!("{hero}: {}", tr3("Eu não vou esquecer esse encontro.", "I won't forget this encounter.", "No olvidaré este encuentro.")),
    }
}

fn tr3<'a>(pt: &'a str, en: &'a str, es: &'a str) -> &'a str {
    crate::i18n::tr3(pt, en, es)
}

#[cfg(test)]
#[path = "side_chapter_tests.rs"]
mod tests;

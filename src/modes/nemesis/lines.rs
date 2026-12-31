use super::{How, Nemesis, Rise};
use crate::i18n::{fill, tr3};
use ume_engine::matchs::Technique;

fn told(template: &str, nemesis: &Nemesis, hero: &str) -> String {
    let memory = &nemesis.memory;
    let place = crate::i18n::stage_names::shown(&memory.place);
    let place = place.split(" — ").next().unwrap_or(place);
    let (wins, falls, seconds) = (
        nemesis.wins.to_string(),
        nemesis.falls.to_string(),
        memory.seconds.max(1).to_string(),
    );
    fill(
        template,
        &[
            ("hero", hero),
            ("then", &memory.hero),
            ("place", place),
            ("wins", &wins),
            ("falls", &falls),
            ("seconds", &seconds),
            ("name", &nemesis.name),
        ],
    )
}

pub fn heading(rise: Rise) -> &'static str {
    match rise {
        Rise::Born => tr3("NASCE UM NÊMESIS", "A NEMESIS IS BORN", "NACE UN NÉMESIS"),
        Rise::Stronger => tr3(
            "SEU NÊMESIS FICOU MAIS FORTE",
            "YOUR NEMESIS GREW STRONGER",
            "TU NÉMESIS ES MÁS FUERTE",
        ),
        Rise::Returned => tr3(
            "SEU NÊMESIS VOLTOU DO CHÃO",
            "YOUR NEMESIS GOT BACK UP",
            "TU NÉMESIS SE LEVANTÓ",
        ),
    }
}

pub fn fall(nemesis: &Nemesis) -> String {
    let template = match nemesis.memory.how {
        How::Clock => tr3(
            "{place}. O tempo acabou e {name} ficou de pé.",
            "{place}. Time ran out and {name} was still standing.",
            "{place}. El tiempo acabó y {name} seguía en pie.",
        ),
        How::Swift => tr3(
            "{place}. Bastaram {seconds} segundos.",
            "{place}. It took {seconds} seconds.",
            "{place}. Bastaron {seconds} segundos.",
        ),
        How::Untouched => tr3(
            "{place}. Quase nenhum golpe seu entrou.",
            "{place}. Almost none of your hits landed.",
            "{place}. Casi ninguno de tus golpes entró.",
        ),
        How::Hair => tr3(
            "{place}. Faltou um golpe.",
            "{place}. One hit short.",
            "{place}. Faltó un golpe.",
        ),
        How::Fair => tr3(
            "{place}. {then} caiu diante de {name}.",
            "{place}. {then} fell to {name}.",
            "{place}. {then} cayó ante {name}.",
        ),
    };
    told(template, nemesis, &nemesis.memory.hero)
}

pub fn boast(nemesis: &Nemesis, rise: Rise) -> String {
    let template = match (rise, nemesis.memory.how) {
        (Rise::Stronger, _) if nemesis.wins >= 3 => tr3(
            "{wins} vezes, {hero}. Já perdeu a graça.",
            "{wins} times, {hero}. It stopped being funny.",
            "{wins} veces, {hero}. Ya perdió la gracia.",
        ),
        (Rise::Stronger, _) => tr3(
            "De novo no chão, {hero}? Eu aprendo. E você?",
            "Down again, {hero}? I learn. Do you?",
            "¿Otra vez en el suelo, {hero}? Yo aprendo. ¿Y tú?",
        ),
        (Rise::Returned, _) => tr3(
            "Você me derrubou uma vez. Olha quem está no chão agora.",
            "You put me down once. Look who is on the floor now.",
            "Me derribaste una vez. Mira quién está en el suelo ahora.",
        ),
        (_, How::Hair) => tr3(
            "Essa cicatriz é sua. Eu vou devolver.",
            "This scar is yours. I will give it back.",
            "Esta cicatriz es tuya. Te la voy a devolver.",
        ),
        (_, How::Swift) => tr3(
            "Já acabou? Eu nem aqueci.",
            "Over already? I had not warmed up.",
            "¿Ya acabó? Ni calenté.",
        ),
        (_, How::Clock) => tr3(
            "Eu tenho o dia todo, {hero}.",
            "I have all day, {hero}.",
            "Tengo todo el día, {hero}.",
        ),
        _ => tr3(
            "Guarde o meu nome, {hero}. Eu já guardei o seu.",
            "Remember my name, {hero}. I remember yours.",
            "Guarda mi nombre, {hero}. Yo ya guardé el tuyo.",
        ),
    };
    told(template, nemesis, &nemesis.memory.hero)
}

pub fn ambush(nemesis: &Nemesis, hero: &str, hero_id: &str) -> String {
    let template = if nemesis.memory.hero_id != hero_id {
        tr3(
            "{place}. Foi lá que {then} caiu. Mandaram você no lugar?",
            "{then} fell at {place}. So they sent you instead?",
            "{place}. Ahí cayó {then}. ¿Te mandaron en su lugar?",
        )
    } else if nemesis.falls > 0 {
        tr3(
            "{wins} a {falls}, {hero}. Você me derrubou e eu levantei.",
            "{wins} to {falls}, {hero}. You put me down and I got up.",
            "{wins} a {falls}, {hero}. Me derribaste y me levanté.",
        )
    } else if nemesis.wins >= 3 {
        tr3(
            "{wins} a zero, {hero}. Quer mesmo continuar contando?",
            "{wins} to zero, {hero}. Do you really want to keep counting?",
            "{wins} a cero, {hero}. ¿De verdad quieres seguir contando?",
        )
    } else {
        match nemesis.memory.how {
            How::Clock => tr3(
                "{place}, lembra? O relógio decidiu. Hoje quem decide sou eu!",
                "The clock decided at {place}. Today I decide!",
                "{place}, ¿recuerdas? El reloj decidió. ¡Hoy decido yo!",
            ),
            How::Swift => tr3(
                "{place}. {seconds} segundos, foi o que você durou.",
                "{seconds} seconds. That is how long you lasted at {place}.",
                "{place}. {seconds} segundos, eso duraste.",
            ),
            How::Untouched => tr3(
                "{place}, {hero}. Eu nem suei. Treinou desta vez?",
                "I did not even sweat at {place}, {hero}. Did you train this time?",
                "{place}, {hero}. Ni sudé. ¿Entrenaste esta vez?",
            ),
            How::Hair => tr3(
                "{place}. Faltou pouco, {hero}. Pouco não enterra ninguém.",
                "It was close at {place}, {hero}. Close buries nobody.",
                "{place}. Faltó poco, {hero}. Poco no entierra a nadie.",
            ),
            How::Fair => tr3(
                "{place}. Lembra, {hero}? A cicatriz lembra.",
                "Remember {place}, {hero}? The scar does.",
                "{place}. ¿Recuerdas, {hero}? La cicatriz sí.",
            ),
        }
    };
    told(template, nemesis, hero)
}

pub fn answer(nemesis: &Nemesis, hero: &str) -> String {
    let template = match nemesis.memory.seconds.wrapping_add(nemesis.wins) % 3 {
        0 => tr3(
            "Ótimo. Eu estava procurando você!",
            "Good. I was looking for you!",
            "Bien. ¡Te estaba buscando!",
        ),
        1 => tr3(
            "Desta vez a marca nova fica em você.",
            "This time the new mark is on you.",
            "Esta vez la marca nueva te la llevas tú.",
        ),
        _ => tr3(
            "Fala menos. Levanta a guarda!",
            "Less talking. Guard up!",
            "Habla menos. ¡Sube la guardia!",
        ),
    };
    told(template, nemesis, hero)
}

pub fn surrender(nemesis: &Nemesis, hero: &str) -> String {
    let template = if nemesis.falls > 1 {
        tr3(
            "Tá... de novo você. Eu ainda levanto.",
            "Fine... you again. I will still get up.",
            "Vale... otra vez tú. Aún me levanto.",
        )
    } else {
        tr3(
            "Tá... essa foi sua, {hero}.",
            "Fine... that one was yours, {hero}.",
            "Vale... esta fue tuya, {hero}.",
        )
    };
    told(template, nemesis, hero)
}

pub fn closure(nemesis: &Nemesis) -> String {
    let template = if nemesis.wins == 1 {
        tr3(
            "Uma derrota. Uma vingança. A conta fechou.",
            "One defeat. One revenge. The bill is paid.",
            "Una derrota. Una venganza. La cuenta está saldada.",
        )
    } else {
        tr3(
            "{wins} derrotas para chegar a esta página.",
            "{wins} defeats to reach this page.",
            "{wins} derrotas para llegar a esta página.",
        )
    };
    told(template, nemesis, &nemesis.memory.hero)
}

pub fn technique(technique: Technique) -> (&'static str, &'static str) {
    match technique {
        Technique::Wave => (
            tr3("RASTRO DE ÓDIO", "TRAIL OF HATE", "RASTRO DE ODIO"),
            tr3(
                "Uma onda corre pelo chão. Pule.",
                "A wave runs along the floor. Jump.",
                "Una ola corre por el suelo. Salta.",
            ),
        ),
        Technique::ShadowStep => (
            tr3("PASSO DA SOMBRA", "SHADOW STEP", "PASO DE SOMBRA"),
            tr3(
                "Some e aparece nas suas costas. Vire a guarda.",
                "Vanishes and appears behind you. Turn your guard.",
                "Desaparece y sale a tu espalda. Gira la guardia.",
            ),
        ),
        Technique::Rain => (
            tr3("CHUVA DE LÂMINAS", "BLADE RAIN", "LLUVIA DE HOJAS"),
            tr3(
                "Lâminas caem onde você está. Ande.",
                "Blades fall where you stand. Move.",
                "Caen hojas donde estás. Muévete.",
            ),
        ),
        Technique::LastBreath => (
            tr3("ÚLTIMO FÔLEGO", "LAST BREATH", "ÚLTIMO ALIENTO"),
            tr3(
                "Quase no chão, recupera vida. Bata antes que termine.",
                "Nearly beaten, it heals. Hit before it ends.",
                "Casi en el suelo, recupera vida. Golpea antes de que acabe.",
            ),
        ),
    }
}

pub fn broken() -> &'static str {
    tr3("INTERROMPIDO!", "INTERRUPTED!", "¡INTERRUMPIDO!")
}

pub fn title() -> &'static str {
    tr3("NÊMESIS", "NEMESIS", "NÉMESIS")
}

pub fn level(nemesis: &Nemesis) -> String {
    format!("{} {}", tr3("NÍVEL", "LEVEL", "NIVEL"), nemesis.level)
}

pub fn learned() -> &'static str {
    tr3("GOLPE NOVO", "NEW MOVE", "GOLPE NUEVO")
}

pub fn harder() -> (&'static str, &'static str) {
    (
        tr3("SEM PIEDADE", "NO MERCY", "SIN PIEDAD"),
        tr3(
            "Já sabe os quatro golpes. Agora usa cada um mais vezes.",
            "Knows all four moves. Now uses them more often.",
            "Ya sabe los cuatro golpes. Ahora los usa más veces.",
        ),
    )
}

pub fn returns() -> &'static str {
    tr3("EMBOSCADA!", "AMBUSH!", "¡EMBOSCADA!")
}

pub fn revenge() -> &'static str {
    tr3("VINGANÇA!", "REVENGE!", "¡VENGANZA!")
}

pub fn promise() -> &'static str {
    tr3(
        "Vai voltar quando você menos esperar.",
        "Will be back when you least expect it.",
        "Volverá cuando menos lo esperes.",
    )
}

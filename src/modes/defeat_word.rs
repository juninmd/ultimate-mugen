use crate::boss::clean_id;
use crate::i18n::{fill, tr3};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Word {
    pub line: String,
    pub reply: String,
}

pub fn due(last: Option<usize>, rung: usize, len: usize) -> bool {
    rung < len && last != Some(rung)
}

fn names<'a>(hero: &'a str, foe: &'a str) -> [(&'a str, &'a str); 2] {
    [("hero", hero), ("foe", foe)]
}

fn special(hero: &str, foe: &str) -> Option<(&'static str, &'static str)> {
    match (hero, foe) {
        ("kaito", "akio") => Some((
            tr3(
                "Você me pegou dessa vez, {foe}... mas o dragão só aprende apanhando.",
                "You got me this time, {foe}... but the dragon only learns by taking hits.",
                "Me atrapaste esta vez, {foe}... pero el dragón solo aprende recibiendo golpes.",
            ),
            tr3(
                "Então levanta, {hero}. O trovão ainda quer revanche.",
                "Then get up, {hero}. Thunder still wants a rematch.",
                "Entonces levántate, {hero}. El trueno todavía quiere revancha.",
            ),
        )),
        ("akio", "kaito") => Some((
            tr3(
                "Droga, {foe}... seu punho pesa mesmo. Mas eu volto mais rápido.",
                "Damn, {foe}... that fist really is heavy. But I'll be back faster.",
                "Maldición, {foe}... ese puño sí que pesa. Pero volveré más rápido.",
            ),
            tr3(
                "Velocidade sem raiz cai, {hero}. Treina e volta.",
                "Speed without roots falls, {hero}. Train and return.",
                "La velocidad sin raíces cae, {hero}. Entrena y vuelve.",
            ),
        )),
        ("shion", "suzume") => Some((
            tr3(
                "Sua luz passou pela minha sombra, {foe}... mas a noite sempre retorna.",
                "Your light cut through my shadow, {foe}... but night always returns.",
                "Tu luz atravesó mi sombra, {foe}... pero la noche siempre regresa.",
            ),
            tr3(
                "E a aurora vai te esperar de pé, {hero}.",
                "And dawn will be waiting for you standing, {hero}.",
                "Y el amanecer te esperará de pie, {hero}.",
            ),
        )),
        ("suzume", "shion") => Some((
            tr3(
                "Sua lâmina achou meu coração, {foe}... mas a aurora não apaga fácil.",
                "Your blade found my heart, {foe}... but dawn is not easy to snuff out.",
                "Tu hoja encontró mi corazón, {foe}... pero el amanecer no se apaga fácil.",
            ),
            tr3(
                "Então volte com mais luz, {hero}. Eu estarei na sombra.",
                "Then come back with more light, {hero}. I'll be in the shadows.",
                "Entonces vuelve con más luz, {hero}. Estaré en las sombras.",
            ),
        )),
        _ => None,
    }
}

fn hero_line(hero: &str) -> &'static str {
    match hero {
        "kaito" => tr3(
            "Eu caí, {foe}... mas o Punho do Dragão não fica no chão por muito tempo.",
            "I fell, {foe}... but the Dragon Fist doesn't stay down for long.",
            "Caí, {foe}... pero el Puño del Dragón no se queda en el suelo mucho tiempo.",
        ),
        "shion" => tr3(
            "Um corte errado, {foe}... e a lâmina aprende. Na próxima, eu não erro.",
            "One wrong cut, {foe}... and the blade learns. Next time, I won't miss.",
            "Un corte errado, {foe}... y la hoja aprende. La próxima, no fallo.",
        ),
        "akio" => tr3(
            "Ok, {foe}, você me pegou! Respira... que na próxima eu chego antes.",
            "Okay, {foe}, you got me! Catch your breath... next time I'll arrive first.",
            "¡Vale, {foe}, me atrapaste! Respira... que la próxima llego antes.",
        ),
        "suzume" => tr3(
            "A luz vacilou hoje, {foe}. Mas até a aurora tropeça antes de nascer.",
            "The light wavered today, {foe}. But even dawn stumbles before it rises.",
            "La luz vaciló hoy, {foe}. Pero hasta el amanecer tropieza antes de nacer.",
        ),
        "bruno" => tr3(
            "Belo golpe, {foe}... mas campeão de verdade levanta até o sino parar.",
            "Nice hit, {foe}... but a real champ gets up until the bell stops.",
            "Buen golpe, {foe}... pero un campeón de verdad se levanta hasta que pare la campana.",
        ),
        "sylene" => tr3(
            "O gelo rachou hoje, {foe}. Mas o inverno sempre volta mais frio.",
            "The ice cracked today, {foe}. But winter always returns colder.",
            "El hielo se agrietó hoy, {foe}. Pero el invierno siempre vuelve más frío.",
        ),
        "volta" => tr3(
            "Curto-circuito em mim, {foe}! Dá um minuto... e eu recarrego.",
            "Short circuit on me, {foe}! Give me a minute... and I'll recharge.",
            "¡Cortocircuito en mí, {foe}! Dame un minuto... y me recargo.",
        ),
        "lian" => tr3(
            "Hoje a correnteza me levou, {foe}. Mas a água sempre acha outro caminho.",
            "Today the current took me, {foe}. But water always finds another way.",
            "Hoy la corriente me llevó, {foe}. Pero el agua siempre encuentra otro camino.",
        ),
        _ => tr3(
            "Você venceu esta, {foe}. Guarda essa vitória — eu volto por ela.",
            "You won this one, {foe}. Keep that victory — I'm coming back for it.",
            "Ganaste esta, {foe}. Guarda esa victoria — vuelvo por ella.",
        ),
    }
}

fn boss_line(hero: &str) -> &'static str {
    match hero {
        "kaito" => tr3(
            "Seu trono ainda está de pé, {foe}... mas eu senti o chão tremer.",
            "Your throne still stands, {foe}... but I felt the ground shake.",
            "Tu trono sigue en pie, {foe}... pero sentí temblar el suelo.",
        ),
        "shion" => tr3(
            "Ainda não foi desta, {foe}. Mas até a sombra mais densa deixa um corte.",
            "Not this time, {foe}. But even the thickest shadow takes a cut.",
            "Aún no fue esta vez, {foe}. Pero hasta la sombra más densa recibe un corte.",
        ),
        "akio" => tr3(
            "Ok, {foe}, você é rápido também... na próxima eu vou te deixar em câmera lenta.",
            "Okay, {foe}, you're fast too... next time I'll leave you in slow motion.",
            "Vale, {foe}, tú también eres rápido... la próxima te dejo en cámara lenta.",
        ),
        "suzume" => tr3(
            "A noite engoliu minha luz, {foe}. Mas o amanhecer nunca desiste.",
            "The night swallowed my light, {foe}. But dawn never gives up.",
            "La noche tragó mi luz, {foe}. Pero el amanecer nunca se rinde.",
        ),
        "bruno" => tr3(
            "Você é forte, {foe}... mas eu já levantei de golpes piores.",
            "You're strong, {foe}... but I've gotten up from worse hits.",
            "Eres fuerte, {foe}... pero ya me he levantado de golpes peores.",
        ),
        "sylene" => tr3(
            "Sua coroa pesa, {foe}. Mas até diamante trinca no frio certo.",
            "Your crown is heavy, {foe}. But even diamond cracks in the right cold.",
            "Tu corona pesa, {foe}. Pero hasta el diamante se agrieta con el frío correcto.",
        ),
        "volta" => tr3(
            "Quase te desliguei, {foe}! Na próxima, a sobrecarga é toda sua.",
            "Almost shut you down, {foe}! Next time, the overload is all yours.",
            "¡Casi te apago, {foe}! La próxima, la sobrecarga es toda tuya.",
        ),
        "lian" => tr3(
            "Seu muro é alto, {foe}. Mas a água não sobe — ela contorna.",
            "Your wall is high, {foe}. But water doesn't climb — it flows around.",
            "Tu muro es alto, {foe}. Pero el agua no sube — rodea.",
        ),
        _ => tr3(
            "Você me derrotou, {foe}. Mas cada queda me mostra como te alcançar.",
            "You defeated me, {foe}. But every fall shows me how to reach you.",
            "Me derrotaste, {foe}. Pero cada caída me muestra cómo alcanzarte.",
        ),
    }
}

fn foe_reply(foe: &str, boss: bool) -> &'static str {
    if boss {
        return tr3(
            "Volte quando seu nome pesar tanto quanto sua coragem, {hero}.",
            "Return when your name carries as much weight as your courage, {hero}.",
            "Vuelve cuando tu nombre pese tanto como tu coraje, {hero}.",
        );
    }
    if foe.starts_with("npc_") {
        return tr3(
            "Nada pessoal, {hero}. Eu só fiz o meu trabalho.",
            "Nothing personal, {hero}. I was just doing my job.",
            "Nada personal, {hero}. Solo hacía mi trabajo.",
        );
    }
    tr3(
        "Levanta, {hero}. Uma vitória sem revanche não tem gosto.",
        "Get up, {hero}. A win without a rematch has no taste.",
        "Levántate, {hero}. Una victoria sin revancha no tiene sabor.",
    )
}

pub fn compose(hero_id: &str, hero: &str, foe_id: &str, foe: &str, boss: bool) -> Word {
    let (hero_id, foe_id) = (clean_id(hero_id), clean_id(foe_id));
    let (line, reply) = if boss {
        (boss_line(hero_id), foe_reply(foe_id, true))
    } else {
        match special(hero_id, foe_id) {
            Some(lines) => lines,
            None => (hero_line(hero_id), foe_reply(foe_id, false)),
        }
    };
    let n = names(hero, foe);
    Word {
        line: fill(line, &n),
        reply: fill(reply, &n),
    }
}

#[cfg(test)]
#[path = "defeat_word_tests.rs"]
mod tests;

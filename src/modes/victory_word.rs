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
                "Você foi rápido como o trovão, {foe}. Mas hoje o dragão voou mais alto.",
                "You were fast as thunder, {foe}. But today the dragon flew higher.",
                "Fuiste veloz como el trueno, {foe}. Pero hoy el dragón voló más alto.",
            ),
            tr3(
                "Da próxima vez, {hero}, eu chego antes do trovão.",
                "Next time, {hero}, I'll get there before the thunder.",
                "La próxima vez, {hero}, llegaré antes que el trueno.",
            ),
        )),
        ("akio", "kaito") => Some((
            tr3(
                "Seu punho é pesado, {foe}, mas o trovão não espera o dragão acordar.",
                "Your fist is heavy, {foe}, but thunder doesn't wait for the dragon to wake.",
                "Tu puño es pesado, {foe}, pero el trueno no espera a que el dragón despierte.",
            ),
            tr3(
                "Boa, {hero}... mas dragão nenhum voa para sempre.",
                "Good one, {hero}... but no dragon flies forever.",
                "Bien, {hero}... pero ningún dragón vuela para siempre.",
            ),
        )),
        ("shion", "suzume") => Some((
            tr3(
                "Sua luz quase me cegou, {foe}. Quase.",
                "Your light nearly blinded me, {foe}. Nearly.",
                "Tu luz casi me ciega, {foe}. Casi.",
            ),
            tr3(
                "E sua sombra quase me tocou, {hero}. Quase.",
                "And your shadow nearly touched me, {hero}. Nearly.",
                "Y tu sombra casi me toca, {hero}. Casi.",
            ),
        )),
        ("suzume", "shion") => Some((
            tr3(
                "Sua sombra não encontrou meu coração, {foe}. A aurora sempre acha o caminho.",
                "Your shadow never found my heart, {foe}. Dawn always finds a way.",
                "Tu sombra no encontró mi corazón, {foe}. El amanecer siempre encuentra el camino.",
            ),
            tr3(
                "A aurora também projeta sombras, {hero}...",
                "Dawn casts shadows too, {hero}...",
                "El amanecer también proyecta sombras, {hero}...",
            ),
        )),
        _ => None,
    }
}

fn hero_line(hero: &str) -> &'static str {
    match hero {
        "kaito" => tr3(
            "Você lutou com honra, {foe}. Mas o Punho do Dragão não recua diante de nenhum eclipse.",
            "You fought with honor, {foe}. But the Dragon Fist does not bow before any eclipse.",
            "Luchaste con honor, {foe}. Pero el Puño del Dragón no se inclina ante ningún eclipse.",
        ),
        "shion" => tr3(
            "Sua guarda tinha uma fresta, {foe} — e a minha lâmina só precisou de uma.",
            "Your guard had one opening, {foe} — and my blade needed only one.",
            "Tu guardia tenía una grieta, {foe} — y mi hoja solo necesitó una.",
        ),
        "akio" => tr3(
            "Rápido demais, {foe}! Nem o trovão espera por quem pisca primeiro.",
            "Too slow, {foe}! Not even thunder waits for whoever blinks first.",
            "¡Demasiado lento, {foe}! Ni el trueno espera a quien parpadea primero.",
        ),
        "suzume" => tr3(
            "Seu orgulho pesou mais que o céu, {foe}. Que a luz do santuário lave essa derrota.",
            "Your pride weighed more than the sky, {foe}. May the shrine's light wash away this defeat.",
            "Tu orgullo pesó más que el cielo, {foe}. Que la luz del santuario lave esta derrota.",
        ),
        "bruno" => tr3(
            "Boa luta, {foe}! Mas ninguém aguenta um cruzado de direita na altura do queixo.",
            "Good fight, {foe}! But nobody survives a right cross square on the chin.",
            "¡Buena pelea, {foe}! Pero nadie aguanta un cruzado de derecha en la barbilla.",
        ),
        "sylene" => tr3(
            "Seu reflexo ainda treme no gelo, {foe}. A coroa eterna não derrete diante do seu fogo.",
            "Your reflection still shivers in the ice, {foe}. The eternal crown does not melt before your fire.",
            "Tu reflejo aún tiembla en el hielo, {foe}. La corona eterna no se derrite ante tu fuego.",
        ),
        "volta" => tr3(
            "Sobrecarga concluída, {foe}! Faltou voltagem para acompanhar meu último circuito.",
            "Overload complete, {foe}! You lacked the voltage to keep up with my last circuit.",
            "¡Sobrecarga completada, {foe}! Te faltó voltaje para seguir mi último circuito.",
        ),
        "lian" => tr3(
            "Como o bambu, eu cedi para não quebrar, {foe}. E foi na sua pressa que achei a brecha.",
            "Like bamboo, I bent so I wouldn't break, {foe}. And in your haste I found the opening.",
            "Como el bambú, me doblé para no romperme, {foe}. Y en tu prisa encontré la brecha.",
        ),
        _ => tr3(
            "A vitória é minha, {foe}. Você me obrigou a ir além — e eu fui.",
            "Victory is mine, {foe}. You pushed me past my limit — and I went further.",
            "La victoria es mía, {foe}. Me obligaste a ir más allá — y fui.",
        ),
    }
}

fn boss_line(hero: &str) -> &'static str {
    match hero {
        "kaito" => tr3(
            "O Eclipse caiu, {foe}. Meu punho abriu o céu — e o amanhecer é de todos.",
            "The Eclipse has fallen, {foe}. My fist tore the sky open — and this dawn belongs to everyone.",
            "El Eclipse cayó, {foe}. Mi puño abrió el cielo — y este amanecer es de todos.",
        ),
        "shion" => tr3(
            "Até sua sombra se curvou, {foe}. Nenhum trono sobrevive ao fio que corta o silêncio.",
            "Even your shadow bowed, {foe}. No throne survives the edge that cuts through silence.",
            "Hasta tu sombra se inclinó, {foe}. Ningún trono sobrevive al filo que corta el silencio.",
        ),
        "akio" => tr3(
            "O trovão passou por cima do seu trono, {foe}! O céu já não te obedece.",
            "Thunder struck over your throne, {foe}! The sky no longer answers to you.",
            "¡El trueno cayó sobre tu trono, {foe}! El cielo ya no te obedece.",
        ),
        "suzume" => tr3(
            "Sua coroa era só uma sombra no santuário, {foe}. A aurora voltou a respirar.",
            "Your crown was only a shadow in the shrine, {foe}. Dawn can breathe again.",
            "Tu corona era solo una sombra en el santuario, {foe}. El amanecer vuelve a respirar.",
        ),
        "bruno" => tr3(
            "O maior campeão ainda sou eu, {foe}! Seu trono não aguentou o último cruzado.",
            "I'm still the champion, {foe}! Your throne couldn't take the last right cross.",
            "¡Sigo siendo el campeón, {foe}! Tu trono no aguantó el último cruzado.",
        ),
        "sylene" => tr3(
            "O gelo guardou sua queda, {foe}. Nenhum eclipse apaga o reflexo da aurora.",
            "The ice kept your fall, {foe}. No eclipse can erase the reflection of dawn.",
            "El hielo guardó tu caída, {foe}. Ningún eclipse borra el reflejo del amanecer.",
        ),
        "volta" => tr3(
            "Curto-circuito no tirano, {foe}! A energia do mundo voltou para quem luta.",
            "Short circuit in the tyrant, {foe}! The world's power returns to those who fight.",
            "¡Cortocircuito en el tirano, {foe}! La energía del mundo vuelve a quien lucha.",
        ),
        "lian" => tr3(
            "Sua correnteza era forte, {foe}, mas aprendeu a fluir para o lado errado.",
            "Your current was strong, {foe} — but it learned to flow the wrong way.",
            "Tu corriente era fuerte, {foe} — pero aprendió a fluir hacia el lado equivocado.",
        ),
        _ => tr3(
            "Seu reinado termina aqui, {foe}. O caminho à frente agora pertence a todos.",
            "Your reign ends here, {foe}. The road ahead belongs to everyone now.",
            "Tu reinado termina aquí, {foe}. El camino por delante ahora pertenece a todos.",
        ),
    }
}

fn foe_reply(foe: &str, boss: bool) -> &'static str {
    if boss {
        return tr3(
            "Impossível... {hero} quebrou a coroa que eu jurei defender.",
            "Impossible... {hero} shattered the crown I swore to defend.",
            "Imposible... {hero} rompió la corona que juré defender.",
        );
    }
    if foe.starts_with("npc_") {
        return tr3(
            "Ordens são ordens... mas você luta como um verdadeiro campeão, {hero}.",
            "Orders are orders... but you fight like a true champion, {hero}.",
            "Órdenes son órdenes... pero luchas como un verdadero campeón, {hero}.",
        );
    }
    tr3(
        "Boa luta, {hero}. Você mereceu essa, mas a próxima vai ser diferente.",
        "Good fight, {hero}. You earned that one, but the next will be different.",
        "Buena lucha, {hero}. Te mereciste esa, pero la próxima será distinta.",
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
#[path = "victory_word_tests.rs"]
mod tests;

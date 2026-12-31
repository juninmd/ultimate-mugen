use super::interlude::{RIVAL, SHADE};
use super::{pg, Page};
use crate::app::arcade::fate::Mood;
use crate::i18n::{fill, tr3};

pub(crate) const VERDICT: u8 = 50;
pub(crate) const ANSWER: u8 = 51;
pub(crate) const FORK: u8 = 52;
pub(crate) const PACT: u8 = 53;
pub(crate) const THRONE: u8 = 54;
pub(crate) const SPARED: u8 = 55;
pub(crate) const SEIZED: u8 = 56;
pub(crate) const PROVOKED: u8 = 57;
pub(crate) const RESPECTED: u8 = 58;
pub(crate) const SILENT: u8 = 59;
pub(crate) const SOLD: u8 = 60;
pub(crate) const REFUSED: u8 = 61;
pub(crate) const CROWNED: u8 = 62;
pub(crate) const SHATTERED: u8 = 63;
pub(crate) const USURPER: u8 = 64;
pub(crate) const DETHRONED: u8 = 65;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pick {
    Spare,
    Seize,
    Answer(Mood),
    Road(usize),
    Pact(bool),
    Throne(bool),
}

pub(crate) fn is(kind: u8) -> bool {
    (VERDICT..=DETHRONED).contains(&kind)
}

pub(crate) fn foretold(kind: u8) -> bool {
    [
        VERDICT, FORK, PACT, SPARED, SEIZED, SOLD, REFUSED, USURPER, DETHRONED,
    ]
    .contains(&kind)
}

pub(super) fn is_choice(kind: u8) -> bool {
    (VERDICT..=THRONE).contains(&kind)
}

pub(super) struct Names<'a> {
    pub hero: &'a str,
    pub boss: &'a str,
    pub rival: &'a str,
    pub shade: &'a str,
    pub order: usize,
    pub friends: bool,
    pub taunt: Option<String>,
    pub reply: Option<String>,
}

impl Names<'_> {
    pub(super) fn told(&self, text: &str) -> String {
        fill(
            text,
            &[
                ("hero", self.hero),
                ("boss", self.boss),
                ("rival", self.rival),
                ("shade", self.shade),
            ],
        )
    }

    fn say(&self, who: u8, text: &str) -> Page {
        pg(who, self.told(text))
    }

    fn one_of<const N: usize>(&self, lines: [&'static str; N]) -> &'static str {
        let seed = self.hero.bytes().map(usize::from).sum::<usize>();
        lines[(self.order + seed % 2 * (N / 2)) % N]
    }
}

fn plea(names: &Names) -> &'static str {
    names.one_of([
        tr3(
            "Acabou, {hero}. Faça o que você veio fazer.",
            "It is over, {hero}. Do what you came to do.",
            "Se acabó, {hero}. Haz lo que viniste a hacer.",
        ),
        tr3(
            "Dizem que {hero} nunca olha para trás. É verdade?",
            "They say {hero} never looks back. Is it true?",
            "Dicen que {hero} nunca mira atrás. ¿Es verdad?",
        ),
        tr3(
            "Eu tinha uma promessa para cumprir lá em cima. Agora ela é sua.",
            "I had a promise to keep up there. Now it is yours.",
            "Tenía una promesa que cumplir allá arriba. Ahora es tuya.",
        ),
        tr3(
            "Você luta bem. E agora? Vai me deixar aqui?",
            "You fight well. What now? Will you leave me here?",
            "Peleas bien. ¿Y ahora? ¿Vas a dejarme aquí?",
        ),
        tr3(
            "Os outros que você venceu ainda falam do seu nome. Falta saber como.",
            "The others you beat still speak your name. I wonder in what tone.",
            "Los otros que venciste aún dicen tu nombre. Falta saber cómo.",
        ),
        tr3(
            "O trono está perto, {hero}. Quem você vai ser quando chegar lá?",
            "The throne is close, {hero}. Who will you be when you get there?",
            "El trono está cerca, {hero}. ¿Quién vas a ser cuando llegues?",
        ),
    ])
}

fn oath(names: &Names) -> &'static str {
    names.one_of([
        tr3(
            "Devo uma a você. Quando o chão chamar o seu nome, eu chego antes.",
            "I owe you one. When the floor calls your name, I will get there first.",
            "Te debo una. Cuando el suelo diga tu nombre, yo llegaré antes.",
        ),
        tr3(
            "Eu não esqueço quem me levantou. Conte comigo lá em cima.",
            "I do not forget who helped me up. Count on me up there.",
            "No olvido a quien me levantó. Cuenta conmigo allá arriba.",
        ),
        tr3(
            "Um dia você vai cair, {hero}. Nesse dia, procure a minha sombra.",
            "One day you will fall, {hero}. That day, look for my shadow.",
            "Un día vas a caer, {hero}. Ese día, busca mi sombra.",
        ),
        tr3(
            "Ninguém tinha me estendido a mão antes. Eu pago essa dívida.",
            "Nobody had held out a hand to me before. I will pay that debt.",
            "Nadie me había tendido la mano antes. Yo pagaré esa deuda.",
        ),
    ])
}

fn taunt(names: &Names) -> &'static str {
    names.one_of([
        tr3(
            "Então é você quem anda subindo. Eu esperava alguém maior.",
            "So you are the one climbing. I expected somebody bigger.",
            "Así que eres tú quien sube. Esperaba a alguien más grande.",
        ),
        tr3(
            "A escada termina em mim, {hero}. Diga alguma coisa antes.",
            "The stair ends with me, {hero}. Say something first.",
            "La escalera termina en mí, {hero}. Di algo antes.",
        ),
        tr3(
            "Eu vi a sua última luta. Bonita. A próxima vai ser curta.",
            "I saw your last fight. Pretty. The next one will be short.",
            "Vi tu última pelea. Bonita. La próxima será corta.",
        ),
        tr3(
            "Todo mundo lá embaixo aposta em você. Eu apostei em mim.",
            "Everybody down there bets on you. I bet on myself.",
            "Todos allá abajo apuestan por ti. Yo aposté por mí.",
        ),
    ])
}

pub(super) fn script(kind: u8, names: &Names) -> Vec<Page> {
    match kind {
        VERDICT => vec![names.say(RIVAL, plea(names))],
        ANSWER => vec![names.taunt.as_ref().map_or_else(|| names.say(2, taunt(names)), |own| pg(2, own.clone()))],
        FORK => vec![names.say(0, tr3("A estrada se divide. Em cada lado, alguém espera por {hero}.", "The road splits. On each side, somebody waits for {hero}.", "El camino se divide. A cada lado, alguien espera a {hero}."))],
        PACT => vec![names.say(2, tr3("Estou vendo você subir, {hero}. Pegue um pouco do que é meu. Depois a gente acerta.", "I see you climbing, {hero}. Take a little of what is mine. We settle later.", "Te veo subir, {hero}. Toma un poco de lo que es mío. Después arreglamos cuentas."))],
        THRONE => vec![names.say(0, tr3("{boss} caiu. O trono está vazio, e ainda está quente.", "{boss} has fallen. The throne is empty, and still warm.", "{boss} cayó. El trono está vacío, y todavía está caliente."))],
        SPARED => vec![
            names.say(1, tr3("Levanta. Lá em cima eu vou precisar de gente em pé.", "Get up. Up there I will need people standing.", "Levántate. Allá arriba voy a necesitar gente de pie.")),
            names.say(RIVAL, oath(names)),
        ],
        SEIZED => vec![
            names.say(RIVAL, tr3("Isso... isso era meu...", "That... that was mine...", "Eso... eso era mío...")),
            names.say(0, tr3("A força de {rival} sobe pelo braço de {hero}. A escada fica mais silenciosa.", "The strength of {rival} climbs the arm of {hero}. The stair grows quieter.", "La fuerza de {rival} sube por el brazo de {hero}. La escalera queda más callada.")),
        ],
        PROVOKED => vec![
            names.reply.as_ref().map_or_else(|| names.say(1, tr3("Fala mais alto. Do chão eu não vou conseguir ouvir você.", "Speak up. I will not hear you from down on the floor.", "Habla más alto. Desde el suelo no podré oírte.")), |own| pg(1, own.clone())),
            names.say(2, tr3("Repete isso olhando nos meus olhos!", "Say that again to my face!", "¡Repite eso mirándome a los ojos!")),
        ],
        RESPECTED => vec![
            names.say(1, tr3("Lute com tudo o que você tem. Eu não aceito menos.", "Fight with everything you have. I accept nothing less.", "Pelea con todo lo que tienes. No acepto menos.")),
            names.say(2, tr3("Então vai ser assim. Sem desculpas depois.", "So that is how it will be. No excuses afterwards.", "Entonces será así. Sin excusas después.")),
        ],
        SILENT => vec![
            names.say(0, tr3("{hero} não responde. Só continua andando.", "{hero} does not answer. Just keeps walking.", "{hero} no responde. Solo sigue caminando.")),
            names.say(2, tr3("Fala alguma coisa... Por que você não fala nada?", "Say something... Why do you say nothing?", "Di algo... ¿Por qué no dices nada?")),
        ],
        SOLD => vec![names.say(2, tr3("Ótimo. Agora uma parte de você já é minha.", "Good. Now a part of you is already mine.", "Bien. Ahora una parte de ti ya es mía.")), names.say(0, toll(names))],
        REFUSED => vec![
            names.say(1, tr3("Eu não subi até aqui para dever a você.", "I did not climb this far to owe you anything.", "No subí hasta aquí para deberte nada.")),
            names.say(2, tr3("Então venha de mãos vazias. Vai doer mais.", "Then come empty-handed. It will hurt more.", "Entonces ven con las manos vacías. Dolerá más.")),
        ],
        CROWNED => vec![
            names.say(0, tr3("{hero} sobe os últimos degraus e senta.", "{hero} climbs the last steps and sits down.", "{hero} sube los últimos escalones y se sienta.")),
            names.say(1, tr3("Só por uma noite. Só até alguém merecer.", "Just for one night. Just until somebody deserves it.", "Solo por una noche. Solo hasta que alguien lo merezca.")),
            names.say(0, tr3("A noite não acaba. Quem subir da próxima vez vai encontrar {hero} aqui.", "The night does not end. Whoever climbs next will find {hero} here.", "La noche no termina. Quien suba la próxima vez encontrará a {hero} aquí.")),
        ],
        SHATTERED => shattered(names),
        USURPER => usurper(names),
        _ => vec![
            names.say(SHADE, tr3("Obrigado... Estava frio lá em cima.", "Thank you... It was cold up there.", "Gracias... Hacía frío allá arriba.")),
            names.say(0, tr3("A coroa racha. {shade} desce a escada e, desta vez, não olha para trás.", "The crown cracks. {shade} goes down the stair and, this time, does not look back.", "La corona se agrieta. {shade} baja la escalera y, esta vez, no mira atrás.")),
        ],
    }
}

fn toll(names: &Names) -> &'static str {
    if names.friends {
        tr3(
            "Lá embaixo, quem tinha jurado ajudar viu tudo. E foi embora.",
            "Down below, those who had sworn to help saw it all. And left.",
            "Allá abajo, quienes habían jurado ayudar lo vieron todo. Y se fueron.",
        )
    } else {
        tr3(
            "O poder é de verdade. O preço também.",
            "The power is real. So is the price.",
            "El poder es de verdad. El precio también.",
        )
    }
}

fn shattered(names: &Names) -> Vec<Page> {
    let blow = names.say(
        0,
        tr3(
            "Um golpe só. O trono que ninguém derrubava vira pedra solta.",
            "A single blow. The throne nobody could topple turns to loose stone.",
            "Un solo golpe. El trono que nadie derribaba se vuelve piedra suelta.",
        ),
    );
    if !names.friends {
        return vec![
            blow,
            names.say(
                0,
                tr3(
                    "Ninguém aplaude. Mas ninguém mais vai se ajoelhar aqui.",
                    "Nobody claps. But nobody will ever kneel here again.",
                    "Nadie aplaude. Pero nadie más se arrodillará aquí.",
                ),
            ),
        ];
    }
    vec![
        blow,
        names.say(
            RIVAL,
            tr3(
                "Eu disse que ia estar aqui, {hero}. Vamos para casa.",
                "I said I would be here, {hero}. Let us go home.",
                "Dije que iba a estar aquí, {hero}. Vamos a casa.",
            ),
        ),
        names.say(
            0,
            tr3(
                "Quem {hero} levantou na subida desce a escada junto.",
                "Those {hero} helped up on the climb walk down the stair together.",
                "Quienes {hero} levantó en la subida bajan la escalera juntos.",
            ),
        ),
    ]
}

fn usurper(names: &Names) -> Vec<Page> {
    let own = names.hero == names.shade;
    let (memory, reply) = if own {
        (
            tr3(
                "Eu lembro desta escada. Eu lembro de querer parar no fim dela.",
                "I remember this stair. I remember wanting to stop at the end of it.",
                "Recuerdo esta escalera. Recuerdo querer parar al final.",
            ),
            tr3(
                "Você é o que eu escolhi uma vez. Hoje eu escolho diferente.",
                "You are what I once chose. Today I choose differently.",
                "Eres lo que elegí una vez. Hoy elijo distinto.",
            ),
        )
    } else {
        (
            tr3(
                "Eu também subi, {hero}. Eu venci. E sentei.",
                "I climbed too, {hero}. I won. And I sat down.",
                "Yo también subí, {hero}. Gané. Y me senté.",
            ),
            tr3(
                "Levanta daí. Esse lugar apodrece quem fica.",
                "Get up from there. That place rots whoever stays.",
                "Levántate de ahí. Ese lugar pudre a quien se queda.",
            ),
        )
    };
    vec![
        names.say(
            0,
            tr3(
                "{boss} voltou, e pôs quem um dia sentou no trono para guardar o último degrau.",
                "{boss} is back, and set whoever once took the throne to guard the last step.",
                "{boss} volvió, y puso a quien un día ocupó el trono a guardar el último escalón.",
            ),
        ),
        names.say(SHADE, memory),
        names.say(1, reply),
        names.say(
            0,
            tr3(
                "Duas subidas se encontram no mesmo degrau.",
                "Two climbs meet on the same step.",
                "Dos subidas se encuentran en el mismo escalón.",
            ),
        ),
    ]
}

pub(super) fn chapter(kind: u8, names: &Names) -> (String, String) {
    let upper = |name: &str| name.to_uppercase();
    let filled = |text: &str| {
        fill(
            text,
            &[
                ("hero", &upper(names.hero)),
                ("boss", &upper(names.boss)),
                ("rival", &upper(names.rival)),
                ("shade", &upper(names.shade)),
            ],
        )
    };
    let (act, scene) = match kind {
        VERDICT | SPARED | SEIZED => (
            tr3(
                "SUA ESCOLHA · O VENCIDO",
                "YOUR CHOICE · THE BEATEN",
                "TU ELECCIÓN · EL VENCIDO",
            ),
            tr3(
                "O DESTINO DE {rival}",
                "THE FATE OF {rival}",
                "EL DESTINO DE {rival}",
            ),
        ),
        ANSWER | PROVOKED | RESPECTED | SILENT => (
            tr3(
                "SUA ESCOLHA · A RESPOSTA",
                "YOUR CHOICE · THE ANSWER",
                "TU ELECCIÓN · LA RESPUESTA",
            ),
            tr3("DIANTE DE {boss}", "BEFORE {boss}", "ANTE {boss}"),
        ),
        FORK => (
            tr3(
                "SUA ESCOLHA · A ESTRADA",
                "YOUR CHOICE · THE ROAD",
                "TU ELECCIÓN · EL CAMINO",
            ),
            tr3(
                "DOIS CAMINHOS PARA {hero}",
                "TWO ROADS FOR {hero}",
                "DOS CAMINOS PARA {hero}",
            ),
        ),
        PACT | SOLD | REFUSED => (
            tr3(
                "SUA ESCOLHA · O PACTO",
                "YOUR CHOICE · THE PACT",
                "TU ELECCIÓN · EL PACTO",
            ),
            tr3(
                "A OFERTA DE {boss}",
                "THE OFFER OF {boss}",
                "LA OFERTA DE {boss}",
            ),
        ),
        USURPER | DETHRONED => (
            tr3("O ÚLTIMO DEGRAU", "THE LAST STEP", "EL ÚLTIMO ESCALÓN"),
            tr3(
                "{shade}, SOMBRA DO TRONO",
                "{shade}, SHADOW OF THE THRONE",
                "{shade}, SOMBRA DEL TRONO",
            ),
        ),
        _ => (
            tr3(
                "SUA ESCOLHA · O TRONO",
                "YOUR CHOICE · THE THRONE",
                "TU ELECCIÓN · EL TRONO",
            ),
            tr3(
                "O LUGAR DE {boss}",
                "THE SEAT OF {boss}",
                "EL LUGAR DE {boss}",
            ),
        ),
    };
    (act.to_string(), filled(scene))
}

pub(super) fn card(kind: u8, names: &Names) -> (String, String) {
    let (title, sub) = match kind {
        SPARED => (
            tr3("DÍVIDA DE HONRA", "A DEBT OF HONOR", "DEUDA DE HONOR"),
            names.rival,
        ),
        SEIZED => (
            tr3("FORÇA TOMADA", "STRENGTH TAKEN", "FUERZA TOMADA"),
            names.rival,
        ),
        SOLD => (
            tr3("PACTO FECHADO", "THE PACT IS SEALED", "PACTO CERRADO"),
            names.boss,
        ),
        CROWNED => (
            tr3("O NOVO TRONO", "THE NEW THRONE", "EL NUEVO TRONO"),
            names.hero,
        ),
        SHATTERED => (
            tr3(
                "O FIM DO TRONO",
                "THE END OF THE THRONE",
                "EL FIN DEL TRONO",
            ),
            names.hero,
        ),
        USURPER => (
            tr3("QUEM SENTOU", "THE ONE WHO SAT", "QUIEN SE SENTÓ"),
            names.shade,
        ),
        _ => (
            tr3("A COROA RACHA", "THE CROWN CRACKS", "LA CORONA SE AGRIETA"),
            names.shade,
        ),
    };
    (title.to_string(), sub.to_uppercase())
}

#[cfg(test)]
#[path = "fate_tests.rs"]
mod tests;

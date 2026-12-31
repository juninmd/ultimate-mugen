use super::{pg, Page};
use crate::boss::voices::voice;
use crate::i18n::{fill, tr3};

pub(crate) const WATCH: u8 = 11;
pub(crate) const NIGHTMARE: u8 = 12;
pub(crate) const EVE: u8 = 13;
pub(crate) const RISE: u8 = 14;
pub(crate) const AFTER: u8 = 15;
pub(crate) const DAWN: u8 = 23;
pub(super) const RIVAL: u8 = 4;
pub(super) const SHADE: u8 = 5;

pub(super) struct Names<'a> {
    pub hero: &'a str,
    pub boss: &'a str,
    pub rival: &'a str,
}

impl Names<'_> {
    fn say(&self, who: u8, text: &str) -> Page {
        pg(
            who,
            fill(
                text,
                &[
                    ("hero", self.hero),
                    ("boss", self.boss),
                    ("rival", self.rival),
                ],
            ),
        )
    }
}

pub(super) fn is(kind: u8) -> bool {
    (WATCH..=AFTER).contains(&kind) || kind == DAWN
}

pub(super) fn previewed(kind: u8) -> bool {
    [WATCH, NIGHTMARE, DAWN, EVE, AFTER].contains(&kind)
}

pub(super) fn script(kind: u8, names: &Names, boss_id: &str, quote: &str) -> Vec<Page> {
    let v = voice(boss_id);
    match kind {
        WATCH => vec![
            names.say(0, tr3("Longe da arena, alguém assiste a cada luta de {hero}.", "Far from the arena, someone watches every fight of {hero}.", "Lejos de la arena, alguien mira cada pelea de {hero}.")),
            names.say(RIVAL, tr3("{hero} passou por mim... e nem olhou para trás.", "{hero} went right through me... and never looked back.", "{hero} pasó sobre mí... y ni siquiera miró atrás.")),
            names.say(2, v.watch.shown()),
            names.say(0, tr3("A escada continua. Os olhos também.", "The stair goes on. So do the eyes.", "La escalera sigue. Los ojos también.")),
        ],
        NIGHTMARE => vec![
            names.say(0, tr3("No meio da subida, {hero} sonha com uma arena vazia.", "Halfway up, {hero} dreams of an empty arena.", "A mitad de la subida, {hero} sueña con una arena vacía.")),
            shade_line(names, quote),
            names.say(1, tr3("Se você sou eu, já sabe como isto termina.", "If you are me, you already know how this ends.", "Si tú eres yo, ya sabes cómo termina esto.")),
            names.say(0, tr3("O mesmo golpe, no mesmo instante. Só um dos dois está acordado.", "The same blow, at the same instant. Only one of the two is awake.", "El mismo golpe, en el mismo instante. Solo uno de los dos está despierto.")),
        ],
        DAWN => vec![
            names.say(0, tr3("O reflexo de {hero} baixa a guarda. O chão do sonho começa a rachar.", "The reflection of {hero} lowers its guard. The floor of the dream begins to crack.", "El reflejo de {hero} baja la guardia. El suelo del sueño empieza a agrietarse.")),
            names.say(SHADE, tr3("Você venceu o seu pior medo. Agora falta quem está no trono.", "You beat your worst fear. Now only the one on the throne is left.", "Venciste tu peor miedo. Ahora falta quien está en el trono.")),
            names.say(0, tr3("Amanhece. O punho de {hero} ainda está fechado.", "Dawn breaks. The fist of {hero} is still clenched.", "Amanece. El puño de {hero} sigue cerrado.")),
        ],
        EVE => vec![
            names.say(0, tr3("Falta uma luta para o trono. {rival} alcança {hero} na estrada.", "One fight left before the throne. {rival} catches up with {hero} on the road.", "Falta una pelea para el trono. {rival} alcanza a {hero} en el camino.")),
            names.say(RIVAL, v.advice.shown()),
            names.say(RIVAL, tr3("São cinco barras de vida, e a cada uma que cai surge outra forma. Guarde energia para a última.", "Five life bars, and a new form each time one breaks. Save your power for the last.", "Son cinco barras de vida, y cada vez que cae una surge otra forma. Guarda energía para la última.")),
            names.say(1, tr3("Por que está me ajudando?", "Why are you helping me?", "¿Por qué me ayudas?")),
            names.say(RIVAL, tr3("Porque eu quero contar que perdi para quem derrubou {boss}.", "Because I want to say I lost to the one who brought down {boss}.", "Porque quiero contar que perdí contra quien derribó a {boss}.")),
        ],
        RISE => vec![
            names.say(0, tr3("{hero} no chão. A arena inteira prende a respiração.", "{hero} is down. The whole arena holds its breath.", "{hero} en el suelo. Toda la arena contiene la respiración.")),
            names.say(2, v.gloat.shown()),
            names.say(1, tr3("Então conte de novo.", "Then start counting again.", "Entonces cuenta otra vez.")),
            names.say(0, tr3("Um joelho. Depois o outro. E {hero} está de pé.", "One knee. Then the other. And {hero} is standing.", "Una rodilla. Luego la otra. Y {hero} está de pie.")),
        ],
        _ => vec![
            names.say(0, tr3("Em outro lugar, na mesma noite...", "Somewhere else, that same night...", "En otro lugar, esa misma noche...")),
            names.say(2, v.next.shown()),
            names.say(0, tr3("{boss} já ouviu falar de {hero}.", "{boss} has heard about {hero}.", "{boss} ya oyó hablar de {hero}.")),
        ],
    }
}

fn shade_line(names: &Names, quote: &str) -> Page {
    let quote = quote.trim();
    if quote.is_empty() || quote.chars().count() > 90 {
        return names.say(
            SHADE,
            tr3(
                "Eu conheço cada golpe seu. Fui eu que errei todos eles primeiro.",
                "I know every blow of yours. I was the one who missed them all first.",
                "Conozco cada golpe tuyo. Fui yo quien los falló todos primero.",
            ),
        );
    }
    let line = tr3(
        "\"{quote}\" É o que você diz a quem cai. E quem diz isso a você?",
        "\"{quote}\" That is what you tell the fallen. And who tells it to you?",
        "\"{quote}\" Eso le dices a quien cae. ¿Y quién te lo dice a ti?",
    );
    pg(SHADE, fill(line, &[("quote", quote)]))
}

pub(super) fn chapter(kind: u8, names: &Names) -> (String, String) {
    let upper = [names.hero, names.boss].map(str::to_uppercase);
    let filled = |text: &str| fill(text, &[("hero", &upper[0]), ("boss", &upper[1])]);
    let (act, scene) = match kind {
        WATCH => (
            tr3(
                "INTERLÚDIO · O TRONO",
                "INTERLUDE · THE THRONE",
                "INTERLUDIO · EL TRONO",
            ),
            tr3(
                "OS OLHOS DE {boss}",
                "THE EYES OF {boss}",
                "LOS OJOS DE {boss}",
            ),
        ),
        NIGHTMARE => (
            tr3(
                "INTERLÚDIO · SONHO",
                "INTERLUDE · DREAM",
                "INTERLUDIO · SUEÑO",
            ),
            tr3(
                "O PESADELO DE {hero}",
                "THE NIGHTMARE OF {hero}",
                "LA PESADILLA DE {hero}",
            ),
        ),
        DAWN => (
            tr3(
                "INTERLÚDIO · SONHO",
                "INTERLUDE · DREAM",
                "INTERLUDIO · SUEÑO",
            ),
            tr3("{hero} ACORDA", "{hero} WAKES UP", "{hero} DESPIERTA"),
        ),
        EVE => (
            tr3(
                "INTERLÚDIO · VÉSPERA",
                "INTERLUDE · THE EVE",
                "INTERLUDIO · VÍSPERA",
            ),
            tr3(
                "UM CONSELHO SOBRE {boss}",
                "ADVICE ABOUT {boss}",
                "UN CONSEJO SOBRE {boss}",
            ),
        ),
        RISE => (
            tr3(
                "ATO FINAL · A CONTAGEM",
                "FINAL ACT · THE COUNT",
                "ACTO FINAL · LA CUENTA",
            ),
            tr3(
                "{hero} NÃO FICA NO CHÃO",
                "{hero} DOES NOT STAY DOWN",
                "{hero} NO SE QUEDA EN EL SUELO",
            ),
        ),
        _ => (
            tr3("PÓS-CRÉDITOS", "AFTER THE CREDITS", "POSCRÉDITOS"),
            tr3("EM OUTRO LUGAR", "SOMEWHERE ELSE", "EN OTRO LUGAR"),
        ),
    };
    (act.to_string(), filled(scene))
}

pub(super) fn card(kind: u8, &Names { hero, boss, rival }: &Names) -> (String, String) {
    let (title, sub) = match kind {
        WATCH => (
            tr3("O TRONO OBSERVA", "THE THRONE WATCHES", "EL TRONO OBSERVA"),
            boss,
        ),
        NIGHTMARE => (tr3("O PESADELO", "THE NIGHTMARE", "LA PESADILLA"), hero),
        DAWN => (tr3("O DESPERTAR", "THE AWAKENING", "EL DESPERTAR"), hero),
        EVE => (tr3("A VÉSPERA", "THE EVE", "LA VÍSPERA"), rival),
        RISE => (
            tr3("DE PÉ OUTRA VEZ", "STANDING AGAIN", "DE PIE OTRA VEZ"),
            hero,
        ),
        _ => (
            tr3("O PRÓXIMO TRONO", "THE NEXT THRONE", "EL PRÓXIMO TRONO"),
            boss,
        ),
    };
    (title.to_string(), sub.to_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAMES: Names = Names {
        hero: "Hero",
        boss: "Villain",
        rival: "Rival",
    };

    #[test]
    fn every_interlude_speaks_with_all_names_filled() {
        for boss in crate::boss::FINAL_BOSSES.into_iter().chain(["kfm"]) {
            for kind in (WATCH..=AFTER).chain([DAWN]) {
                let pages = script(kind, &NAMES, boss, "");
                assert!((3..=5).contains(&pages.len()));
                assert!(
                    pages.iter().all(|page| !page.text.contains(['{', '}'])),
                    "{boss} {kind}"
                );
                let shown = [chapter(kind, &NAMES), card(kind, &NAMES)];
                assert!(shown
                    .iter()
                    .all(|(a, b)| !a.is_empty() && !b.is_empty() && !b.contains('{')));
            }
        }
    }

    #[test]
    fn the_shade_throws_the_words_of_the_hero_back() {
        let said = |quote: &str| script(NIGHTMARE, &NAMES, "kfm", quote)[1].text.clone();
        assert!(said("O vento não espera.").starts_with("\"O vento não espera.\""));
        assert!(!said("").contains('"'));
        assert_eq!(
            said(&"a".repeat(200)),
            said(""),
            "a line that long does not fit the balloon"
        );
    }
}

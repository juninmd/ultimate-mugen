use super::{pg, Page};
use crate::i18n::tr3;

pub(crate) const STORY_BOSS_CHAPTER: u8 = 26;

pub(crate) fn is(kind: u8) -> bool {
    kind == STORY_BOSS_CHAPTER
}

pub(crate) fn chapter_title(stage: usize, boss_name: &str) -> (String, String) {
    let n = stage + 1;
    (
        format!(
            "{} {n} · {}",
            tr3("CAPÍTULO", "CHAPTER", "CAPÍTULO"),
            tr3("CAPÍTULO DE CHEFE", "BOSS CHAPTER", "CAPÍTULO DE JEFE")
        ),
        boss_name.to_uppercase(),
    )
}

pub(crate) fn card(stage: usize, boss_name: &str) -> (String, String) {
    let names = [
        tr3("RUAS EM CHAMAS", "STREETS ON FIRE", "CALLES EN LLAMAS"),
        tr3("NEON SEM LEI", "LAWLESS NEON", "NEÓN SIN LEY"),
        tr3("BAMBUZAL QUEBRADO", "BROKEN BAMBOO", "BAMBÚ ROTO"),
        tr3("CALDEIRA VIVA", "LIVING CALDERA", "CALDERA VIVA"),
        tr3("PORTÃO DO MESTRE", "MASTER'S GATE", "PUERTA DEL MAESTRO"),
    ];
    (
        names
            .get(stage)
            .copied()
            .unwrap_or(tr3("CAPÍTULO", "CHAPTER", "CAPÍTULO"))
            .to_string(),
        boss_name.to_uppercase(),
    )
}

pub(crate) fn script(stage: usize, boss_id: &str, boss_name: &str, hero: &str) -> Vec<Page> {
    let id = super::story::clean_id(boss_id);
    let mut pages = vec![pg(0, intro_line(stage))];
    pages.extend(boss_pages(id, boss_name, hero));
    pages.push(pg(1, hero_reply(stage, hero, boss_name)));
    pages.push(pg(0, closing_line(stage, boss_name)));
    pages
}

fn intro_line(stage: usize) -> String {
    match stage {
        0 => tr3(
            "Capítulo 1: as ruas do Brasil tremem. Cada esquina guarda uma cicatriz, e a próxima leva direto ao ringue de Bruno.",
            "Chapter 1: the streets of Brazil shake. Every corner keeps a scar, and the next one leads straight to Bruno's ring.",
            "Capítulo 1: las calles de Brasil tiemblan. Cada esquina guarda una cicatriz, y la siguiente lleva directo al ring de Bruno.",
        ),
        1 => tr3(
            "Capítulo 2: Neo-Tokyo pisca em néon molhado. Entre apostas e facas, Marlow espera com um sorriso de quem já viu o final.",
            "Chapter 2: Neo-Tokyo flickers in wet neon. Between bets and blades, Marlow waits with the smile of someone who has already seen the ending.",
            "Capítulo 2: Neo-Tokyo parpadea en neón mojado. Entre apuestas y cuchillas, Marlow espera con la sonrisa de quien ya vio el final.",
        ),
        2 => tr3(
            "Capítulo 3: o bambuzal respira em silêncio. Lian protege o vale com mãos leves, mas ninguém atravessa a correnteza sem pagar o preço.",
            "Chapter 3: the bamboo grove breathes in silence. Lian guards the valley with light hands, but no one crosses the current without paying the price.",
            "Capítulo 3: el bambuzal respira en silencio. Lian protege el valle con manos ligeras, pero nadie cruza la corriente sin pagar el precio.",
        ),
        3 => tr3(
            "Capítulo 4: a caldeira ruge sob a montanha. Garan forjou seu nome no fogo, e só aço verdadeiro sobrevive ao calor.",
            "Chapter 4: the caldera roars beneath the mountain. Garan forged his name in fire, and only true steel survives the heat.",
            "Capítulo 4: la caldera ruge bajo la montaña. Garan forjó su nombre en el fuego, y solo el acero verdadero sobrevive al calor.",
        ),
        _ => tr3(
            "Capítulo 5: o portão do mestre se abre. Valdric observa do alto, antigo como a lua, pronto para julgar quem ousa subir o último degrau.",
            "Chapter 5: the master's gate opens. Valdric watches from above, ancient as the moon, ready to judge whoever dares climb the final step.",
            "Capítulo 5: la puerta del maestro se abre. Valdric observa desde lo alto, antiguo como la luna, listo para juzgar a quien se atreva a subir el último escalón.",
        ),
    }.to_string()
}

fn closing_line(stage: usize, boss_name: &str) -> String {
    match stage {
        0 => format!(
            "{} {}",
            tr3(
                "O sino do ringue ecoa. O capítulo de",
                "The ring bell echoes. The chapter of",
                "La campana del ring resuena. El capítulo de"
            ),
            format!(
                "{boss_name} {}",
                tr3("começa agora.", "begins now.", "empieza ahora.")
            )
        ),
        1 => format!(
            "{} {}",
            tr3(
                "As luzes de néon apagam por um segundo. O capítulo de",
                "The neon lights drop for one second. The chapter of",
                "Las luces de neón se apagan por un segundo. El capítulo de"
            ),
            format!(
                "{boss_name} {}",
                tr3("começa agora.", "begins now.", "empieza ahora.")
            )
        ),
        2 => format!(
            "{} {}",
            tr3(
                "O vento corta o bambu. O capítulo de",
                "The wind cuts the bamboo. The chapter of",
                "El viento corta el bambú. El capítulo de"
            ),
            format!(
                "{boss_name} {}",
                tr3("começa agora.", "begins now.", "empieza ahora.")
            )
        ),
        3 => format!(
            "{} {}",
            tr3(
                "A lava encontra o aço. O capítulo de",
                "The lava meets steel. The chapter of",
                "La lava encuentra el acero. El capítulo de"
            ),
            format!(
                "{boss_name} {}",
                tr3("começa agora.", "begins now.", "empieza ahora.")
            )
        ),
        _ => format!(
            "{} {}",
            tr3(
                "A lua prende a respiração. O capítulo de",
                "The moon holds its breath. The chapter of",
                "La luna contiene la respiración. El capítulo de"
            ),
            format!(
                "{boss_name} {}",
                tr3("começa agora.", "begins now.", "empieza ahora.")
            )
        ),
    }
}

fn boss_pages(id: &str, boss_name: &str, hero: &str) -> Vec<Page> {
    match id {
        "bruno" => vec![
            pg(2, tr3("Bruno levantou aquele bairro com os punhos. Para ele, cada luta é uma promessa feita à multidão.", "Bruno lifted that neighborhood with his fists. To him, every fight is a promise made to the crowd.", "Bruno levantó ese barrio con los puños. Para él, cada pelea es una promesa hecha a la multitud.")),
            pg(2, tr3("Você passou pelas minhas ruas batendo forte, garoto. Mas aqui o chão responde por mim.", "You came through my streets hitting hard, kid. But here the ground answers to me.", "Pasaste por mis calles golpeando fuerte, chico. Pero aquí el suelo responde por mí.")),
        ],
        "daichi" => vec![
            pg(2, tr3("Daichi não busca glória: busca manter de pé quem não consegue lutar. Seu peso é o de uma muralha viva.", "Daichi doesn't chase glory: he stands for those who can't fight. His weight is that of a living wall.", "Daichi no busca gloria: se mantiene en pie por quienes no pueden luchar. Su peso es el de un muro vivo.")),
            pg(2, tr3("Se quer passar, empurre. Mas eu prometi proteger este caminho, e promessa minha não sai do lugar.", "If you want through, push. But I promised to protect this path, and my promise does not move.", "Si quieres pasar, empuja. Pero prometí proteger este camino, y mi promesa no se mueve.")),
        ],
        "marlow" => vec![
            pg(2, tr3("Marlow coleciona segredos e dívidas nas docas de Neo-Tokyo. Para ele, o torneio é só outra mesa de apostas.", "Marlow collects secrets and debts on Neo-Tokyo's docks. To him, the tournament is just another betting table.", "Marlow colecciona secretos y deudas en los muelles de Neo-Tokyo. Para él, el torneo es solo otra mesa de apuestas.")),
            pg(2, tr3("Todo mundo tem um preço ou um medo. Vamos descobrir qual é o seu antes do último truque.", "Everyone has a price or a fear. Let's find yours before the last trick.", "Todo el mundo tiene un precio o un miedo. Vamos a descubrir el tuyo antes del último truco.")),
        ],
        "kaname" => vec![
            pg(2, tr3("Kaname carrega uma lâmina que não perdoa hesitação. Nas luzes frias, o silêncio dela corta antes do aço.", "Kaname carries a blade that forgives no hesitation. In cold lights, her silence cuts before steel.", "Kaname lleva una hoja que no perdona la duda. En las luces frías, su silencio corta antes que el acero.")),
            pg(2, tr3("Você fez barulho demais para chegar até aqui. Eu vou medir sua coragem em um único instante.", "You made too much noise getting here. I will measure your courage in a single instant.", "Hiciste demasiado ruido para llegar hasta aquí. Mediré tu valor en un solo instante.")),
        ],
        "lian" => vec![
            pg(2, tr3("Lian aprendeu a lutar ouvindo a água. No bambuzal, cada passo errado vira queda, e cada queda vira lição.", "Lian learned to fight by listening to water. In the bamboo grove, every wrong step becomes a fall, and every fall a lesson.", "Lian aprendió a luchar escuchando el agua. En el bambuzal, cada paso en falso se vuelve caída, y cada caída una lección.")),
            pg(2, tr3("Seu caminho foi duro, mas a correnteza não para por respeito. Mostre se consegue fluir sem quebrar.", "Your path was hard, but the current does not stop out of respect. Show me you can flow without breaking.", "Tu camino fue duro, pero la corriente no se detiene por respeto. Muéstrame que puedes fluir sin romperte.")),
        ],
        "shion" => vec![
            pg(2, tr3("Shion se move como sombra entre folhas. O vale confia nela quando a noite deixa de ser abrigo e vira ameaça.", "Shion moves like shadow between leaves. The valley trusts her when night stops being shelter and becomes threat.", "Shion se mueve como sombra entre hojas. El valle confía en ella cuando la noche deja de ser refugio y se vuelve amenaza.")),
            pg(2, tr3("Eu vi você chegando antes mesmo do vento mudar. Se quer seguir, passe pela minha lâmina sem ser visto.", "I saw you coming before the wind even changed. If you want to go on, pass my blade unseen.", "Te vi llegar antes incluso de que cambiara el viento. Si quieres seguir, pasa mi hoja sin ser visto.")),
        ],
        "garan" => vec![
            pg(2, tr3("Garan é a montanha que aprendeu a andar. Ele não odeia quem desafia seu fogo — apenas testa se vale a pena lembrar.", "Garan is the mountain that learned to walk. He doesn't hate those who challenge his fire — he only tests if they're worth remembering.", "Garan es la montaña que aprendió a caminar. No odia a quien desafía su fuego — solo prueba si vale la pena recordarlo.")),
            pg(2, tr3("Chegou longe, pequeno guerreiro. Agora mostre se seu espírito é ferro ou cinza.", "You came far, little warrior. Now show me whether your spirit is iron or ash.", "Llegaste lejos, pequeño guerrero. Ahora muéstrame si tu espíritu es hierro o ceniza.")),
        ],
        "haruki" => vec![
            pg(2, tr3("Haruki ri do perigo como quem convida a rua inteira para a briga. A caldeira é só mais um palco para ele.", "Haruki laughs at danger like someone inviting the whole street to a fight. The caldera is just another stage to him.", "Haruki se ríe del peligro como quien invita a toda la calle a pelear. La caldera es solo otro escenario para él.")),
            pg(2, tr3("Finalmente! Um rosto novo na fumaça. Vem, me faz sentir que essa subida valeu a pena!", "Finally! A new face in the smoke. Come on, make me feel this climb was worth it!", "¡Por fin! Una cara nueva en el humo. ¡Vamos, hazme sentir que esta subida valió la pena!")),
        ],
        "valdric" => vec![
            pg(2, tr3("Valdric guarda o último portão há mais tempo do que as cidades lembram. Seu julgamento não é raiva — é idade, peso e destino.", "Valdric has guarded the final gate longer than cities remember. His judgment is not anger — it is age, weight, and destiny.", "Valdric guarda la última puerta desde hace más tiempo del que las ciudades recuerdan. Su juicio no es ira — es edad, peso y destino.")),
            pg(2, tr3("Muitos chegaram ao meu portão acreditando ser o fim da história. Mostre-me o que torna você diferente.", "Many reached my gate believing they were the end of the story. Show me what makes you different.", "Muchos llegaron a mi puerta creyendo ser el final de la historia. Muéstrame qué te hace diferente.")),
        ],
        "kaito" => vec![
            pg(2, tr3("Kaito treina como se cada golpe fosse uma resposta ao destino. No portão final, ele luta para provar que esforço vence sangue.", "Kaito trains as if every strike were an answer to fate. At the final gate, he fights to prove effort beats blood.", "Kaito entrena como si cada golpe fuera una respuesta al destino. En la puerta final, lucha para probar que el esfuerzo vence a la sangre.")),
            pg(2, tr3("Se você quer o topo, vai ter que passar pelo meu punho. Sem atalhos, sem desculpas.", "If you want the top, you'll have to get past my fist. No shortcuts, no excuses.", "Si quieres la cima, tendrás que pasar por mi puño. Sin atajos, sin excusas.")),
        ],
        _ => vec![
            pg(2, format!("{} {} {}", tr3("O nome", "The name", "El nombre"), boss_name, tr3("corre pela multidão. Este capítulo não será esquecido.", "runs through the crowd. This chapter will not be forgotten.", "recorre a la multitud. Este capítulo no será olvidado."))),
            pg(2, tr3("Você chegou longe demais para recuar. Vamos ver se merece virar a próxima página.", "You came too far to turn back. Let's see if you deserve to turn the next page.", "Llegaste demasiado lejos para retroceder. Veamos si mereces pasar la página.")),
        ],
    }
}

fn hero_reply(stage: usize, hero: &str, boss_name: &str) -> String {
    let _ = hero;
    match stage {
        0 => format!(
            "{} {boss_name}. {}",
            tr3(
                "Eu ouvi seu nome em cada rua,",
                "I heard your name on every street,",
                "Escuché tu nombre en cada calle,"
            ),
            tr3(
                "mas hoje eu escrevo meu próprio caminho.",
                "but today I write my own path.",
                "pero hoy escribo mi propio camino."
            )
        ),
        1 => format!(
            "{} {boss_name}. {}",
            tr3(
                "Neo-Tokyo pode apostar contra mim,",
                "Neo-Tokyo can bet against me,",
                "Neo-Tokyo puede apostar en mi contra,"
            ),
            tr3(
                "eu só preciso de uma chance para virar a mesa.",
                "I only need one chance to flip the table.",
                "solo necesito una oportunidad para voltear la mesa."
            )
        ),
        2 => format!(
            "{} {boss_name}. {}",
            tr3(
                "O bambuzal pode testar meu passo,",
                "The bamboo grove can test my step,",
                "El bambuzal puede probar mi paso,"
            ),
            tr3(
                "mas eu não vim até aqui para quebrar.",
                "but I didn't come this far to break.",
                "pero no llegué hasta aquí para romperme."
            )
        ),
        3 => format!(
            "{} {boss_name}. {}",
            tr3(
                "Se o fogo é o seu julgamento,",
                "If fire is your judgment,",
                "Si el fuego es tu juicio,"
            ),
            tr3(
                "então vou atravessar ele de olhos abertos.",
                "then I'll walk through it with open eyes.",
                "entonces lo cruzaré con los ojos abiertos."
            )
        ),
        _ => format!(
            "{} {boss_name}. {}",
            tr3(
                "O último portão está diante de mim,",
                "The final gate stands before me,",
                "La última puerta está ante mí,"
            ),
            tr3(
                "e eu vou atravessar.",
                "and I will cross it.",
                "y voy a cruzarla."
            )
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_story_boss_has_a_chapter() {
        let cases = [
            (0, "bruno"),
            (0, "daichi"),
            (1, "marlow"),
            (1, "kaname"),
            (2, "lian"),
            (2, "shion"),
            (3, "garan"),
            (3, "haruki"),
            (4, "valdric"),
            (4, "kaito"),
        ];
        for (stage, id) in cases {
            let pages = script(stage, id, id, "Hero");
            assert!(pages.len() >= 5, "{id} chapter too short");
            assert!(pages.iter().any(|p| p.who == 2), "{id} needs boss voice");
            assert!(pages.iter().any(|p| p.who == 1), "{id} needs hero voice");
        }
        assert!(is(STORY_BOSS_CHAPTER));
        assert!(!is(0));
    }

    #[test]
    fn chapter_titles_name_the_boss() {
        let (chapter, card_name) = chapter_title(2, "Lian");
        assert!(chapter.contains("3"));
        assert_eq!(card_name, "LIAN");
        let (top, who) = card(4, "Valdric");
        assert!(!top.is_empty());
        assert_eq!(who, "VALDRIC");
    }
}

use super::{pg, Page};
use crate::boss::catalog::{clean_id, profile};
use crate::boss::text::LocalText;
use crate::i18n::tr3;

const fn lt(pt: &'static str, en: &'static str, es: &'static str) -> LocalText {
    LocalText::new(pt, en, es)
}

fn fill(text: LocalText, pairs: &[(&str, &str)]) -> String {
    let mut out = text.shown().to_string();
    for (key, value) in pairs {
        out = out.replace(key, value);
    }
    out
}

fn phase_name(id: &str, index: usize, fallback: &str) -> String {
    profile(id)
        .and_then(|p| p.phases.get(index))
        .map_or_else(|| fallback.to_string(), |p| p.name.shown().to_string())
}

pub(super) fn script(
    kind: u8,
    hero: &str,
    hero_quote: &str,
    boss_id: &str,
    boss_name: &str,
    boss_line: &str,
) -> Vec<Page> {
    let id = clean_id(boss_id);
    let Some(profile) = profile(id) else {
        return vec![pg(
            2,
            if boss_line.is_empty() {
                tr3(
                    "Então mostre por que chegou até aqui.",
                    "Then show me why you made it this far.",
                    "Entonces muéstrame por qué llegaste hasta aquí.",
                )
            } else {
                boss_line
            },
        )];
    };
    let lines = &profile.lines;
    let arena = crate::i18n::stage_names::shown(crate::boss::final_arena(id, 1).name);
    let names = [
        ("{hero}", hero),
        ("{boss}", boss_name),
        ("{arena}", arena),
        ("{epithet}", profile.epithet.shown()),
    ];
    match kind {
        1 => {
            let first = if boss_line.is_empty() { lines.prefight.filled(hero, boss_name) } else { boss_line.to_string() };
            vec![
                pg(0, fill(lt(
                    "Oito rivais caíram. {arena} treme sob a presença de {boss}, {epithet}.",
                    "Eight rivals have fallen. {arena} trembles under the presence of {boss}, {epithet}.",
                    "Ocho rivales cayeron. {arena} tiembla bajo la presencia de {boss}, {epithet}.",
                ), &names)),
                pg(2, first),
                pg(1, fill(lt(
                    "Não importa quantas fases você guarde, {boss}. Eu vou derrubar todas!",
                    "No matter how many phases you keep hidden, {boss}. I will bring them all down!",
                    "No importa cuántas fases guardes, {boss}. ¡Voy a derribarlas todas!",
                ), &names)),
                pg(2, lines.taunt.filled(hero, boss_name)),
                pg(1, fill(lt(
                    "Então é isso que separa os fracos dos campeões? Venha e me mostre!",
                    "So this is what separates the weak from champions? Come and show me!",
                    "¿Esto es lo que separa a los débiles de los campeones? ¡Ven y muéstramelo!",
                ), &names)),
                pg(2, fill(lt(
                    "Que comece o seu último ato, {hero}!",
                    "Let your final act begin, {hero}!",
                    "¡Que comience tu último acto, {hero}!",
                ), &names)),
            ]
        }
        3 => {
            let second = phase_name(id, 1, "Despertar");
            let names2 = [("{hero}", hero), ("{boss}", boss_name), ("{arena}", arena), ("{phase}", second.as_str())];
            vec![
                pg(0, fill(lt(
                    "Ajoelhado por um instante, {boss} ergue o olhar enquanto {arena} se parte sob uma energia ancestral.",
                    "Kneeling for an instant, {boss} looks up as {arena} cracks under an ancestral power.",
                    "Arrodillado por un instante, {boss} alza la mirada mientras {arena} se parte bajo una energía ancestral.",
                ), &names)),
                pg(2, lines.awakening.filled(hero, boss_name)),
                pg(0, fill(lt(
                    "O horizonte muda de cor. Uma nova aura envolve {boss} e o chão se recobre de energia.",
                    "The horizon changes color. A new aura surrounds {boss} and the ground fills with energy.",
                    "El horizonte cambia de color. Una nueva aura envuelve a {boss} y el suelo se cubre de energía.",
                ), &names)),
                pg(2, fill(lt(
                    "Contemple a minha forma {phase}! Não haverá piedade a partir de agora.",
                    "Behold my {phase} form! There will be no mercy from now on.",
                    "¡Contempla mi forma {phase}! No habrá piedad a partir de ahora.",
                ), &names2)),
                pg(1, fill(lt(
                    "Mesmo que você desperte outra forma, {boss}, eu continuo de pé!",
                    "Even if you awaken another form, {boss}, I remain standing!",
                    "Aunque despiertes otra forma, {boss}, ¡sigo en pie!",
                ), &names)),
                pg(2, lines.phase2_goad.filled(hero, boss_name)),
            ]
        }
        4 => {
            vec![
                pg(0, fill(lt(
                    "Golpes supersônicos rasgam a atmosfera. {hero} e {boss} duelam em velocidade frenética entre fagulhas de energia.",
                    "Supersonic blows tear the air. {hero} and {boss} duel at frantic speed amid sparks of energy.",
                    "Golpes supersónicos rasgan el aire. {hero} y {boss} se enfrentan a velocidad frenética entre chispas de energía.",
                ), &names)),
                pg(1, fill(lt(
                    "Não há abismo que apague a minha vontade! Eu vou quebrar o seu último selo, {boss}!",
                    "No abyss can snuff out my will! I will break your last seal, {boss}!",
                    "¡Ningún abismo apaga mi voluntad! ¡Romperé tu último sello, {boss}!",
                ), &names)),
                pg(2, lines.climax.filled(hero, boss_name)),
                pg(0, fill(lt(
                    "O vórtice estremece. A aura de {boss} irrompe e transforma {arena} por completo.",
                    "The vortex quakes. {boss}'s aura bursts out and transforms {arena} entirely.",
                    "El vórtice se estremece. El aura de {boss} irrumpe y transforma {arena} por completo.",
                ), &names)),
                pg(2, lines.phase3_goad.filled(hero, boss_name)),
                pg(1, fill(lt(
                    "Venha com todo o seu poder! Vamos decidir o destino deste mundo agora!",
                    "Come at me with all your power! Let's decide this world's fate right now!",
                    "¡Ven con todo tu poder! ¡Decidamos ahora el destino de este mundo!",
                ), &names)),
            ]
        }
        5 => vec![
            pg(0, fill(lt(
                "Em um estouro ofuscante de energia, {hero} avança e desfere o golpe decisivo em {boss}!",
                "In a blinding burst of energy, {hero} charges in and lands the decisive blow on {boss}!",
                "En un estallido cegador de energía, {hero} avanza y asesta el golpe decisivo en {boss}!",
            ), &names)),
            pg(1, if hero_quote.is_empty() { fill(lt("Sua era de tirania acabou! O torneio encontrou o seu campeão!", "Your era of tyranny is over! The tournament has found its champion!", "¡Tu era de tiranía terminó! ¡El torneo encontró a su campeón!"), &names) } else { hero_quote.to_string() }),
            pg(2, lines.defeat.filled(hero, boss_name)),
            pg(0, fill(lt(
                "A arma de {boss} se fragmenta em partículas de luz e o silêncio toma {arena}.",
                "{boss}'s weapon shatters into particles of light and silence falls over {arena}.",
                "El arma de {boss} se fragmenta en partículas de luz y el silencio cubre {arena}.",
            ), &names)),
            pg(0, fill(lt(
                "A escuridão que cobria o céu racha e se dissolve. Os primeiros raios da alvorada banham a terra.",
                "The darkness covering the sky cracks and dissolves. The first rays of dawn bathe the land.",
                "La oscuridad que cubría el cielo se agrieta y se disuelve. Los primeros rayos del alba bañan la tierra.",
            ), &names)),
            pg(2, lines.last_words.filled(hero, boss_name)),
        ],
        2 => vec![
            pg(2, fill(lt(
                "Então é assim que termina... nas mãos de {hero}...",
                "So this is how it ends... at the hands of {hero}...",
                "Así que así termina... en manos de {hero}...",
            ), &names)),
            pg(1, lines.reply.filled(hero, boss_name)),
            pg(0, lines.ending_a.filled(hero, boss_name)),
            pg(0, lines.ending_b.filled(hero, boss_name)),
            pg(0, fill(lt(
                "FIM DA JORNADA DE {hero} — MAIS UMA LENDA GRAVADA NO TORNEIO DO ECLIPSE.",
                "END OF {hero}'S JOURNEY — ANOTHER LEGEND CARVED IN THE ECLIPSE TOURNAMENT.",
                "FIN DEL VIAJE DE {hero} — OTRA LEYENDA GRABADA EN EL TORNEO DEL ECLIPSE.",
            ), &names)),
        ],
        _ => vec![pg(0, fill(lt("O torneio continua em {arena}.", "The tournament continues in {arena}.", "El torneo continúa en {arena}."), &names))],
    }
}

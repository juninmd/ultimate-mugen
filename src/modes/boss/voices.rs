use super::text::LocalText;

#[derive(Clone, Copy, Debug)]
pub struct Voice {
    pub boss: &'static str,
    pub watch: LocalText,
    pub advice: LocalText,
    pub gloat: LocalText,
    pub next: LocalText,
}

const fn l(pt: &'static str, en: &'static str, es: &'static str) -> LocalText {
    LocalText::new(pt, en, es)
}

const VOICES: [Voice; 9] = [
    Voice {
        boss: "oboro",
        watch: l("Deixe {hero} subir. Cada passo dessa escada já estava no meu sonho.", "Let {hero} climb. Every step of that stair was already in my dream.", "Deja que {hero} suba. Cada paso de esa escalera ya estaba en mi sueño."),
        advice: l("{boss} mostra o que você quer ver. Quando tudo parecer fácil, desconfie.", "{boss} shows you what you want to see. When it all feels easy, be wary.", "{boss} te muestra lo que quieres ver. Cuando todo parezca fácil, desconfía."),
        gloat: l("Eu vi esta queda mil vezes. Você nunca se levanta.", "I have seen this fall a thousand times. You never get up.", "He visto esta caída mil veces. Nunca te levantas."),
        next: l("Um eclipse se apaga... e a lua já está pedindo outro.", "One eclipse fades... and the moon is already asking for another.", "Un eclipse se apaga... y la luna ya está pidiendo otro."),
    },
    Voice {
        boss: "garan",
        watch: l("Cinzas não contam histórias. Traga {hero} até o portão e eu termino esta.", "Ashes tell no tales. Bring {hero} to the gate and I will finish this one.", "Las cenizas no cuentan historias. Trae a {hero} al portal y yo termino esta."),
        advice: l("{boss} não desvia de nada. Quem tenta vencer só na força vira cinza.", "{boss} dodges nothing. Whoever tries to win on strength alone turns to ash.", "{boss} no esquiva nada. Quien intenta ganar solo con fuerza acaba en ceniza."),
        gloat: l("Quebrou. Igual a todos. Varram o chão.", "Broken. Same as all the others. Sweep the floor.", "Se rompió. Igual que todos. Barran el suelo."),
        next: l("O portão ainda está quente. Quem vem bater agora?", "The gate is still hot. Who comes knocking now?", "El portal aún está caliente. ¿Quién viene a tocar ahora?"),
    },
    Voice {
        boss: "valdric",
        watch: l("Sangue comum na minha escadaria? Que suba. A queda fica mais alta.", "Common blood on my staircase? Let it climb. The fall only gets longer.", "¿Sangre común en mi escalinata? Que suba. La caída será más alta."),
        advice: l("{boss} luta como quem dá ordens. Não obedeça ao ritmo dele.", "{boss} fights like someone giving orders. Do not obey his rhythm.", "{boss} pelea como quien da órdenes. No obedezcas su ritmo."),
        gloat: l("De joelhos. Enfim, a postura correta diante de um trono.", "On your knees. At last, the proper posture before a throne.", "De rodillas. Por fin, la postura correcta ante un trono."),
        next: l("Um império não morre. Ele espera alguém tocar na coroa.", "An empire does not die. It waits for someone to touch the crown.", "Un imperio no muere. Espera a que alguien toque la corona."),
    },
    Voice {
        boss: "suzume",
        watch: l("Hoje andei na sombra de {hero}. Duas vezes. Ninguém percebeu.", "Today I walked in the shadow of {hero}. Twice. No one noticed.", "Hoy caminé en la sombra de {hero}. Dos veces. Nadie lo notó."),
        advice: l("{boss} só aparece depois de acertar você. Olhe para as pétalas, não para ela.", "{boss} only shows up after hitting you. Watch the petals, not her.", "{boss} solo aparece después de golpearte. Mira los pétalos, no a ella."),
        gloat: l("Silêncio. É assim que uma flor se fecha.", "Silence. This is how a flower closes.", "Silencio. Así se cierra una flor."),
        next: l("Cheguei antes do convite. Olhe de novo para a sua sombra.", "I arrived before the invitation. Look at your shadow again.", "Llegué antes que la invitación. Mira otra vez tu sombra."),
    },
    Voice {
        boss: "sylene",
        watch: l("Tanto calor para subir até aqui. Vai ser lindo ver congelar.", "So much warmth, just to climb this far. It will be lovely to watch it freeze.", "Tanto calor para subir hasta aquí. Será hermoso verlo congelarse."),
        advice: l("Contra {boss}, ficar no mesmo lugar é perder. O frio chega antes do golpe.", "Against {boss}, standing in one place is losing. The cold lands before the blow.", "Contra {boss}, quedarse en el mismo sitio es perder. El frío llega antes que el golpe."),
        gloat: l("Fique no chão. O gelo é gentil com quem desiste.", "Stay down. The ice is kind to those who give up.", "Quédate en el suelo. El hielo es amable con quien se rinde."),
        next: l("O salão voltou a congelar. Alguém está vindo.", "The hall is freezing over again. Someone is coming.", "El salón vuelve a congelarse. Alguien viene."),
    },
    Voice {
        boss: "kaname",
        watch: l("Contei daqui os golpes de {hero}. Faltou um. Eu ensino qual.", "I counted the blows of {hero} from here. One was missing. I will teach which.", "Conté desde aquí los golpes de {hero}. Faltó uno. Yo enseñaré cuál."),
        advice: l("{boss} espera você errar. Não ataque só por medo do silêncio.", "{boss} waits for your mistake. Do not attack just because you fear the silence.", "{boss} espera tu error. No ataques solo por miedo al silencio."),
        gloat: l("Sua guarda se abriu antes da sua coragem. Levante, ou embainhe.", "Your guard opened before your courage did. Stand, or sheathe your blade.", "Tu guardia se abrió antes que tu coraje. Levántate, o envaina."),
        next: l("O inverno voltou. A minha lâmina também.", "Winter is back. So is my blade.", "El invierno ha vuelto. Mi hoja también."),
    },
    Voice {
        boss: "marlow",
        watch: l("Que ventania {hero} traz! Soltem as velas, temos visita!", "What a gale {hero} brings! Loose the sails, we have company!", "¡Qué vendaval trae {hero}! ¡Suelten las velas, tenemos visita!"),
        advice: l("{boss} aposta tudo, até o próprio navio. Deixe que ele arrisque primeiro.", "{boss} bets everything, even his own ship. Let him take the first risk.", "{boss} lo apuesta todo, hasta su propio barco. Deja que arriesgue primero."),
        gloat: l("Nau virada! Faltou leme, sobrou coragem.", "Ship capsized! Plenty of courage, not enough rudder.", "¡Nave volcada! Faltó timón, sobró coraje."),
        next: l("Terra à vista! E olha só... tem gente nova querendo briga.", "Land ho! And look at that... someone new is asking for a fight.", "¡Tierra a la vista! Y mira eso... hay gente nueva buscando pelea."),
    },
    Voice {
        boss: "byakuren",
        watch: l("Uma pétala caiu fora do lugar. Deve ser {hero}.", "One petal has fallen out of place. That must be {hero}.", "Un pétalo cayó fuera de lugar. Debe de ser {hero}."),
        advice: l("A lâmina de {boss} se divide em mil. Não conte as pétalas, passe entre elas.", "The blade of {boss} splits into a thousand. Do not count the petals, slip between them.", "La hoja de {boss} se divide en mil. No cuentes los pétalos, pasa entre ellos."),
        gloat: l("Você caiu com menos ruído do que eu esperava. É um elogio.", "You fell more quietly than I expected. That is a compliment.", "Caíste con menos ruido del que esperaba. Es un elogio."),
        next: l("A primavera acabou cedo demais. Alguém me deve uma explicação.", "Spring ended far too early. Someone owes me an explanation.", "La primavera terminó demasiado pronto. Alguien me debe una explicación."),
    },
    Voice {
        boss: "shion",
        watch: l("A lua me contou que {hero} vem. Vou deixar a luz acesa.", "The moon told me {hero} is coming. I will leave the light on.", "La luna me contó que {hero} viene. Dejaré la luz encendida."),
        advice: l("{boss} luta com o peso de um exílio. Faça a noite ser curta.", "{boss} fights with the weight of an exile. Make the night a short one.", "{boss} pelea con el peso de un exilio. Haz que la noche sea corta."),
        gloat: l("A noite é longa. A sua acabou primeiro.", "The night is long. Yours ended first.", "La noche es larga. La tuya terminó primero."),
        next: l("Fechem as cortinas. A lua negra nasce para quem perde o sono.", "Close the curtains. The black moon rises for those who cannot sleep.", "Cierren las cortinas. La luna negra sale para quien pierde el sueño."),
    },
];

const STRANGER: Voice = Voice {
    boss: "",
    watch: l("Quem é {hero}? Não importa. Nesta arena, todo nome acaba igual.", "Who is {hero}? It does not matter. In this arena every name ends the same.", "¿Quién es {hero}? No importa. En esta arena todo nombre acaba igual."),
    advice: l("{boss} nunca perdeu aqui. Só quer dizer que ninguém tentou do seu jeito.", "{boss} has never lost here. It only means no one tried it your way.", "{boss} nunca ha perdido aquí. Solo significa que nadie lo intentó a tu manera."),
    gloat: l("Acabou. Ninguém se levanta duas vezes.", "It is over. No one gets up twice.", "Se acabó. Nadie se levanta dos veces."),
    next: l("Uma coroa caiu. A próxima já tem dono.", "One crown has fallen. The next one already has an owner.", "Una corona cayó. La próxima ya tiene dueño."),
};

pub fn voice(boss: &str) -> &'static Voice {
    let id = super::clean_id(boss);
    VOICES.iter().find(|voice| voice.boss == id).unwrap_or(&STRANGER)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boss::FINAL_BOSSES;

    #[test]
    fn every_final_boss_speaks_with_a_voice_of_its_own_in_every_language() {
        let mut said = std::collections::BTreeSet::new();
        for id in FINAL_BOSSES {
            let v = voice(id);
            assert_eq!(v.boss, id);
            for line in [v.watch, v.advice, v.gloat, v.next] {
                assert!(line.is_complete(), "{id}: {line:?}");
                assert!(said.insert(line.pt), "{id} repeats {}", line.pt);
                for tag in ["{hero}", "{boss}"] {
                    assert!([line.en, line.es].iter().all(|text| text.contains(tag) == line.pt.contains(tag)), "{id}: {tag} in {}", line.pt);
                }
            }
        }
        assert_eq!(voice("umf:garan").boss, "garan");
        assert_eq!(voice("kfm").boss, "");
    }
}

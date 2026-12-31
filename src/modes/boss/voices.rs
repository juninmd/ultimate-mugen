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
        watch: l("Deixe {hero} subir as Casas do Eclipse. Eu fui o primeiro teste — e serei o último no cume.", "Let {hero} climb the Eclipse Houses. I was the first trial — and I will be the last at the summit.", "Deja que {hero} suba las Casas del Eclipse. Fui la primera prueba — y seré la última en la cima."),
        advice: l("{boss} mostra o que você quer ver. Quando tudo parecer fácil, desconfie.", "{boss} shows you what you want to see. When it all feels easy, be wary.", "{boss} te muestra lo que quieres ver. Cuando todo parezca fácil, desconfía."),
        gloat: l("Eu vi esta queda mil vezes. Você nunca se levanta.", "I have seen this fall a thousand times. You never get up.", "He visto esta caída mil veces. Nunca te levantas."),
        next: l("O primeiro selo caiu, mas minhas oito Casas despertam. Garan, abra o Portão das Cinzas!", "The first seal fell, yet my eight Houses awaken. Garan, open the Gate of Ashes!", "El primer sello cayó, pero mis ocho Casas despiertan. ¡Garan, abre el Portal de las Cenizas!"),
    },
    Voice {
        boss: "garan",
        watch: l("Oboro prometeu um desafiante digno na I Casa. Traga {hero} às Cinzas antes que Valdric reclame.", "Oboro promised a worthy challenger at House I. Bring {hero} to the Ashes before Valdric complains.", "Oboro prometió un retador digno en la Casa I. Trae a {hero} a las Cenizas antes de que Valdric se queje."),
        advice: l("{boss} não desvia de nada. Quem tenta vencer só na força vira cinza.", "{boss} dodges nothing. Whoever tries to win on strength alone turns to ash.", "{boss} no esquiva nada. Quien intenta ganar solo con fuerza acaba en ceniza."),
        gloat: l("Quebrou. Igual a todos. Varram o chão.", "Broken. Same as all the others. Sweep the floor.", "Se rompió. Igual que todos. Barran el suelo."),
        next: l("As cinzas da I Casa se apagam... suba então à II Casa e encare a coroa de Valdric.", "The ashes of House I cool... climb then to House II and face Valdric's crown.", "Las cenizas de la Casa I se apagan... sube entonces a la Casa II y enfrenta la corona de Valdric."),
    },
    Voice {
        boss: "valdric",
        watch: l("Garan deixou {hero} passar? Que suba à II Casa; minha coroa jurou lealdade apenas ao Eclipse de Oboro.", "Garan let {hero} pass? Let them climb to House II; my crown swore fealty only to Oboro's Eclipse.", "¿Garan dejó pasar a {hero}? Que suba a la Casa II; mi corona juró lealtad solo al Eclipse de Oboro."),
        advice: l("{boss} luta como quem dá ordens. Não obedeça ao ritmo dele.", "{boss} fights like someone giving orders. Do not obey his rhythm.", "{boss} pelea como quien da órdenes. No obedezcas su ritmo."),
        gloat: l("De joelhos. Enfim, a postura correta diante de um trono.", "On your knees. At last, the proper posture before a throne.", "De rodillas. Por fin, la postura correcta ante un trono."),
        next: l("Se meu trono racha, as sombras da III Casa já esperam... Suzume não perdoará sua ousadia.", "If my throne cracks, the shadows of House III already wait... Suzume will not forgive your boldness.", "Si mi trono se agrieta, las sombras de la Casa III ya esperan... Suzume no perdonará tu osadía."),
    },
    Voice {
        boss: "suzume",
        watch: l("Valdric caiu no barulho. Na III Casa dos Espelhos, {hero} verá por que Oboro apagou meu clã.", "Valdric fell in noise. In House III of Mirrors, {hero} will see why Oboro erased my clan.", "Valdric cayó con ruido. En la Casa III de los Espejos, {hero} verá por qué Oboro borró mi clan."),
        advice: l("{boss} só aparece depois de acertar você. Olhe para as pétalas, não para ela.", "{boss} only shows up after hitting you. Watch the petals, not her.", "{boss} solo aparece después de golpearte. Mira los pétalos, no a ella."),
        gloat: l("Silêncio. É assim que uma flor se fecha.", "Silence. This is how a flower closes.", "Silencio. Así se cierra una flor."),
        next: l("Meus espelhos se quebram... mas o gelo de Sylene na IV Casa vai congelar seus passos.", "My mirrors shatter... yet Sylene's frost in House IV will freeze your steps.", "Mis espejos se rompen... pero el hielo de Sylene en la Casa IV congelará tus pasos."),
    },
    Voice {
        boss: "sylene",
        watch: l("As pétalas de Suzume murcharam. Na IV Casa, o pacto de Oboro mantém meu inverno intacto contra {hero}.", "Suzume's petals withered. In House IV, Oboro's pact keeps my winter unbroken against {hero}.", "Los pétalos de Suzume se marchitaron. En la Casa IV, el pacto de Oboro mantiene mi invierno intacto ante {hero}."),
        advice: l("Contra {boss}, ficar no mesmo lugar é perder. O frio chega antes do golpe.", "Against {boss}, standing in one place is losing. The cold lands before the blow.", "Contra {boss}, quedarse en el mismo sitio es perder. El frío llega antes que el golpe."),
        gloat: l("Fique no chão. O gelo é gentil com quem desiste.", "Stay down. The ice is kind to those who give up.", "Quédate en el suelo. El hielo es amable con quien se rinde."),
        next: l("O degelo abriu a escada da V Casa... que o sino de Kaname julgue a sua lâmina.", "The thaw opened the stair to House V... may Kaname's bell judge your blade.", "El deshielo abrió la escalera a la Casa V... que la campana de Kaname juzgue tu hoja."),
    },
    Voice {
        boss: "kaname",
        watch: l("Sylene cedeu ao calor de {hero}. Na V Casa da Lâmina Silenciosa, ninguém sobe a Oboro sem passar pelo sino.", "Sylene yielded to {hero}'s warmth. In House V of the Silent Blade, none climb to Oboro without passing the bell.", "Sylene cedió al calor de {hero}. En la Casa V de la Hoja Silenciosa, nadie sube hacia Oboro sin pasar la campana."),
        advice: l("{boss} espera você errar. Não ataque só por medo do silêncio.", "{boss} waits for your mistake. Do not attack just because you fear the silence.", "{boss} espera tu error. No ataques solo por miedo al silencio."),
        gloat: l("Sua guarda se abriu antes da sua coragem. Levante, ou embainhe.", "Your guard opened before your courage did. Stand, or sheathe your blade.", "Tu guardia se abrió antes que tu coraje. Levántate, o envaina."),
        next: l("O sino tocou por mim. Além da névoa, Marlow aguarda na VI Casa da Tempestade.", "The bell tolled for me. Beyond the mist, Marlow waits in House VI of the Tempest.", "La campana sonó por mí. Más allá de la niebla, Marlow espera en la Casa VI de la Tempestad."),
    },
    Voice {
        boss: "marlow",
        watch: l("Kaname ficou calado demais! Na VI Casa, {hero} atravessa meu mar astral ou afunda antes de ver Oboro!", "Kaname stayed far too quiet! In House VI, {hero} crosses my astral sea or sinks before seeing Oboro!", "¡Kaname estuvo demasiado callado! En la Casa VI, ¡{hero} cruza mi mar astral o se hunde antes de ver a Oboro!"),
        advice: l("{boss} aposta tudo, até o próprio navio. Deixe que ele arrisque primeiro.", "{boss} bets everything, even his own ship. Let him take the first risk.", "{boss} lo apuesta todo, hasta su propio barco. Deja que arriesgue primero."),
        gloat: l("Nau virada! Faltou leme, sobrou coragem.", "Ship capsized! Plenty of courage, not enough rudder.", "¡Nave volcada! Faltó timón, sobró coraje."),
        next: l("Vento a favor para você! Suba à VII Casa — as pétalas de Byakuren já cobrem o céu!", "Fair winds to you! Climb to House VII — Byakuren's petals already fill the sky!", "¡Buen viento para ti! Sube a la Casa VII: ¡los pétalos de Byakuren ya cubren el cielo!"),
    },
    Voice {
        boss: "byakuren",
        watch: l("O corsário abriu passagem a {hero}. Na VII Casa, o pacto do Eclipse preserva minha primavera eterna.", "The corsair opened the way for {hero}. In House VII, the Eclipse pact preserves my eternal spring.", "El corsario abrió el paso a {hero}. En la Casa VII, el pacto del Eclipse preserva mi primavera eterna."),
        advice: l("A lâmina de {boss} se divide em mil. Não conte as pétalas, passe entre elas.", "The blade of {boss} splits into a thousand. Do not count the petals, slip between them.", "La hoja de {boss} se divide en mil. No cuentes los pétalos, pasa entre ellos."),
        gloat: l("Você caiu com menos ruído do que eu esperava. É um elogio.", "You fell more quietly than I expected. That is a compliment.", "Caíste con menos ruido del que esperaba. Es un elogio."),
        next: l("Minhas pétalas caem diante de você. Resta apenas Shion na VIII Casa antes do próprio Oboro.", "My petals fall before you. Only Shion remains in House VIII before Oboro himself.", "Mis pétalos caen ante ti. Solo queda Shion en la Casa VIII antes del propio Oboro."),
    },
    Voice {
        boss: "shion",
        watch: l("Sete Casas caíram sob os passos de {hero}. Na VIII Casa da Lua Negra, eu decido se você alcança Oboro.", "Seven Houses fell beneath {hero}'s steps. In House VIII of the Black Moon, I decide if you reach Oboro.", "Siete Casas cayeron bajo los pasos de {hero}. En la Casa VIII de la Luna Negra, yo decido si alcanzas a Oboro."),
        advice: l("{boss} luta com o peso de um exílio. Faça a noite ser curta.", "{boss} fights with the weight of an exile. Make the night a short one.", "{boss} pelea con el peso de un exilio. Haz que la noche sea corta."),
        gloat: l("A noite é longa. A sua acabou primeiro.", "The night is long. Yours ended first.", "La noche es larga. La tuya terminó primero."),
        next: l("A última guarda caiu. A Casa Suprema se abre — Oboro, o primeiro e último Eclipse, espera no cume.", "The last guard has fallen. The Supreme House opens — Oboro, the first and final Eclipse, waits at the summit.", "La última guardia cayó. La Casa Suprema se abre: Oboro, el primer y último Eclipse, espera en la cima."),
    },
];

const STRANGER: Voice = Voice {
    boss: "",
    watch: l(
        "Quem é {hero}? Não importa. Nesta arena, todo nome acaba igual.",
        "Who is {hero}? It does not matter. In this arena every name ends the same.",
        "¿Quién es {hero}? No importa. En esta arena todo nombre acaba igual.",
    ),
    advice: l(
        "{boss} nunca perdeu aqui. Só quer dizer que ninguém tentou do seu jeito.",
        "{boss} has never lost here. It only means no one tried it your way.",
        "{boss} nunca ha perdido aquí. Solo significa que nadie lo intentó a tu manera.",
    ),
    gloat: l(
        "Acabou. Ninguém se levanta duas vezes.",
        "It is over. No one gets up twice.",
        "Se acabó. Nadie se levanta dos veces.",
    ),
    next: l(
        "Uma coroa caiu. A próxima já tem dono.",
        "One crown has fallen. The next one already has an owner.",
        "Una corona cayó. La próxima ya tiene dueño.",
    ),
};

pub fn voice(boss: &str) -> &'static Voice {
    let id = super::clean_id(boss);
    VOICES
        .iter()
        .find(|voice| voice.boss == id)
        .unwrap_or(&STRANGER)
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
                    assert!(
                        [line.en, line.es]
                            .iter()
                            .all(|text| text.contains(tag) == line.pt.contains(tag)),
                        "{id}: {tag} in {}",
                        line.pt
                    );
                }
            }
        }
        assert_eq!(voice("umf:garan").boss, "garan");
        assert_eq!(voice("kfm").boss, "");
    }
}

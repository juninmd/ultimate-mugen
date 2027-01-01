use super::{pg, Page};

fn clean(hero_id: &str) -> &str {
    hero_id.strip_prefix("umf:").unwrap_or(hero_id)
}

fn t3(pt: String, en: String, es: String) -> String {
    match crate::i18n::get() {
        crate::i18n::Lang::Pt => pt,
        crate::i18n::Lang::En => en,
        crate::i18n::Lang::Es => es,
    }
}

pub(crate) fn taunt(hero_id: &str, hero: &str, boss_name: &str) -> Page {
    let h = hero.trim();
    let who = h;
    let _ = boss_name;
    let line = match clean(hero_id) {
        "kungfu" | "kung_fu_man" | "kung-fu-man" | "kfm" => t3(
            format!("{who}, seu kung fu de dojo não passa de aquecimento. Eu vou quebrar sua postura antes do primeiro grito."),
            format!("{who}, your dojo kung fu is just a warm-up. I will break your stance before the first shout."),
            format!("{who}, tu kung fu de dojo no es más que calentamiento. Romperé tu postura antes del primer grito."),
        ),
        "kyo" | "kyo_kusanagi" => t3(
            format!("{who}, essas chamas de herança são só brasas perto do meu poder. Mostre se o seu fogo não apaga no primeiro golpe."),
            format!("{who}, those inherited flames are mere embers next to my power. Show me your fire does not die on the first hit."),
            format!("{who}, esas llamas heredadas son solo brasas frente a mi poder. Demuestra que tu fuego no se apaga al primer golpe."),
        ),
        "iori" | "iori_yagami" => t3(
            format!("{who}, eu sinto a fúria na sua lua roxa. Traga essa maldição inteira — vou transformá-la em silêncio."),
            format!("{who}, I can feel the fury in your purple moon. Bring that whole curse — I will turn it into silence."),
            format!("{who}, siento la furia en tu luna púrpura. Trae toda esa maldición — la convertiré en silencio."),
        ),
        "ryu" => t3(
            format!("{who}, você busca o verdadeiro combate? Então encare um inimigo que não cai com disciplina e boas intenções."),
            format!("{who}, you seek the true fight? Then face an enemy who does not fall to discipline and good intentions."),
            format!("{who}, ¿buscas el combate verdadero? Entonces enfrenta a un enemigo que no cae con disciplina y buenas intenciones."),
        ),
        "terry" | "terry_bogard" => t3(
            format!("{who}, o lobo das ruas chegou longe, mas este ringue não tem público para te salvar. Só queda."),
            format!("{who}, the wolf of the streets came far, but this ring has no crowd to save you. Only the fall."),
            format!("{who}, el lobo de las calles llegó lejos, pero este ring no tiene público que te salve. Solo la caída."),
        ),
        "mai" | "mai_shiranui" => t3(
            format!("{who}, suas chamas dançam bonito, mas beleza não segura um golpe meu. Vamos ver o que sobra depois do fogo."),
            format!("{who}, your flames dance beautifully, but beauty cannot block my strike. Let's see what remains after the fire."),
            format!("{who}, tus llamas bailan bonito, pero la belleza no detiene mi golpe. Veamos qué queda después del fuego."),
        ),
        "haohmaru" => t3(
            format!("{who}, essa lâmina já provou seu valor em muitos duelos. Hoje ela encontra um muro que não sangra fácil."),
            format!("{who}, that blade has proven itself in many duels. Today it meets a wall that does not bleed easily."),
            format!("{who}, esa espada ya demostró su valor en muchos duelos. Hoy encuentra un muro que no sangra fácil."),
        ),
        "athena" | "athena_asamiya" => t3(
            format!("{who}, luz de ídolo não cega quem nasceu na escuridão. Cante sua coragem — eu vou calar o palco."),
            format!("{who}, an idol's light cannot blind one born in darkness. Sing your courage — I will silence the stage."),
            format!("{who}, la luz de ídolo no ciega a quien nació en la oscuridad. Canta tu valor — silenciaré el escenario."),
        ),
        "leona" | "leona_heidern" => t3(
            format!("{who}, você luta para conter a fera dentro de si. Eu vou arrancá-la para fora e quebrar as duas."),
            format!("{who}, you fight to contain the beast within. I will drag it out and break you both."),
            format!("{who}, luchas para contener a la bestia en tu interior. La sacaré y los romperé a los dos."),
        ),
        _ => t3(
            format!("{who}, cada lutador que chegou aqui trouxe uma história. A sua termina aos meus pés, nesta arena."),
            format!("{who}, every fighter who reached this place brought a story. Yours ends at my feet, in this arena."),
            format!("{who}, cada luchador que llegó aquí trajo una historia. La tuya termina a mis pies, en esta arena."),
        ),
    };
    pg(2, line)
}

pub(crate) fn hero_reply(hero_id: &str, hero: &str) -> Page {
    let h = hero.trim();
    let line = match clean(hero_id) {
        "kungfu" | "kung_fu_man" | "kung-fu-man" | "kfm" => t3(
            format!("Kung fu de verdade se prova no golpe, não na fala. Vem, {h} não recua!"),
            format!("Real kung fu is proven in the strike, not in talk. Come on, {h} doesn't back down!"),
            format!("El kung fu de verdad se prueba en el golpe, no en la charla. ¡Vamos, {h} no retrocede!"),
        ),
        "kyo" | "kyo_kusanagi" => t3(
            format!("Se é fogo que você quer, {h} tem de sobra. Vou apagar sua arrogância agora!"),
            format!("If it's fire you want, {h} has plenty. I'll put out your arrogance now!"),
            format!("Si es fuego lo que quieres, {h} tiene de sobra. ¡Voy a apagar tu arrogancia ahora!"),
        ),
        "iori" | "iori_yagami" => t3(
            format!("Cale a boca. {h} só precisa de um instante para acabar com você."),
            format!("Shut up. {h} only needs one moment to end you."),
            format!("Cállate. {h} solo necesita un instante para acabar contigo."),
        ),
        "ryu" => t3(
            format!("Eu não luto por orgulho. {h} luta para ir além — e você é o próximo passo!"),
            format!("I don't fight for pride. {h} fights to go beyond — and you are the next step!"),
            format!("No lucho por orgullo. {h} lucha para ir más allá — ¡y tú eres el siguiente paso!"),
        ),
        "terry" | "terry_bogard" => t3(
            format!("Já derrubei figurões piores. {h} vai te mostrar o que é poder de verdade!"),
            format!("I've taken down worse big shots. {h} will show you what real power is!"),
            format!("Ya derribé tipos peores. ¡{h} te va a mostrar lo que es el poder de verdad!"),
        ),
        "mai" | "mai_shiranui" => t3(
            format!("Bonito é a vitória. {h} vai te ensinar isso do jeito mais quente!"),
            format!("Victory is what's beautiful. {h} will teach you that the hottest way!"),
            format!("Lo bonito es la victoria. ¡{h} te lo va a enseñar de la forma más ardiente!"),
        ),
        "haohmaru" => t3(
            format!("Então teste essa lâmina com seu corpo. {h} não veio aqui para brincar!"),
            format!("Then test this blade with your body. {h} didn't come here to play!"),
            format!("Entonces prueba esta espada con tu cuerpo. ¡{h} no vino aquí a jugar!"),
        ),
        "athena" | "athena_asamiya" => t3(
            format!("Eu não vou desistir! {h} vai brilhar até o último golpe!"),
            format!("I won't give up! {h} will shine until the last strike!"),
            format!("¡No me rendiré! ¡{h} brillará hasta el último golpe!"),
        ),
        "leona" | "leona_heidern" => t3(
            format!("Eu controlo minha força. E vou usar cada gota dela para derrubar você, {h}."),
            format!("I control my strength. And I'll use every drop of it to bring you down, {h}."),
            format!("Controlo mi fuerza. Y usaré cada gota para derribarte, {h}."),
        ),
        _ => t3(
            format!("Minha história não acaba aqui, {h}. Eu vim até o fim para vencer!"),
            format!("My story doesn't end here, {h}. I came all this way to win!"),
            format!("Mi historia no termina aquí, {h}. ¡Llegué hasta el final para ganar!"),
        ),
    };
    pg(1, line)
}

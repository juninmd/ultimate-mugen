use super::*;
use crate::boss::LocalText;

const fn l(pt: &'static str, en: &'static str, es: &'static str) -> LocalText {
    LocalText::new(pt, en, es)
}

pub(super) const STORIES: [ArcadeStory; 8] = [
    ArcadeStory {
        hero: "marlow",
        title: l("Corsários do Vento Salgado", "Corsairs of the Salt Wind", "Corsarios del Viento Salado"),
        nemesis: "valdric",
        rivals: &[
            enc("volta", "lighthouse_alexandria", l("Capitão, seus cálculos de maré estão desatualizados em três séculos.", "Captain, your tide calculations are three centuries out of date.", "Capitán, sus cálculos de marea están desactualizados tres siglos."), l("Então recalcule com o vento, meu caro! Aposto uma moeda de ouro na minha vitória!", "Then recalculate with the wind, my dear! I bet a gold coin on my victory!", "¡Entonces recalcula con el viento, querido! ¡Apuesto una moneda de oro a mi victoria!")),
            enc("kaname", "plains", l("O mar não tem dono, capitão. Assim como o inverno.", "The sea has no owner, captain. Just like winter.", "El mar no tiene dueño, capitán. Igual que el invierno."), l("Todo mar tem um capitão, guardião. E hoje o seu é o meu convés!", "Every sea has a captain, guardian. And today yours is my deck!", "Todo mar tiene un capitán, guardián. ¡Y hoy el tuyo es mi cubierta!")),
        ],
    },
    ArcadeStory {
        hero: "kaname",
        title: l("A Lâmina do Inverno Eterno", "The Blade of Eternal Winter", "La Hoja del Invierno Eterno"),
        nemesis: "byakuren",
        rivals: &[
            enc("shion", "spirit", l("O frio do santuário não gela a minha lâmina de meteorito, guardião.", "The sanctuary's cold does not freeze my meteorite blade, guardian.", "El frío del santuario no congela mi hoja de meteorito, guardián."), l("Então sinta o que é o verdadeiro inverno, exilado.", "Then feel what true winter is, exile.", "Entonces siente lo que es el verdadero invierno, exiliado.")),
            enc("byakuren", "spirit", l("Sua lâmina de gelo é admirável, Fuyutsuki... mas a primavera sempre vence.", "Your frost blade is admirable, Fuyutsuki... but spring always wins.", "Tu hoja de hielo es admirable, Fuyutsuki... pero la primavera siempre gana."), l("Que vença a estação que cortar mais fundo, Lorde Kuchiki.", "May the season that cuts deeper win, Lord Kuchiki.", "Que gane la estación que corte más profundo, Lord Kuchiki.")),
        ],
    },
    ArcadeStory {
        hero: "jin",
        title: l("Ventos do Vale Escondido", "Winds of the Hidden Valley", "Vientos del Valle Escondido"),
        nemesis: "suzume",
        rivals: &[
            enc("lian", "bamboo", l("O vento passa, Jin. Mas o bambu sabe onde ele vai parar.", "The wind passes, Jin. But the bamboo knows where it will stop.", "El viento pasa, Jin. Pero el bambú sabe dónde se detendrá."), l("Então segure meu tufão, Lian! Vamos ver quem dobra primeiro!", "Then hold my typhoon, Lian! Let's see who bends first!", "¡Entonces aguanta mi tifón, Lian! ¡Veamos quién se dobla primero!")),
            enc("suzume", "bamboo", l("Você corre rápido demais, shinobi. A sombra já está no seu destino.", "You run too fast, shinobi. The shadow is already at your destination.", "Corres demasiado rápido, shinobi. La sombra ya está en tu destino."), l("Então me espere no vento, Suzume. Eu chego girando!", "Then wait for me in the wind, Suzume. I arrive spinning!", "¡Entonces espérame en el viento, Suzume! ¡Llego girando!")),
        ],
    },
    ArcadeStory {
        hero: "daichi",
        title: l("O Lobo das Montanhas", "The Mountain Wolf", "El Lobo de las Montañas"),
        nemesis: "garan",
        rivals: &[
            enc("bruno", "plains", l("Haha! Você bate como um urso, Daichi. Vamos ver se aguenta o meu gancho!", "Haha! You hit like a bear, Daichi. Let's see if you take my hook!", "¡Jaja! Golpeas como un oso, Daichi. ¡Veamos si aguantas mi gancho!"), l("Aguento e devolvo, Bruno! A montanha não cai na primeira marretada!", "I take it and give it back, Bruno! The mountain doesn't fall on the first hammer blow!", "¡Lo aguanto y lo devuelvo, Bruno! ¡La montaña no cae al primer martillazo!")),
            enc("garan", "volcano", l("O seu instinto lupino é forte, mas o fogo devora a floresta inteira.", "Your lupine instinct is strong, but fire devours the whole forest.", "Tu instinto lupino es fuerte, pero el fuego devora todo el bosque."), l("Então eu serei a montanha que apaga o seu portão, Garan!", "Then I will be the mountain that puts out your gate, Garan!", "¡Entonces seré la montaña que apaga tu portal, Garan!")),
        ],
    },
    ArcadeStory {
        hero: "valdric",
        title: l("A Estrela Rubra", "The Red Star", "La Estrella Roja"),
        nemesis: "oboro",
        rivals: &[
            enc("sylene", "neon", l("Você busca conquistar o gelo, Valdric? Ele quebra impérios inteiros.", "Do you seek to conquer ice, Valdric? It breaks whole empires.", "¿Buscas conquistar el hielo, Valdric? Rompe imperios enteros."), l("Um império que não enfrenta o inverno não merece a minha coroa.", "An empire that does not face winter does not deserve my crown.", "Un imperio que no enfrenta el invierno no merece mi corona.")),
            enc("kaito", "neon", l("Sua coroa é pesada, príncipe. Meu vento pode levá-la embora.", "Your crown is heavy, prince. My wind can carry it away.", "Tu corona es pesada, príncipe. Mi viento puede llevársela."), l("Tente arrancá-la, andarilho. A estrela rubra não perdoa.", "Try to tear it off, wanderer. The red star does not forgive.", "Intenta arrancarla, caminante. La estrella roja no perdona.")),
        ],
    },
    ArcadeStory {
        hero: "haruki",
        title: l("A Biblioteca do Crepúsculo", "The Twilight Library", "La Biblioteca del Crepúsculo"),
        nemesis: "oboro",
        rivals: &[
            enc("akio", "spirit", l("Ei, estudioso! Vamos ver se os seus selos aguentam a minha luz estelar!", "Hey, scholar! Let's see if your seals handle my starlight!", "¡Oye, erudito! ¡Veamos si tus sellos aguantan mi luz estelar!"), l("Eu avisei... não quero te machucar, Akio.", "I warned you... I don't want to hurt you, Akio.", "Te avisé... no quiero lastimarte, Akio.")),
            enc("kaname", "spirit", l("Uma lâmina de tinta contra uma lâmina de gelo. A história registrará o vencedor.", "An ink blade against a frost blade. History will record the winner.", "Una hoja de tinta contra una hoja de hielo. La historia registrará al vencedor."), l("Que a minha tinta escreva um final diferente do que você espera, Kaname.", "May my ink write an ending different from the one you expect, Kaname.", "Que mi tinta escriba un final distinto del que esperas, Kaname.")),
        ],
    },
    ArcadeStory {
        hero: "byakuren",
        title: l("As Mil Pétalas", "A Thousand Petals", "Los Mil Pétalos"),
        nemesis: "oboro",
        rivals: &[
            enc("kaname", "spirit", l("Sua lâmina de gelo corta o meu santuário, Fuyutsuki. Mas a primavera sempre volta.", "Your frost blade cuts through my sanctuary, Fuyutsuki. But spring always returns.", "Tu hoja de hielo corta mi santuario, Fuyutsuki. Pero la primavera siempre vuelve."), l("Então que ela floresça sobre o seu inverno, Lorde Kuchiki.", "Then may it bloom over your winter, Lord Kuchiki.", "Entonces que florezca sobre tu invierno, Lord Kuchiki.")),
            enc("suzume", "bamboo", l("As pétalas caem em silêncio, Lorde Kuchiki. A minha sombra cai antes.", "The petals fall in silence, Lord Kuchiki. My shadow falls first.", "Los pétalos caen en silencio, Lord Kuchiki. Mi sombra cae antes."), l("Elegante. Mas eu controlo mil lâminas ao mesmo tempo, kunoichi.", "Elegant. But I control a thousand blades at once, kunoichi.", "Elegante. Pero controlo mil hojas a la vez, kunoichi.")),
        ],
    },
    ArcadeStory {
        hero: "oboro",
        title: l("O Eclipse Escarlate", "The Scarlet Eclipse", "El Eclipse Escarlata"),
        nemesis: "suzume",
        rivals: &[
            enc("kaito", "volcano", l("O seu eclipse não assusta quem já viu a tempestade passar, Oboro.", "Your eclipse does not scare someone who has already seen the storm pass, Oboro.", "Tu eclipse no asusta a quien ya vio pasar la tormenta, Oboro."), l("Adorável. Mostre-me o futuro que você acha que escreveu.", "Adorable. Show me the future you think you wrote.", "Adorable. Muéstrame el futuro que crees haber escrito.")),
            enc("suzume", "spirit", l("Ilusões não enganam quem ataca entre dois batimentos do coração.", "Illusions do not fool someone who strikes between two heartbeats.", "Las ilusiones no engañan a quien golpea entre dos latidos del corazón."), l("Então talvez você finalmente me faça sorrir, pequena flor.", "Then perhaps you will finally make me smile, little flower.", "Entonces quizás por fin me hagas sonreír, pequeña flor.")),
        ],
    },
];

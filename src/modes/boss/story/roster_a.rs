use super::*;
use crate::boss::LocalText;

const fn l(pt: &'static str, en: &'static str, es: &'static str) -> LocalText {
    LocalText::new(pt, en, es)
}

pub(super) const STORIES: [ArcadeStory; 9] = [
    ArcadeStory {
        hero: "kaito",
        title: l("A Estrada da Tempestade", "The Storm Road", "El Camino de la Tormenta"),
        nemesis: "oboro",
        rivals: &[
            enc("akio", "dojo", l("O vento contra o trovão! Vamos ver qual chega primeiro, Kaito!", "Wind against thunder! Let's see which arrives first, Kaito!", "¡Viento contra trueno! ¡Veamos cuál llega primero, Kaito!"), l("Meu punho é o próprio olho da tempestade. Vem, Akio!", "My fist is the eye of the storm itself. Come on, Akio!", "Mi puño es el ojo de la tormenta. ¡Ven, Akio!")),
            enc("shion", "bamboo", l("A lua observa o seu caminho, andarilho. Eu já vi o seu fim.", "The moon watches your path, wanderer. I have already seen your end.", "La luna observa tu camino, caminante. Ya vi tu final."), l("Sua lâmina é pesada, Shion. O vento não carrega peso nenhum.", "Your blade is heavy, Shion. The wind carries no weight at all.", "Tu hoja es pesada, Shion. El viento no carga peso alguno.")),
        ],
    },
    ArcadeStory {
        hero: "shion",
        title: l("Réquiem da Lua Pálida", "Requiem of the Pale Moon", "Réquiem de la Luna Pálida"),
        nemesis: "kaname",
        rivals: &[
            enc("kaname", "spirit", l("Um exilado com uma espada de meteorito... mostre se o aço sustenta o seu nome.", "An exile with a meteorite blade... prove your steel is worthy of your name.", "Un exiliado con una espada de meteorito... demuestra si tu acero sostiene tu nombre."), l("O peso desta lâmina é a única prova de que estou vivo. Não duvide.", "The weight of this blade is the only proof I am alive. Do not doubt it.", "El peso de esta hoja es la única prueba de que sigo vivo. No lo dudes.")),
            enc("kaito", "bamboo", l("A noite é longa, mas a minha tempestade chega antes do amanhecer.", "The night is long, but my storm arrives before dawn.", "La noche es larga, pero mi tormenta llega antes del amanecer."), l("Então prove. Sem pressa, eu sempre encontro a brecha.", "Then prove it. There is no rush; I always find the opening.", "Entonces demuéstralo. Sin prisa, siempre encuentro la brecha.")),
        ],
    },
    ArcadeStory {
        hero: "akio",
        title: l("A Queda Estelar", "The Starlight Drop", "La Caída Estelar"),
        nemesis: "oboro",
        rivals: &[
            enc("kaito", "dojo", l("Você nunca para de sorrir, Akio. Vamos ver até onde vai essa luz.", "You never stop smiling, Akio. Let's see how far that light goes.", "Nunca dejas de sonreír, Akio. Veamos hasta dónde llega esa luz."), l("Até o onde a minha luz estelar puder brilhar! Vai ser divertido!", "As far as my starlight can shine! This is going to be fun!", "¡Hasta donde mi luz estelar pueda brillar! ¡Será divertido!")),
            enc("haruki", "spirit", l("Por favor... você não precisa ir tão longe.", "Please... you don't have to go this far.", "Por favor... no tienes que ir tan lejos."), l("Sem medo, Haruki! Um verdadeiro prodígio encara até o próprio céu!", "No fear, Haruki! A true prodigy faces even the sky itself!", "¡Sin miedo, Haruki! ¡Un verdadero prodigio enfrenta hasta el cielo mismo!")),
        ],
    },
    ArcadeStory {
        hero: "suzume",
        title: l("O Lótus Carmesim", "The Crimson Lotus", "El Loto Carmesí"),
        nemesis: "oboro",
        rivals: &[
            enc("oboro", "spirit", l("A última flor de um clã que eu apaguei. Que doce persistência.", "The last flower of a clan I erased. What sweet persistence.", "La última flor de un clan que borré. Qué dulce persistencia."), l("Vingança é só outra ilusão, Oboro. Eu a transformei em arte.", "Revenge is just another illusion, Oboro. I turned it into art.", "La venganza es solo otra ilusión, Oboro. La convertí en arte.")),
            enc("shion", "bamboo", l("Duas sombras no mesmo bambuzal... só uma sai antes da lua nascer.", "Two shadows in the same bamboo grove... only one leaves before the moon rises.", "Dos sombras en el mismo bambusal... solo una sale antes de que salga la luna."), l("A minha sombra é mais rápida que a sua lâmina, exilado.", "My shadow is faster than your blade, exile.", "Mi sombra es más rápida que tu hoja, exiliado.")),
        ],
    },
    ArcadeStory {
        hero: "bruno",
        title: l("O Ringue de Ferro", "The Iron Ring", "El Ring de Hierro"),
        nemesis: "garan",
        rivals: &[
            enc("daichi", "brazil", l("Você luta como uma montanha, Bruno. Mas eu vim das montanhas!", "You fight like a mountain, Bruno. But I came from the mountains!", "Luchas como una montaña, Bruno. ¡Pero yo vengo de las montañas!"), l("Então hoje a montanha encara o ringue! Mostre o que o seu pico tem!", "Then today the mountain faces the ring! Show me what your peak has!", "¡Entonces hoy la montaña enfrenta el ring! ¡Muéstrame qué tiene tu cima!")),
            enc("garan", "volcano", l("O aço esquenta rápido em minhas mãos, humano. Vai suportar?", "Steel heats quickly in my hands, human. Will it hold?", "El acero se calienta rápido en mis manos, humano. ¿Aguantará?"), l("Aguenta sim, figurão! Peso-pesado não quebra, amassa!", "It holds all right, big shot! A heavyweight doesn't break, he dents!", "¡Claro que aguanta, grandulón! ¡Un peso pesado no se rompe, se abolla!")),
        ],
    },
    ArcadeStory {
        hero: "sylene",
        title: l("A Coroa Glacial", "The Glacial Crown", "La Corona Glacial"),
        nemesis: "valdric",
        rivals: &[
            enc("kaname", "plains", l("Seu inverno é vasto, Sylene, mas o meu aço é mais afiado que o gelo.", "Your winter is vast, Sylene, but my steel is sharper than ice.", "Tu invierno es vasto, Sylene, pero mi acero es más afilado que el hielo."), l("Então aqueça seu aço, guardião. O frio cobra caro por cada fio.", "Then warm your steel, guardian. The cold charges dearly for every edge.", "Entonces calienta tu acero, guardián. El frío cobra caro por cada filo.")),
            enc("valdric", "neon", l("Uma princesa sem reino. Que pena.", "A princess without a kingdom. What a pity.", "Una princesa sin reino. Qué lástima."), l("Meu reino está congelado dentro de mim, Valdric. E ele não se curva.", "My kingdom is frozen inside me, Valdric. And it does not bow.", "Mi reino está congelado dentro de mí, Valdric. Y no se inclina.")),
        ],
    },
    ArcadeStory {
        hero: "volta",
        title: l("Protocolo Neon", "Neon Protocol", "Protocolo Neón"),
        nemesis: "marlow",
        rivals: &[
            enc("marlow", "lighthouse_alexandria", l("Um androide tentando ser humano? Que história adorável para os meus anais.", "An android trying to be human? What a lovely story for my logs.", "¿Un androide intentando ser humano? Qué historia adorable para mis anales."), l("Meus anais são melhores que os seus, capitão. Zero erros de cálculo!", "My logs are better than yours, captain. Zero calculation errors!", "¡Mis anales son mejores que los tuyos, capitán! ¡Cero errores de cálculo!")),
            enc("haruki", "spirit", l("Você sente dor, Volta? Ou só calcula o próximo movimento?", "Do you feel pain, Volta? Or do you only calculate the next move?", "¿Sientes dolor, Volta? ¿O solo calculas el siguiente movimiento?"), l("Sinto curiosidade, Haruki. E agora revejo o seu próximo golpe.", "I feel curiosity, Haruki. And right now I predict your next strike.", "Siento curiosidad, Haruki. Y ahora predigo tu próximo golpe.")),
        ],
    },
    ArcadeStory {
        hero: "lian",
        title: l("A Lanterna de Jade", "The Jade Lantern", "La Linterna de Jade"),
        nemesis: "suzume",
        rivals: &[
            enc("suzume", "bamboo", l("Seu equilíbrio é bonito, Lian. Vamos ver se resiste a um golpe pelas costas.", "Your balance is beautiful, Lian. Let's see if it survives a strike from behind.", "Tu equilibrio es hermoso, Lian. Veamos si resiste un golpe por la espalda."), l("O bambu se dobra ao vento, Suzume. Sua sombra não me pega desprevenida.", "Bamboo bends with the wind, Suzume. Your shadow will not catch me off guard.", "El bambú se dobla con el viento, Suzume. Tu sombra no me tomará desprevenida.")),
            enc("bruno", "brazil", l("Sua escola de kung fu aguenta um cruzado de peso-pesado, mestre?", "Does your kung fu school survive a heavyweight hook, master?", "¿Tu escuela de kung fu aguanta un gancho de peso pesado, maestra?"), l("Força sem centro é só queda barulhenta. Venha sentir o jade.", "Strength without center is just a loud fall. Come feel the jade.", "Fuerza sin centro es solo una caída ruidosa. Ven a sentir el jade.")),
        ],
    },
    ArcadeStory {
        hero: "garan",
        title: l("O Portão de Cinzas", "The Gate of Ashes", "El Portal de Cenizas"),
        nemesis: "oboro",
        rivals: &[
            enc("kaito", "volcano", l("O seu portão não me assusta, oni. Meu punho já abriu céus inteiros!", "Your gate doesn't scare me, oni. My fist has torn entire skies open!", "¡Tu portal no me asusta, oni! ¡Mi puño ya abrió cielos enteros!"), l("Então feche essa boca e abra o portão, Garan! Eu entro pela força!", "Then shut that mouth and open the gate, Garan! I am coming through by force!", "¡Entonces cierra esa boca y abre el portal, Garan! ¡Entro por la fuerza!")),
            enc("shion", "volcano", l("A lua negra não ilumina o seu portão, Garan. Só o meu corte.", "The black moon does not light your gate, Garan. Only my cut does.", "La luna negra no ilumina tu portal, Garan. Solo mi corte."), l("Então corte mais fundo, exilado! O fogo adora um desafio!", "Then cut deeper, exile! Fire loves a challenge!", "¡Entonces corta más profundo, exiliado! ¡El fuego adora un desafío!")),
        ],
    },
];

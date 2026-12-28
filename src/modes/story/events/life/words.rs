use super::Trouble;
use crate::i18n::tr3;

pub fn label(trouble: Trouble) -> &'static str {
    match trouble {
        Trouble::Vendor => tr3(
            "OLHA O AMBULANTE!",
            "STREET VENDOR!",
            "¡VENDEDOR AMBULANTE!",
        ),
        Trouble::Bikers => tr3("BOLOLÔ!", "BIKE RUCKUS!", "¡RUIDO DE MOTOS!"),
        Trouble::Chase => tr3("PEGA LADRÃO!", "STOP, THIEF!", "¡AL LADRÓN!"),
        Trouble::Dog => tr3("CACHORRO SOLTO", "DOG ON THE LOOSE", "PERRO SUELTO"),
        Trouble::Cat => tr3("GATO LADRÃO", "CAT BURGLAR", "GATO LADRÓN"),
        Trouble::Monkey => tr3("MACACO ESPERTO", "SLY MONKEY", "MONO ASTUTO"),
        Trouble::Birds => tr3("ATAQUE AÉREO", "AIR RAID", "ATAQUE AÉREO"),
        Trouble::Cattle => tr3("BOIADA NA RUA!", "CATTLE CROSSING!", "¡GANADO SUELTO!"),
        Trouble::Boar => tr3("JAVALI BRAVO", "ANGRY BOAR", "JABALÍ FURIOSO"),
        Trouble::Rats => tr3("RATARIA", "RAT RUSH", "RATAS A LA FUGA"),
        Trouble::Drone => tr3("ENTREGA EXPRESSA", "EXPRESS DELIVERY", "ENTREGA EXPRESS"),
        Trouble::Rain => tr3("PÉ D'ÁGUA", "CLOUDBURST", "AGUACERO"),
        Trouble::Heat => tr3("CALOR DE 40 GRAUS", "SCORCHING HEAT", "CALOR DE 40 GRADOS"),
        Trouble::Wind => tr3("VENTANIA", "GALE", "VENDAVAL"),
        Trouble::Quake => tr3("TERREMOTO", "EARTHQUAKE", "TERREMOTO"),
    }
}

pub fn tip(trouble: Trouble) -> &'static str {
    match trouble {
        Trouble::Vendor => tr3(
            "Ele para e deixa um lanche. Só não acerte o carrinho dele.",
            "He stops and leaves you a snack. Just do not hit his cart.",
            "Se detiene y te deja algo. Pero no golpees su carrito.",
        ),
        Trouble::Bikers => tr3(
            "Saia da faixa ou derrube o piloto com um golpe.",
            "Leave their lane, or knock a rider down with one hit.",
            "Sal del carril o derriba al piloto de un golpe.",
        ),
        Trouble::Chase => tr3(
            "Derrube o ladrão e fique com o saco. A viatura vem logo atrás!",
            "Drop the thief and keep the loot. The patrol car is right behind!",
            "Derriba al ladrón y quédate el botín. ¡La patrulla viene detrás!",
        ),
        Trouble::Dog => tr3(
            "O vira-lata pega a comida do chão e derruba quem estiver na frente.",
            "The stray grabs food off the floor and trips whoever is in its way.",
            "El perro roba comida del suelo y tumba a quien esté delante.",
        ),
        Trouble::Cat => tr3(
            "O gato leva a comida do chão. Pegue antes dele!",
            "The cat takes food off the floor. Get it first!",
            "El gato se lleva la comida del suelo. ¡Tómala antes!",
        ),
        Trouble::Monkey => tr3(
            "O macaco rouba a comida do chão. Um golpe e ele devolve.",
            "The monkey steals food off the floor. One hit and it gives it back.",
            "El mono roba la comida del suelo. Un golpe y la devuelve.",
        ),
        Trouble::Birds => tr3(
            "Cocô de passarinho dá sorte: enche sua energia. Eles ficam com nojo.",
            "Bird droppings bring luck: they fill your energy. Foes just freeze.",
            "Que te cague un pájaro da suerte: llena tu energía. A ellos les da asco.",
        ),
        Trouble::Cattle => tr3(
            "Vaca e boi passam devagar. O touro, não!",
            "The cow and the ox walk by. The bull does not!",
            "La vaca y el buey pasan despacio. ¡El toro no!",
        ),
        Trouble::Boar => tr3(
            "Mude de faixa. Dois golpes derrubam o javali.",
            "Change lanes. Two hits take the boar down.",
            "Cambia de carril. Dos golpes derriban al jabalí.",
        ),
        Trouble::Rats => tr3(
            "Os ratos passam no meio dos pés. Pule ou saia da frente.",
            "Rats run between your feet. Jump or step aside.",
            "Las ratas pasan entre los pies. Salta o apártate.",
        ),
        Trouble::Drone => tr3(
            "Acerte o drone e a entrega é sua.",
            "Hit the drone and the delivery is yours.",
            "Golpea el dron y la entrega es tuya.",
        ),
        Trouble::Rain => tr3(
            "O chão encheu de poças. Quem corre nelas escorrega.",
            "Puddles all over. Whoever runs through them slides.",
            "El suelo se llenó de charcos. Quien corre en ellos resbala.",
        ),
        Trouble::Heat => tr3(
            "O sol seca a energia de todos. Beba a água de coco!",
            "The sun dries up everyone's energy. Drink the coconut water!",
            "El sol seca la energía de todos. ¡Bebe el agua de coco!",
        ),
        Trouble::Wind => tr3(
            "A rajada empurra todo mundo. Agache para firmar o pé.",
            "The gusts push everyone. Crouch to hold your ground.",
            "Las ráfagas empujan a todos. Agáchate para resistir.",
        ),
        Trouble::Quake => tr3(
            "Pule na hora do tremor para não cair.",
            "Jump right as the ground shakes so you do not fall.",
            "Salta cuando tiemble el suelo para no caer.",
        ),
    }
}

pub fn forecast(trouble: Trouble) -> &'static str {
    match trouble {
        Trouble::Vendor => tr3(
            "Hum, sinto cheiro de comida...",
            "Mmm, I smell food...",
            "Mmm, huele a comida...",
        ),
        Trouble::Bikers => tr3(
            "Escuta o ronco. Lá vem moto!",
            "Hear that roar? Bikes!",
            "¿Oyes el rugido? ¡Motos!",
        ),
        Trouble::Chase => tr3(
            "Sirene! Alguém aprontou...",
            "A siren! Someone is in trouble...",
            "¡Sirena! Alguien hizo algo...",
        ),
        Trouble::Dog | Trouble::Cat => tr3(
            "Esconde o lanche, amigo.",
            "Hide your snack, friend.",
            "Esconde la comida, amigo.",
        ),
        Trouble::Birds => tr3(
            "Os pombos estão nervosos hoje.",
            "The pigeons are restless today.",
            "Las palomas andan nerviosas.",
        ),
        Trouble::Cattle => tr3(
            "Soltaram a boiada de novo!",
            "They let the cattle out again!",
            "¡Soltaron el ganado otra vez!",
        ),
        Trouble::Rats => tr3(
            "O bueiro está se mexendo...",
            "The drain is moving...",
            "La alcantarilla se mueve...",
        ),
        Trouble::Rain => tr3(
            "Meu joelho avisa: vem chuva.",
            "My knee says rain is coming.",
            "Mi rodilla avisa: viene lluvia.",
        ),
        Trouble::Heat => tr3(
            "Que sol! Bebe água, viu?",
            "What a sun! Drink some water.",
            "¡Qué sol! Bebe agua.",
        ),
        _ => tr3(
            "Fica esperto, campeão.",
            "Stay sharp, champ.",
            "Mantente alerta, campeón.",
        ),
    }
}

pub fn shares() -> &'static str {
    tr3(
        "Toma meu café. Aqui a gente divide.",
        "Take my coffee. We share around here.",
        "Toma mi café. Aquí compartimos.",
    )
}

pub fn pitch(vendor: &str) -> &'static str {
    match vendor {
        "popcorn_cart" => tr3(
            "Olha a PIPOCA! Tá quentinha!",
            "POPCORN! Hot and fresh!",
            "¡PALOMITAS! ¡Calentitas!",
        ),
        _ => tr3(
            "Olha o LÁMEN! Café por conta!",
            "RAMEN here! Coffee on me!",
            "¡RAMEN! ¡El café va por mí!",
        ),
    }
}

pub fn caught(monkey: bool) -> &'static str {
    if monkey {
        tr3("Hihihi! É MEU!", "Heehee! MINE!", "¡Jijiji! ¡ES MÍO!")
    } else {
        tr3("Nhac!", "Chomp!", "¡Ñam!")
    }
}

pub fn complaint(name: &str, downed: bool) -> Option<&'static str> {
    Some(match (name, downed) {
        ("popcorn_cart" | "noodle_cart", false) => {
            tr3("Ei! MEU CARRINHO!", "Hey! MY CART!", "¡Eh! ¡MI CARRITO!")
        }
        ("popcorn_cart" | "noodle_cart", true) => tr3(
            "Meu ganha-pão, moço!",
            "That was my living!",
            "¡De eso vivo yo!",
        ),
        ("thief", _) => tr3(
            "Tá bom, TÁ BOM! Devolvo!",
            "Fine, FINE! Take it!",
            "¡Vale, VALE! ¡Lo devuelvo!",
        ),
        ("biker" | "wheelie", _) => tr3("Minha MOTO!", "My BIKE!", "¡Mi MOTO!"),
        ("monkey", _) => tr3("Uh! Uh! UÁ!", "Ooh! Ooh! AAH!", "¡Uh! ¡Uh! ¡UAH!"),
        _ => return None,
    })
}

pub fn cry(name: &str) -> Option<&'static str> {
    Some(match name {
        "biker" => "BRAAAP!",
        "wheelie" => tr3("BOLOLÔ!", "VROOOM!", "¡BRUUUM!"),
        "patrol" => tr3("UIU-UIU!", "WEE-WOO!", "¡NIINO!"),
        "thief" => tr3("PERDI!", "GOTTA GO!", "¡ME VOY!"),
        "dog" => tr3("AU AU!", "WOOF!", "¡GUAU!"),
        "cat" => tr3("MIAU!", "MEOW!", "¡MIAU!"),
        "cow" | "ox" => tr3("MUUU!", "MOOO!", "¡MUUU!"),
        "bull" => tr3("BUFFF!", "SNORT!", "¡BUFFF!"),
        "boar" => tr3("RONC!", "OINK!", "¡OINC!"),
        "rat" => tr3("SQUIC!", "SQUEAK!", "¡IIIK!"),
        "pigeon" => tr3("PRUUU!", "COOO!", "¡CUCÚ!"),
        "crow" | "vulture" => tr3("CRÁ!", "CAW!", "¡CRA!"),
        "drone" => "BZZZ!",
        _ => return None,
    })
}

pub fn jump() -> &'static str {
    tr3("PULE!", "JUMP!", "¡SALTA!")
}

pub fn lucky() -> &'static str {
    tr3("SORTE!", "LUCKY!", "¡SUERTE!")
}

pub fn disgusted() -> &'static str {
    tr3("ECA!", "EWW!", "¡PUAJ!")
}

pub const SOUNDS: [&str; 10] = [
    "moto", "siren", "bark", "meow", "monkey", "moo", "squeak", "coo", "caw", "drone",
];

pub fn sound(name: &str) -> Option<&'static str> {
    SOUNDS.into_iter().find(|sound| *sound == name)
}

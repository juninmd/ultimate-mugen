use super::Kind;
use crate::i18n::tr3;

pub fn label(kind: Kind) -> &'static str {
    match kind {
        Kind::Traffic => tr3("PISTA ABERTA", "OPEN ROAD", "PISTA ABIERTA"),
        Kind::Barrage => tr3("CHUVA DE PERIGO", "DANGER RAIN", "LLUVIA DE PELIGRO"),
        Kind::Ambush => tr3("EMBOSCADA", "AMBUSH", "EMBOSCADA"),
        Kind::Blackout => tr3("APAGÃO", "BLACKOUT", "APAGÓN"),
        Kind::Bomb => tr3("BOMBA-RELÓGIO", "TIME BOMB", "BOMBA DE TIEMPO"),
        Kind::Reinforce => tr3("REFORÇOS", "REINFORCEMENTS", "REFUERZOS"),
        Kind::Drums => tr3("BARRIS DE PÓLVORA", "POWDER DRUMS", "BARRILES DE PÓLVORA"),
        Kind::Captive => tr3("ALIADO PRESO", "CAPTIVE ALLY", "ALIADO PRESO"),
        Kind::Rival => tr3("RIVAL À ESPREITA", "LURKING RIVAL", "RIVAL AL ACECHO"),
    }
}

pub fn tip(kind: Kind, guest: &str) -> String {
    let text = match kind {
        Kind::Traffic => tr3(
            "Mude de faixa para não ser atropelado. Eles também podem ser.",
            "Change lanes so nothing runs you over. It can run them over too.",
            "Cambia de carril para que no te atropellen. A ellos también pueden.",
        ),
        Kind::Barrage => tr3(
            "Saia de cima da marca no chão antes que caia.",
            "Leave the mark on the floor before it falls.",
            "Sal de la marca del suelo antes de que caiga.",
        ),
        Kind::Ambush => tr3(
            "Tem mais gente nos telhados. Cuide das costas.",
            "More of them on the rooftops. Watch your back.",
            "Hay más en los tejados. Cuida tu espalda.",
        ),
        Kind::Blackout => tr3(
            "Você só enxerga o que está perto.",
            "You only see what is close to you.",
            "Solo ves lo que está cerca.",
        ),
        Kind::Bomb => tr3(
            "Bata na bomba até desarmar, antes do pavio acabar.",
            "Hit the bomb until it is defused, before the fuse ends.",
            "Golpea la bomba hasta desarmarla, antes de que acabe la mecha.",
        ),
        Kind::Reinforce => tr3(
            "Eles chamaram ajuda. Acabe rápido com os primeiros.",
            "They called for help. Finish the first ones fast.",
            "Pidieron ayuda. Acaba rápido con los primeros.",
        ),
        Kind::Drums => tr3(
            "Um golpe explode o barril. Faça isso perto deles.",
            "One hit blows a drum up. Do it next to them.",
            "Un golpe hace explotar el barril. Hazlo cerca de ellos.",
        ),
        Kind::Captive => tr3(
            "Quebre a jaula: {} luta ao seu lado.",
            "Break the cage: {} fights by your side.",
            "Rompe la jaula: {} lucha a tu lado.",
        ),
        Kind::Rival => tr3(
            "{} veio tirar satisfação. Vença e ganhe um prêmio.",
            "{} came to settle a score. Win and earn a prize.",
            "{} vino a ajustar cuentas. Vence y gana un premio.",
        ),
    };
    text.replace("{}", guest)
}

pub fn defused() -> &'static str {
    tr3("Bomba desarmada!", "Bomb defused!", "¡Bomba desarmada!")
}

pub fn exploded() -> &'static str {
    tr3(
        "A bomba explodiu!",
        "The bomb went off!",
        "¡La bomba explotó!",
    )
}

pub fn helped(guest: &str) -> String {
    tr3(
        "{} entrou na luta!",
        "{} joined the fight!",
        "¡{} entró en la pelea!",
    )
    .replace("{}", guest)
}

pub fn arrived(guest: &str) -> String {
    tr3("{} chegou!", "{} is here!", "¡{} llegó!").replace("{}", guest)
}

pub fn fled(guest: &str) -> String {
    tr3(
        "{} fugiu e deixou um prêmio!",
        "{} ran and left a prize!",
        "¡{} huyó y dejó un premio!",
    )
    .replace("{}", guest)
}

pub fn backup() -> &'static str {
    tr3("Chegou reforço!", "Backup is here!", "¡Llegaron refuerzos!")
}

pub fn dropped_in() -> &'static str {
    tr3(
        "Caíram do telhado!",
        "They dropped from the roof!",
        "¡Cayeron del tejado!",
    )
}

pub fn arena_wakes() -> &'static str {
    tr3(
        "O chefe perdeu a paciência. Olhe para o chão!",
        "The boss lost patience. Watch the floor!",
        "El jefe perdió la paciencia. ¡Mira el suelo!",
    )
}

pub fn choose_road() -> &'static str {
    tr3("ESCOLHA O CAMINHO", "CHOOSE YOUR ROAD", "ELIGE EL CAMINO")
}

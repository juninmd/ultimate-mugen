use crate::i18n::{fighter_lines, tr3};
use ume_engine::fighter::Fighter;
use ume_engine::matchs::{Match, Rite};

const FIRST_CHALLENGE_FORM: u8 = 2;
const CLIMAX_FORM: u8 = 3;
const STORM: [f32; 3] = [0.31, 0.89, 0.82];
const CROWN: [f32; 3] = [1.0, 0.70, 0.26];
const ABYSS: [f32; 3] = [0.24, 0.94, 0.72];
const MAGMA: [f32; 3] = [1.0, 0.45, 0.12];
const FROST: [f32; 3] = [0.55, 0.90, 1.0];
const LUNAR: [f32; 3] = [0.72, 0.60, 1.0];
const DAWN: [f32; 3] = [1.0, 0.62, 0.74];
const DUSK: [f32; 3] = [1.0, 0.72, 0.30];
const IRON: [f32; 3] = [1.0, 0.34, 0.32];
const SPRING: [f32; 3] = [1.0, 0.62, 0.82];

pub(super) fn title(form: u8) -> (&'static str, [f32; 3]) {
    if form >= CLIMAX_FORM {
        return (
            tr3("CLÍMAX SUPREMO", "SUPREME CLIMAX", "CLÍMAX SUPREMO"),
            [0.15, 0.92, 1.0],
        );
    }
    if form >= FIRST_CHALLENGE_FORM {
        return (
            tr3("DESAFIO FINAL", "FINAL CHALLENGE", "DESAFÍO FINAL"),
            [1.0, 0.78, 0.22],
        );
    }
    (
        tr3("CHEFE FINAL", "FINAL BOSS", "JEFE FINAL"),
        [1.0, 0.15, 0.3],
    )
}

fn trial(rite: Rite) -> (&'static str, String, [f32; 3]) {
    let (place, rule, color) = match rite {
        Rite::Tempest => (
            tr3("OLHO DA TORMENTA", "EYE OF THE STORM", "OJO DE LA TORMENTA"),
            tr3(
                "IMUNE A MAGIA E HABILIDADES · SÓ GOLPES FÍSICOS FEREM",
                "IMMUNE TO MAGIC AND SKILLS · ONLY PHYSICAL BLOWS HURT",
                "INMUNE A MAGIA Y HABILIDADES · SOLO HIEREN LOS GOLPES FÍSICOS",
            ),
            STORM,
        ),
        Rite::Caldera => (
            tr3(
                "CORAÇÃO DO VULCÃO",
                "HEART OF THE VOLCANO",
                "CORAZÓN DEL VOLCÁN",
            ),
            tr3(
                "NADA FERE A ARMADURA · ATRAIA-O PARA CIMA DE UM GÊISER",
                "NOTHING HURTS THE ARMOR · LURE HIM ONTO A GEYSER",
                "NADA HIERE LA ARMADURA · ATRÁELO HACIA UN GÉISER",
            ),
            MAGMA,
        ),
        Rite::Deck => (
            tr3("NAVIO DO KRAKEN", "SHIP OF THE KRAKEN", "BARCO DEL KRAKEN"),
            tr3(
                "NADA FERE O CAPITÃO · ATAQUE AO LADO DE UM CANHÃO PARA DISPARAR",
                "NOTHING HURTS THE CAPTAIN · STRIKE BESIDE A CANNON TO FIRE IT",
                "NADA HIERE AL CAPITÁN · ATACA JUNTO A UN CAÑÓN PARA DISPARARLO",
            ),
            ABYSS,
        ),
        Rite::Throne => (
            tr3("TRONO EM QUEDA", "FALLING THRONE", "TRONO EN CAÍDA"),
            tr3(
                "O ESCUDO SÓ CAI COM OS TRÊS PILARES · ATAQUE AO LADO DELES",
                "THE SHIELD DROPS WITH THE THREE PILLARS · STRIKE BESIDE THEM",
                "EL ESCUDO CAE CON LOS TRES PILARES · ATACA JUNTO A ELLOS",
            ),
            CROWN,
        ),
        Rite::Whiteout => (
            tr3("NEVASCA ETERNA", "ENDLESS WHITEOUT", "VENTISCA ETERNA"),
            tr3(
                "AQUEÇA-SE NA FOGUEIRA E GOLPEIE EM CHAMAS · PARADO VOCÊ CONGELA",
                "WARM UP AT A BONFIRE AND STRIKE ABLAZE · STAND STILL AND YOU FREEZE",
                "CALIÉNTATE EN LA HOGUERA Y GOLPEA EN LLAMAS · QUIETO TE CONGELAS",
            ),
            FROST,
        ),
        Rite::Moonless => (
            tr3("SANTUÁRIO SEM LUA", "MOONLESS SHRINE", "SANTUARIO SIN LUNA"),
            tr3(
                "ATAQUE QUANDO O LUAR O REVELAR · GOLPEIE O ESPELHO ILUMINADO",
                "STRIKE WHEN MOONLIGHT REVEALS HIM · HIT A LIT MIRROR",
                "ATACA CUANDO LA LUNA LO REVELE · GOLPEA EL ESPEJO ILUMINADO",
            ),
            LUNAR,
        ),
        Rite::Mirage => (
            tr3(
                "JARDIM DOS ESPELHOS",
                "GARDEN OF MIRRORS",
                "JARDÍN DE LOS ESPEJOS",
            ),
            tr3(
                "SÓ A VERDADEIRA TEM REFLEXO NA ÁGUA · A LANTERNA REVELA",
                "ONLY THE TRUE ONE IS REFLECTED IN THE WATER · A LANTERN REVEALS HER",
                "SOLO LA VERDADERA SE REFLEJA EN EL AGUA · LA LINTERNA LA REVELA",
            ),
            DAWN,
        ),
        Rite::Toll => (
            tr3(
                "CAMPO DO ÚLTIMO SINO",
                "FIELD OF THE LAST BELL",
                "CAMPO DE LA ÚLTIMA CAMPANA",
            ),
            tr3(
                "GOLPEIE O SINO · DEFENDA SÓ QUANDO O CÍRCULO SE FECHAR",
                "STRIKE THE BELL · GUARD ONLY WHEN THE CIRCLE CLOSES",
                "GOLPEA LA CAMPANA · DEFIENDE SOLO CUANDO SE CIERRE EL CÍRCULO",
            ),
            DUSK,
        ),
        Rite::Court => (
            tr3("CORTE DE FERRO", "IRON COURT", "CORTE DE HIERRO"),
            tr3(
                "ELE SÓ ASSISTE · DERRUBE TODA A GUARDA PARA TIRÁ-LO DO TRONO",
                "HE ONLY WATCHES · BRING DOWN THE WHOLE GUARD TO MAKE HIM RISE",
                "ÉL SOLO OBSERVA · DERRIBA A TODA LA GUARDIA PARA LEVANTARLO",
            ),
            IRON,
        ),
        Rite::Bloom => (
            tr3(
                "O OLHO DAS MIL PÉTALAS",
                "THE EYE OF A THOUSAND PETALS",
                "EL OJO DE LOS MIL PÉTALOS",
            ),
            tr3(
                "GOLPEIE AS CEREJEIRAS PARA TRAZER O OLHO · LUTE DENTRO DELE",
                "STRIKE THE CHERRY TREES TO BRING THE EYE · FIGHT INSIDE IT",
                "GOLPEA LOS CEREZOS PARA TRAER EL OJO · LUCHA DENTRO DE ÉL",
            ),
            SPRING,
        ),
    };
    (place, rule.into(), color)
}

pub(super) fn opening(m: &Match, boss: &Fighter) -> (&'static str, String, [f32; 3]) {
    if let Some(ordeal) = m.ordeal.as_ref() {
        return trial(ordeal.rite);
    }
    let (title, color) = title(boss.form);
    (title, name_line(boss), color)
}

pub(super) fn name_line(boss: &Fighter) -> String {
    let name = boss.def.display_name.to_uppercase();
    let form = fighter_lines::shown(boss.active_form_name()).to_uppercase();
    if boss.form < FIRST_CHALLENGE_FORM || form.is_empty() {
        return name;
    }
    format!("{name} · {form}")
}

pub(super) fn form_line(boss: &Fighter) -> String {
    let rank = if boss.form >= CLIMAX_FORM {
        tr3("FORMA SUPREMA DE", "SUPREME FORM OF", "FORMA SUPREMA DE")
    } else {
        tr3("FORMA FINAL DE", "FINAL FORM OF", "FORMA FINAL DE")
    };
    format!("{rank} {}", boss.def.display_name.to_uppercase())
}

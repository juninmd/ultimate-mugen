use crate::i18n::tr3;
use ume_engine::awakening::Aura;
use ume_engine::fighter::Fighter;

fn element(aura: Aura) -> &'static str {
    match aura {
        Aura::Fire => tr3("FOGO", "FIRE", "FUEGO"),
        Aura::Ice => tr3("GELO", "ICE", "HIELO"),
        Aura::Lightning => tr3("RAIO", "LIGHTNING", "RAYO"),
        Aura::Water => tr3("ÁGUA", "WATER", "AGUA"),
        Aura::Earth => tr3("TERRA", "EARTH", "TIERRA"),
        Aura::Wind => tr3("VENTO", "WIND", "VIENTO"),
        Aura::Shadow => tr3("SOMBRA", "SHADOW", "SOMBRA"),
        Aura::Light => tr3("LUZ", "LIGHT", "LUZ"),
    }
}

fn percent(factor: f32) -> i32 {
    ((factor - 1.0) * 100.0).round() as i32
}

pub(in super::super) fn perk_line(f: &Fighter) -> Option<String> {
    let look = super::look_of(f)?;
    let gift = f.awakening_gift();
    let perk = match look.aura {
        Aura::Fire => format!(
            "+{}% {}",
            percent(gift.attack),
            tr3("ATAQUE", "ATTACK", "ATAQUE")
        ),
        Aura::Ice => format!(
            "+{}% {}",
            percent(gift.defence),
            tr3("DEFESA", "DEFENSE", "DEFENSA")
        ),
        Aura::Lightning => tr3(
            "ENERGIA CARREGA SOZINHA",
            "POWER RECHARGES",
            "LA ENERGÍA SE RECARGA",
        )
        .to_string(),
        Aura::Water => tr3("RECUPERA VIDA", "RECOVERS LIFE", "RECUPERA VIDA").to_string(),
        Aura::Earth => tr3(
            "METADE DO DANO EXTRA",
            "HALF THE EXTRA DAMAGE TAKEN",
            "MITAD DEL DAÑO EXTRA",
        )
        .to_string(),
        Aura::Wind => format!(
            "+{}% {}",
            percent(gift.speed),
            tr3("VELOCIDADE", "SPEED", "VELOCIDAD")
        ),
        Aura::Shadow => format!(
            "{}% {}",
            (gift.drain * 100.0).round(),
            tr3("ROUBO DE VIDA", "LIFE STEAL", "ROBO DE VIDA")
        ),
        Aura::Light => format!(
            "+{}% {}",
            percent(gift.attack),
            tr3("ATAQUE E DEFESA", "ATTACK AND DEFENSE", "ATAQUE Y DEFENSA")
        ),
    };
    Some(format!("{} · {perk}", element(look.aura)))
}

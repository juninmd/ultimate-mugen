use crate::gfx::Color;
use crate::i18n::tr3;
use crate::modes::league::{self, Report};
use crate::ui::hex;

pub(super) fn outcome_copy(r: &Report) -> (String, String, Color) {
    let (gold, green, red) = (hex("#ffcc33"), hex("#8fe3a8"), hex("#ff8a9a"));
    if let Some(t) = r.promoted {
        return (
            format!(
                "{} {}",
                tr3("PROMOVIDO PARA", "PROMOTED TO", "ASCENDIDO A"),
                t.label()
            ),
            tr3(
                "Série de promoção vencida",
                "Promotion series won",
                "Serie de ascenso ganada",
            )
            .to_string(),
            gold,
        );
    }
    if r.series_failed {
        return (
            tr3(
                "SÉRIE DE PROMOÇÃO PERDIDA",
                "PROMOTION SERIES LOST",
                "SERIE DE ASCENSO PERDIDA",
            )
            .to_string(),
            format!("{} LP", r.lp_delta),
            red,
        );
    }
    if r.series_started {
        return (
            tr3(
                "SÉRIE DE PROMOÇÃO INICIADA",
                "PROMOTION SERIES STARTED",
                "SERIE DE ASCENSO INICIADA",
            )
            .to_string(),
            tr3(
                "Vença 2 duelos para subir de divisão",
                "Win 2 bouts to climb a tier",
                "Gana 2 duelos para subir de división",
            )
            .to_string(),
            gold,
        );
    }
    if r.won {
        let mut sub = format!("+{} LP", r.lp_delta);
        if r.perfect {
            sub.push_str(&format!(" · {}", tr3("PERFEITO", "PERFECT", "PERFECTO")));
        }
        if r.streak >= league::STREAK_AT {
            sub.push_str(&format!(
                " · {} {}",
                tr3("SEQ", "STREAK", "RACHA"),
                r.streak
            ));
        }
        return (
            tr3("VITÓRIA", "VICTORY", "VICTORIA").to_string(),
            sub,
            green,
        );
    }
    if r.floor_protected {
        return (
            tr3("DERROTA", "DEFEAT", "DERROTA").to_string(),
            tr3(
                "Proteção de rebaixamento segurou o LP",
                "Demotion shield held your LP",
                "La protección de descenso sostuvo tu LP",
            )
            .to_string(),
            red,
        );
    }
    (
        tr3("DERROTA", "DEFEAT", "DERROTA").to_string(),
        format!("{} LP", r.lp_delta),
        red,
    )
}

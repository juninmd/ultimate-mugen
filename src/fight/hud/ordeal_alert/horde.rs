use super::gauge::{GAUGE, PIPS_AT};
use crate::court::{BLOOD, FLAME};
use crate::fight::hud::slant;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::poly;
use crate::ui::{hex, Align};
use ume_engine::matchs::{Court, Ordeal, PerilKind};

const NEAR: f32 = 66.0;
const UNDER: f32 = 105.0;

pub(super) fn call(
    court: &Court,
    x: f32,
    guards: impl Iterator<Item = f32>,
) -> Option<super::tools::Call> {
    let ready = |at: f32| (at - x).abs() < NEAR;
    let mut hung = court.chandeliers().iter();
    let rope = hung.find(|c| c.falling == 0 && c.rest == 0 && ready(c.x))?;
    let below = guards.filter(|at| (at - rope.x).abs() < UNDER).count();
    let (call, ink) = if below > 0 {
        (
            tr3("BATA NA CORDA!", "HIT THE ROPE!", "¡GOLPEA LA CUERDA!"),
            FLAME,
        )
    } else {
        (tr3("ATRAIA-OS!", "LURE THEM!", "¡ATRÁELOS!"), WHITE)
    };
    Some((call, ink, PerilKind::Bolt))
}

fn label(court: &Court) -> String {
    let left = court.left();
    if court.order > 0 {
        let sent = match court.wave {
            0 => tr3(
                "A GUARDA ESTÁ VINDO",
                "THE GUARD IS COMING",
                "LA GUARDIA YA VIENE",
            ),
            _ => tr3(
                "ELE MANDOU MAIS GUARDAS",
                "HE SENT MORE GUARDS",
                "ENVIÓ MÁS GUARDIAS",
            ),
        };
        return format!("{sent} · {}/{}", court.wave + 1, court.waves());
    }
    let guard = tr3("GUARDA REAL", "ROYAL GUARD", "GUARDIA REAL");
    format!(
        "{guard}: {left}/{} · {} {}/{}",
        court.total(),
        tr3("ONDA", "WAVE", "OLEADA"),
        court.wave,
        court.waves()
    )
}

pub(super) fn gauge<P, O>(p: &P, outlined: &O, s: f32, ordeal: &Ordeal)
where
    P: Fn(f32, f32) -> Vec2,
    O: Fn(&str, f32, f32, f32, Color, Align),
{
    let court = &ordeal.court;
    let (right, y) = PIPS_AT;
    let total = court.total().max(1);
    let pitch = GAUGE.0 / total as f32;
    for k in 0..total {
        let x = right - (k + 1) as f32 * pitch;
        let pip = slant::quad(p, 1, x, y, pitch - 1.0, GAUGE.1);
        if k < court.left() {
            poly::grad_v(&pip, hex("#ffd9a0"), BLOOD);
        } else {
            poly::solid(&pip, Color::new(0.10, 0.05, 0.08, 0.85));
            poly::outline(&pip, 0.3 * s, Color::new(1.0, 0.6, 0.5, 0.45));
        }
    }
    let ink = if court.order > 0 {
        FLAME
    } else {
        hex("#ffd8c4")
    };
    outlined(
        &label(court),
        right - GAUGE.0 - 3.0,
        y + 3.4,
        4.4,
        ink,
        Align::Right,
    );
}

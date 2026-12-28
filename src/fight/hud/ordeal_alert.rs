use super::slant;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::poly;
use crate::{caldera, storm_eye};
use crate::ui::{hex, Align};
use ume_engine::matchs::{Match, Ordeal, Peril, PerilKind, Rite, BASE_H, BASE_W, CRACK_TICKS, STORM_HITS};

const PIP: (f32, f32) = (8.0, 3.2);
const PITCH: f32 = 10.0;
const PIPS_AT: (f32, f32) = (BASE_W - 37.0, 38.5);
const CALL: (f32, f32) = (BASE_W / 2.0, BASE_H * 0.30);
const CALL_HALF: (f32, f32) = (46.0, 9.0);
const CLOSE: f32 = 420.0;
const LEAVE: f32 = 0.45;
const GAUGE: (f32, f32) = (49.0, 3.2);

fn tone(rite: Rite, kind: PerilKind) -> Color {
    match rite {
        Rite::Tempest => storm_eye::perils::tone(kind),
        Rite::Caldera => caldera::perils::tone(kind),
    }
}

fn word(rite: Rite, peril: &Peril, x: f32) -> &'static str {
    match (peril.kind, rite) {
        (PerilKind::Ray, _) => tr3("PULE!", "JUMP!", "¡SALTA!"),
        (PerilKind::Blade, _) => tr3("ABAIXE!", "DUCK!", "¡AGÁCHATE!"),
        (PerilKind::Bolt, Rite::Tempest) => tr3("CORRA!", "RUN!", "¡CORRE!"),
        (PerilKind::Bolt, Rite::Caldera) if (peril.x - x).abs() < peril.nature.half && peril.warning() > LEAVE => {
            tr3("SAIA DAÍ!", "GET OUT!", "¡SAL DE AHÍ!")
        }
        (PerilKind::Bolt, Rite::Caldera) => tr3("ATRAIA-O!", "LURE HIM!", "¡ATRÁELO!"),
    }
}

fn urgency(peril: &Peril, x: f32) -> Option<f32> {
    if !peril.loose() {
        return Some(peril.warning());
    }
    let gap = peril.ahead_of(x);
    let coming = peril.kind != PerilKind::Bolt && (0.0..CLOSE).contains(&gap);
    coming.then(|| 2.0 - gap / CLOSE)
}

fn next_peril(ordeal: &Ordeal, x: f32) -> Option<&Peril> {
    let ranked = ordeal
        .live_perils()
        .filter_map(|peril| Some((urgency(peril, x)?, peril)));
    ranked
        .max_by(|(a, _), (b, _)| a.total_cmp(b))
        .map(|(_, peril)| peril)
}

fn arrow<P: Fn(f32, f32) -> Vec2>(p: &P, (x, y): (f32, f32), way: (f32, f32), ink: Color) {
    let (long, wide) = (5.0, 4.4);
    let tip = p(x + way.0 * long, y + way.1 * long);
    let base = (x - way.0 * long * 0.4, y - way.1 * long * 0.4);
    let side = (-way.1 * wide, way.0 * wide);
    draw_triangle(
        tip,
        p(base.0 + side.0, base.1 + side.1),
        p(base.0 - side.0, base.1 - side.1),
        ink,
    );
}

fn sign<P: Fn(f32, f32) -> Vec2>(p: &P, kind: PerilKind, y: f32, bob: f32, ink: Color) {
    for way in [-1.0, 1.0] {
        let x = CALL.0 + way * (CALL_HALF.0 - 9.0);
        match kind {
            PerilKind::Ray => arrow(p, (x, y - bob), (0.0, -1.0), ink),
            PerilKind::Blade => arrow(p, (x, y + bob), (0.0, 1.0), ink),
            PerilKind::Bolt => arrow(p, (x + way * bob, y), (way, 0.0), ink),
        }
    }
}

pub(super) fn draw<P, O>(p: &P, outlined: &O, s: f32, gt: f32, m: &Match, human: &[u32])
where
    P: Fn(f32, f32) -> Vec2,
    O: Fn(&str, f32, f32, f32, Color, Align),
{
    let Some(ordeal) = m.ordeal.as_ref().filter(|_| m.round_state == 2) else {
        return;
    };
    match ordeal.rite {
        Rite::Tempest => hits(p, outlined, s, ordeal),
        Rite::Caldera => armor(p, outlined, s, gt, ordeal),
    }
    let hero = m
        .roots()
        .find(|f| human.contains(&f.id) && f.alive)
        .or_else(|| m.roots().find(|f| f.id != ordeal.id && f.alive));
    let Some((x, peril)) = hero.and_then(|f| Some((f.pos.x, next_peril(ordeal, f.pos.x)?))) else {
        return;
    };
    let color = tone(ordeal.rite, peril.kind);
    let (cx, cy) = CALL;
    let (w, h) = CALL_HALF;
    let still = crate::tweaks::current().reduce_motion;
    let beat = if still { 0.5 } else { 0.5 + 0.5 * (gt * 16.0).sin() };
    let plate = [
        p(cx - w + 4.0, cy - h),
        p(cx + w + 4.0, cy - h),
        p(cx + w - 4.0, cy + h),
        p(cx - w - 4.0, cy + h),
    ];
    poly::solid(&plate, Color::new(0.02, 0.05, 0.08, 0.82));
    poly::outline(&plate, 0.9 * s, poly::with_a(color, 0.65 + 0.35 * beat));
    sign(p, peril.kind, cy, 1.5 * beat, color);
    outlined(word(ordeal.rite, peril, x), cx, cy + 4.2, 12.0, WHITE, Align::Center);
}

fn hits<P, O>(p: &P, outlined: &O, s: f32, ordeal: &Ordeal)
where
    P: Fn(f32, f32) -> Vec2,
    O: Fn(&str, f32, f32, f32, Color, Align),
{
    let (right, y) = PIPS_AT;
    let full = ordeal.taken >= STORM_HITS;
    let (lit, deep) = if full {
        (hex("#ffffff"), hex("#4fe3d2"))
    } else {
        (hex("#fff0b0"), hex("#ff8a2a"))
    };
    let left = right - f32::from(STORM_HITS) * PITCH;
    for k in 0..STORM_HITS {
        let x = left + f32::from(k) * PITCH;
        poly::solid(
            &slant::grown(p, 1, x, y, PIP.0, PIP.1, 0.7),
            Color::new(0.02, 0.05, 0.08, 0.9),
        );
        let pip = slant::quad(p, 1, x, y, PIP.0, PIP.1);
        if k < ordeal.taken {
            poly::grad_v(&pip, lit, deep);
        } else {
            poly::solid(&pip, Color::new(1.0, 1.0, 1.0, 0.12));
            poly::outline(&pip, 0.35 * s, Color::new(0.56, 1.0, 0.92, 0.6));
        }
    }
    let label = tr3("GOLPES ATÉ O GLOBO", "HITS TO THE GLOBE", "GOLPES HASTA EL GLOBO");
    outlined(label, left - 3.0, y + 3.4, 4.4, hex("#d9fff8"), Align::Right);
}

fn armor<P, O>(p: &P, outlined: &O, s: f32, gt: f32, ordeal: &Ordeal)
where
    P: Fn(f32, f32) -> Vec2,
    O: Fn(&str, f32, f32, f32, Color, Align),
{
    let (right, y) = PIPS_AT;
    let left = right - GAUGE.0;
    let open = ordeal.crack as f32 / CRACK_TICKS as f32;
    poly::solid(&slant::grown(p, 1, left, y, GAUGE.0, GAUGE.1, 0.7), Color::new(0.08, 0.02, 0.02, 0.9));
    let still = crate::tweaks::current().reduce_motion;
    let beat = if still { 0.5 } else { 0.5 + 0.5 * (gt * 12.0).sin() };
    let (label, ink) = if ordeal.crack > 0 {
        let long = GAUGE.0 * open;
        poly::grad_v(&slant::quad(p, 1, right - long, y, long, GAUGE.1), hex("#fff3b8"), hex("#ff7a1f"));
        (tr3("ARMADURA RACHADA, ATAQUE!", "ARMOR CRACKED, STRIKE!", "¡ARMADURA ROTA, ATACA!"), poly::lerp_c(hex("#ffd070"), WHITE, beat))
    } else {
        let whole = slant::quad(p, 1, left, y, GAUGE.0, GAUGE.1);
        poly::grad_v(&whole, hex("#7a4a52"), hex("#3a2430"));
        poly::outline(&whole, 0.35 * s, hex("#c98a80"));
        (tr3("ARMADURA DE MAGMA: SÓ O GÊISER RACHA", "MAGMA ARMOR: ONLY A GEYSER CRACKS IT", "ARMADURA DE MAGMA: SOLO EL GÉISER LA ROMPE"), hex("#ffd9c0"))
    };
    outlined(label, left - 3.0, y + 3.4, 4.4, ink, Align::Right);
}

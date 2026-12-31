use crate::gfx::*;
use crate::i18n::tr3;
use crate::poly;
use crate::ui::Align;
use crate::{
    bloom, caldera, court, ghost_deck, mirage, moonless, skyfall, storm_eye, toll, whiteout,
};
use ume_engine::matchs::{Match, Ordeal, Peril, PerilKind, Rite, BASE_H, BASE_W};

mod gauge;
mod horde;
mod tools;

const CALL: (f32, f32) = (BASE_W / 2.0, BASE_H * 0.30);
const CALL_HALF: (f32, f32) = (46.0, 9.0);
const LETTER: f32 = 2.7;
const SIDES: f32 = 15.0;
const CLOSE: f32 = 420.0;
const LEAVE: f32 = 0.45;

fn tone(rite: Rite, kind: PerilKind) -> Color {
    match rite {
        Rite::Tempest => storm_eye::perils::tone(kind),
        Rite::Caldera => caldera::perils::tone(kind),
        Rite::Deck => ghost_deck::perils::tone(kind),
        Rite::Throne => skyfall::perils::tone(kind),
        Rite::Whiteout => whiteout::perils::tone(kind),
        Rite::Moonless => moonless::perils::tone(kind),
        Rite::Mirage => mirage::perils::tone(kind),
        Rite::Toll => toll::perils::tone(kind),
        Rite::Bloom => bloom::perils::tone(kind),
        Rite::Court => court::perils::tone(kind),
    }
}

fn word(rite: Rite, peril: &Peril, x: f32) -> &'static str {
    match (peril.kind, rite) {
        (PerilKind::Ray, _) => tr3("PULE!", "JUMP!", "¡SALTA!"),
        (PerilKind::Blade, _) => tr3("ABAIXE!", "DUCK!", "¡AGÁCHATE!"),
        (
            PerilKind::Bolt,
            Rite::Tempest
            | Rite::Deck
            | Rite::Throne
            | Rite::Whiteout
            | Rite::Moonless
            | Rite::Mirage
            | Rite::Toll
            | Rite::Bloom
            | Rite::Court,
        ) => tr3("CORRA!", "RUN!", "¡CORRE!"),
        (PerilKind::Bolt, Rite::Caldera)
            if (peril.x - x).abs() < peril.nature.half && peril.warning() > LEAVE =>
        {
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
    let left = peril.nature.sweep * (peril.nature.ticks - peril.age) as f32;
    let coming = left > 0.0 && (0.0..CLOSE.min(left + peril.nature.half)).contains(&gap);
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

fn calls(m: &Match, ordeal: &Ordeal, slot: usize) -> Option<tools::Call> {
    let x = m.fighters[slot].pos.x;
    match next_peril(ordeal, x) {
        Some(peril) => Some((
            word(ordeal.rite, peril, x),
            tone(ordeal.rite, peril.kind),
            peril.kind,
        )),
        None => tools::idle_call(m, ordeal, slot),
    }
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

fn half_wide(call: &str) -> f32 {
    CALL_HALF
        .0
        .max(call.chars().count() as f32 * LETTER + SIDES)
}

fn sign<P: Fn(f32, f32) -> Vec2>(
    p: &P,
    kind: PerilKind,
    (far, y): (f32, f32),
    bob: f32,
    ink: Color,
) {
    for way in [-1.0, 1.0] {
        let x = CALL.0 + way * (far - 9.0);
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
        Rite::Tempest => gauge::hits(p, outlined, s, ordeal),
        Rite::Court => horde::gauge(p, outlined, s, ordeal),
        Rite::Caldera
        | Rite::Deck
        | Rite::Throne
        | Rite::Whiteout
        | Rite::Moonless
        | Rite::Mirage
        | Rite::Toll
        | Rite::Bloom => gauge::armor(p, outlined, s, gt, ordeal),
    }
    let hero = m
        .roots()
        .find(|f| human.contains(&f.id) && f.alive)
        .or_else(|| m.roots().find(|f| f.id != ordeal.id && f.alive));
    let Some((call, color, way)) = hero
        .and_then(|f| m.idx(f.id))
        .and_then(|slot| calls(m, ordeal, slot))
    else {
        return;
    };
    let (cx, cy) = CALL;
    let (w, h) = (half_wide(call), CALL_HALF.1);
    let still = crate::tweaks::current().reduce_motion;
    let beat = if still {
        0.5
    } else {
        0.5 + 0.5 * (gt * 16.0).sin()
    };
    let plate = [
        p(cx - w + 4.0, cy - h),
        p(cx + w + 4.0, cy - h),
        p(cx + w - 4.0, cy + h),
        p(cx - w - 4.0, cy + h),
    ];
    poly::solid(&plate, Color::new(0.02, 0.05, 0.08, 0.82));
    poly::outline(&plate, 0.9 * s, poly::with_a(color, 0.65 + 0.35 * beat));
    sign(p, way, (w, cy), 1.5 * beat, color);
    outlined(call, cx, cy + 4.2, 12.0, WHITE, Align::Center);
}

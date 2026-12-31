use crate::gfx::Color;
use crate::i18n::tr3;
use crate::{bloom, ghost_deck, mirage, moonless, skyfall, toll, whiteout};
use ume_engine::matchs::{Match, Ordeal, PerilKind, Rite, KINDLED, NUMB, PARRY_TICKS};

const NEAR: f32 = 66.0;
const SHIVER: i32 = (KINDLED + NUMB) / 2;

pub(super) type Call = (&'static str, Color, PerilKind);

pub(super) fn idle_call(m: &Match, ordeal: &Ordeal, slot: usize) -> Option<Call> {
    let x = m.fighters[slot].pos.x;
    if ordeal.rite == Rite::Whiteout {
        return cold_call(ordeal, slot, x);
    }
    if ordeal.rite == Rite::Court {
        let court = &ordeal.court;
        let guards = m.roots().filter(|f| court.fields(f.id)).map(|f| f.pos.x);
        return super::horde::call(court, x, guards);
    }
    if ordeal.rite == Rite::Bloom {
        return eye_call(m, ordeal, x);
    }
    if ordeal.rite == Rite::Toll {
        return bell_call(ordeal, slot, x);
    }
    if ordeal.rite == Rite::Mirage {
        return glass_call(ordeal, x);
    }
    if ordeal.rite == Rite::Moonless {
        return moon_call(ordeal, x);
    }
    let near = |at: f32| ordeal.crack == 0 && (at - x).abs() < NEAR;
    let guns = ordeal.battery.guns();
    let gun = guns.iter().any(|gun| gun.ready() && near(gun.x));
    let pillars = ordeal.shrine.pillars();
    let pillar = pillars.iter().any(|p| p.stands() && near(p.x));
    let ink = if pillar {
        skyfall::CROWN
    } else {
        ghost_deck::GHOST
    };
    (gun || pillar).then(|| (strike(), ink, PerilKind::Bolt))
}

fn strike() -> &'static str {
    tr3("ATAQUE!", "STRIKE!", "¡ATACA!")
}

fn eye_call(m: &Match, ordeal: &Ordeal, x: f32) -> Option<Call> {
    if ordeal.crack > 0 {
        return None;
    }
    let villain = m.fighters.get(m.idx(ordeal.id)?)?;
    let mut trees = ordeal.bloom.trees().iter();
    let tree = trees.any(|tree| tree.rest == 0 && (tree.x - x).abs() < NEAR);
    let caught = ordeal.bloom.calm_at(villain.pos.x);
    let inside = ordeal.bloom.calm_at(x);
    let (call, ink) = if caught && inside || tree && !caught {
        (strike(), bloom::PEARL)
    } else if !inside {
        (
            tr3("PARA O OLHO!", "TO THE EYE!", "¡AL OJO!"),
            bloom::SAKURA,
        )
    } else {
        (tr3("ATRAIA-O!", "LURE HIM!", "¡ATRÁELO!"), bloom::PEARL)
    };
    Some((call, ink, PerilKind::Bolt))
}

fn bell_call(ordeal: &Ordeal, slot: usize, x: f32) -> Option<Call> {
    if ordeal.crack > 0 {
        return None;
    }
    if let Some(duel) = ordeal.toll.duel.as_ref() {
        let (call, ink) = if duel.spent(slot) {
            (
                tr3("CEDO DEMAIS!", "TOO EARLY!", "¡MUY PRONTO!"),
                toll::EMBER,
            )
        } else if duel.left <= PARRY_TICKS {
            (
                tr3("DEFENDA!", "GUARD!", "¡DEFIENDE!"),
                Color::new(1.0, 1.0, 1.0, 1.0),
            )
        } else {
            (tr3("ESPERE...", "WAIT...", "ESPERA..."), toll::GOLD)
        };
        return Some((call, ink, PerilKind::Bolt));
    }
    let mut bells = ordeal.toll.bells().iter();
    let ready = bells.any(|bell| bell.rest == 0 && (bell.x - x).abs() < NEAR);
    let call = tr3("TOQUE O SINO!", "RING THE BELL!", "¡TOCA LA CAMPANA!");
    ready.then_some((call, toll::GOLD, PerilKind::Bolt))
}

fn glass_call(ordeal: &Ordeal, x: f32) -> Option<Call> {
    if ordeal.crack > 0 {
        return None;
    }
    let mirage = &ordeal.mirage;
    if mirage.clarity > 0 {
        let call = tr3("ACERTE ELA!", "HIT HER!", "¡GOLPÉALA!");
        return Some((call, mirage::LAMP, PerilKind::Bolt));
    }
    let mut lamps = mirage.lamps().iter();
    let ready = lamps.any(|lamp| lamp.rest == 0 && (lamp.x - x).abs() < NEAR);
    let call = if ready {
        strike()
    } else {
        tr3("OLHE A ÁGUA!", "WATCH THE WATER!", "¡MIRA EL AGUA!")
    };
    Some((
        call,
        if ready { mirage::LAMP } else { mirage::AQUA },
        PerilKind::Bolt,
    ))
}

fn moon_call(ordeal: &Ordeal, x: f32) -> Option<Call> {
    let moon = &ordeal.moon;
    let mut mirrors = moon.mirrors().iter();
    let mirror = mirrors.find(|mirror| mirror.dull == 0 && (mirror.x - x).abs() < NEAR);
    if ordeal.crack > 0 || moon.glint.is_some() {
        return None;
    }
    match mirror {
        Some(mirror) if moon.lights(mirror.x) => Some((strike(), moonless::MOON, PerilKind::Bolt)),
        Some(_) => {
            let call = tr3("ESPERE O LUAR!", "WAIT FOR LIGHT!", "¡ESPERA LA LUZ!");
            Some((call, moonless::VIOLET, PerilKind::Bolt))
        }
        None => moon.bared.then(|| {
            let call = tr3("ELE APARECEU!", "HE IS VISIBLE!", "¡APARECIÓ!");
            (call, moonless::BLOOD, PerilKind::Bolt)
        }),
    }
}

fn cold_call(ordeal: &Ordeal, slot: usize, x: f32) -> Option<Call> {
    let hearth = &ordeal.hearth;
    let heat = hearth.heat(slot)?;
    if hearth.frozen(slot) || ordeal.crack > 0 {
        return None;
    }
    let mut fires = hearth.fires().iter();
    let dead = fires.any(|fire| !fire.burns() && (fire.x - x).abs() < NEAR);
    if dead {
        let call = tr3("ACENDA!", "LIGHT IT!", "¡ENCIENDE!");
        return Some((call, whiteout::FIRE, PerilKind::Bolt));
    }
    (heat < SHIVER).then(|| {
        let call = tr3("VÁ AO FOGO!", "TO THE FIRE!", "¡AL FUEGO!");
        (call, whiteout::FIRE, PerilKind::Bolt)
    })
}

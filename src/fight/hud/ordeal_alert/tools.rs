use crate::gfx::Color;
use crate::i18n::tr3;
use crate::{ghost_deck, skyfall, whiteout};
use ume_engine::matchs::{Match, Ordeal, PerilKind, Rite, KINDLED, NUMB};

const NEAR: f32 = 66.0;
const SHIVER: i32 = (KINDLED + NUMB) / 2;

pub(super) type Call = (&'static str, Color, PerilKind);

pub(super) fn idle_call(m: &Match, ordeal: &Ordeal, slot: usize) -> Option<Call> {
    let x = m.fighters[slot].pos.x;
    if ordeal.rite == Rite::Whiteout {
        return cold_call(ordeal, slot, x);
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

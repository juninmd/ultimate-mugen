use super::blocks::{QuakeSpec, VfxSpec};
use super::move_fx_spec::FlashSpec;
use super::signature_kit::unique_id;
use super::signature_tuning::{
    add_aura, fan_projectiles, first_fx, retune_hits, retune_projectile, sound_if_silent, MAX_FAN,
};
use super::types::{ArmorSpec, NativeChar, NativeMove, OneOrMany};

const SPECIAL_COST: f32 = 300.0;
const SUPER_COST: f32 = 1000.0;
const SPECIAL_DAMAGE: f32 = 1.25;
const SUPER_DAMAGE: f32 = 1.35;

pub(super) fn build_special(
    nc: &NativeChar,
    source: &NativeMove,
    name: &str,
    desc: &str,
    element: &str,
    input: String,
) -> NativeMove {
    let mut m = source.clone();
    m.id = unique_id(nc, "sig_surge");
    m.name = name.to_string();
    m.note = Some(desc.to_string());
    m.input = input;
    m.kind = "special".into();
    m.when = Some("stand".into());
    m.anim = source.anim.clone();
    m.cost = Some(SPECIAL_COST);
    m.simple = None;
    m.cancels = None;
    m.rekka = None;
    m.requires = None;
    m.hold_release = None;
    m.follow_up = None;
    m.cinematic = None;
    m.throw = None;
    m.teleport = None;
    m.spawn.clear();
    m.invuln = Some([1, 3]);
    m.armor = None;
    retune_hits(&mut m.hits, SPECIAL_DAMAGE, element);
    if let Some(projectile) = &source.projectile {
        m.projectile = Some(fan_projectiles(projectile, element));
    }
    m.vfx.retain(|v| v.at <= 1 && v.follow == Some(true));
    if let Some(anim) = first_fx(nc, &["fxCharge", "fxGather", "fxRing"]) {
        m.vfx.push(VfxSpec {
            at: 1,
            anim,
            offset: Some([0.0, -54.0]),
            time: Some(14),
            scale: Some(1.1),
            follow: Some(true),
            behind: Some(true),
        });
    }
    if let Some(anim) = first_fx(nc, &["fxNova", "fxBlast", "fxStrike"]) {
        m.vfx.push(VfxSpec {
            at: 3,
            anim,
            offset: Some([24.0, -30.0]),
            time: Some(10),
            scale: Some(0.8),
            follow: Some(false),
            behind: Some(false),
        });
    }
    m.quake.push(QuakeSpec {
        at: 3,
        time: Some(12),
        amp: Some(3.0),
    });
    m.flash = None;
    add_aura(&mut m);
    sound_if_silent(&mut m, 3);
    m
}

pub(super) fn build_super(
    nc: &NativeChar,
    source: &NativeMove,
    special: &NativeMove,
    name: &str,
    desc: &str,
    element: &str,
    input: String,
) -> NativeMove {
    let mut m = source.clone();
    m.id = unique_id(nc, "sig_overdrive");
    m.name = name.to_string();
    m.note = Some(desc.to_string());
    m.input = input;
    m.kind = "super".into();
    m.when = Some("stand".into());
    m.cost = Some(SUPER_COST);
    m.simple = None;
    m.cancels = None;
    m.rekka = None;
    m.requires = None;
    m.hold_release = None;
    m.follow_up = None;
    m.cinematic = None;
    m.throw = None;
    m.teleport = None;
    m.spawn.clear();
    m.invuln = Some([1, 6]);
    m.armor = Some(ArmorSpec {
        hits: 1,
        threshold: None,
    });
    retune_hits(&mut m.hits, SUPER_DAMAGE, element);
    if let Some(projectile) = &source.projectile {
        let tuned = match projectile {
            OneOrMany::One(shot) => {
                OneOrMany::One(retune_projectile(shot, SUPER_DAMAGE, element, None))
            }
            OneOrMany::Many(list) => OneOrMany::Many(
                list.iter()
                    .take(MAX_FAN)
                    .map(|shot| retune_projectile(shot, SUPER_DAMAGE, element, None))
                    .collect(),
            ),
        };
        m.projectile = Some(tuned);
    } else if let Some(projectile) = &special.projectile {
        let first = projectile.to_vec().into_iter().next().map(|shot| {
            let mut shot = retune_projectile(&shot, 1.0, element, Some(1));
            shot.speed = [3.2, 0.0];
            shot.offset = [52.0, -62.0];
            shot.damage = (shot.damage * 1.4).round().max(1.0);
            shot.hits = Some(shot.hits.unwrap_or(1).max(4));
            shot.remove_time = Some(shot.remove_time.unwrap_or(90).max(80));
            shot.launch = Some(true);
            shot
        });
        if let Some(shot) = first {
            m.projectile = Some(OneOrMany::One(shot));
        }
    }
    m.vfx.retain(|v| v.at <= 1 && v.follow == Some(true));
    if let Some(anim) = first_fx(nc, &["fxGather", "fxCharge", "fxRing"]) {
        m.vfx.push(VfxSpec {
            at: 1,
            anim,
            offset: Some([0.0, -58.0]),
            time: Some(24),
            scale: Some(1.4),
            follow: Some(true),
            behind: Some(true),
        });
    }
    if let Some(anim) = first_fx(nc, &["fxNova", "fxBlast"]) {
        m.vfx.push(VfxSpec {
            at: 2,
            anim,
            offset: Some([16.0, -36.0]),
            time: Some(14),
            scale: Some(1.2),
            follow: Some(false),
            behind: Some(false),
        });
    }
    if let Some(anim) = first_fx(nc, &["fxBlast", "fxStrike", "fxSlash"]) {
        m.vfx.push(VfxSpec {
            at: 3,
            anim,
            offset: Some([40.0, -60.0]),
            time: Some(12),
            scale: Some(1.0),
            follow: Some(true),
            behind: Some(false),
        });
    }
    m.quake.push(QuakeSpec {
        at: 2,
        time: Some(20),
        amp: Some(5.0),
    });
    m.flash = Some(OneOrMany::One(FlashSpec {
        at: Some(1),
        time: 12,
        color: Some([255, 228, 168]),
        under: Some(false),
        super_move: Some(true),
    }));
    add_aura(&mut m);
    sound_if_silent(&mut m, 3);
    m
}

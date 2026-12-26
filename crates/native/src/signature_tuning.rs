use super::move_fx_spec::AfterImageSpec;
use super::types::{HitSpec, MoveSound, NativeChar, NativeMove, OneOrMany, ProjectileSpec};

pub(super) const MAX_FAN: usize = 5;
const SPECIAL_FAN_SHARE: f32 = 0.55;

pub(super) fn retune_hits(hits: &mut [HitSpec], share: f32, element: &str) {
    for hit in hits {
        hit.damage = (hit.damage * share).round().max(1.0);
        hit.guard_damage = hit
            .guard_damage
            .map(|value| (value * share).round().max(1.0));
        hit.element = Some(element.to_string());
    }
}

pub(super) fn retune_projectile(
    projectile: &ProjectileSpec,
    share: f32,
    element: &str,
    at: Option<i32>,
) -> ProjectileSpec {
    let mut out = projectile.clone();
    out.damage = (projectile.damage * share).round().max(1.0);
    out.guard_damage = projectile
        .guard_damage
        .map(|value| (value * share).round().max(1.0));
    out.element = Some(element.to_string());
    out.priority = Some(projectile.priority.unwrap_or(2) + 1);
    if let Some(at) = at {
        out.at = at;
    }
    out
}

pub(super) fn fan_projectiles(
    projectile: &OneOrMany<ProjectileSpec>,
    element: &str,
) -> OneOrMany<ProjectileSpec> {
    match projectile {
        OneOrMany::One(single) => {
            let shots = [-1.0f32, 0.0, 1.0]
                .into_iter()
                .map(|spread| {
                    let mut shot = retune_projectile(single, SPECIAL_FAN_SHARE, element, None);
                    shot.speed[1] += spread * 0.9;
                    shot.offset[1] += spread * 6.0;
                    OneOrMany::One(shot)
                })
                .collect::<Vec<_>>();
            let mut only = Vec::new();
            for shot in shots {
                if let OneOrMany::One(spec) = shot {
                    only.push(spec);
                }
            }
            OneOrMany::Many(only)
        }
        OneOrMany::Many(list) => {
            let tuned = list
                .iter()
                .take(MAX_FAN)
                .map(|shot| retune_projectile(shot, SPECIAL_FAN_SHARE, element, None))
                .collect::<Vec<_>>();
            OneOrMany::Many(tuned)
        }
    }
}

pub(super) fn first_fx(nc: &NativeChar, names: &[&str]) -> Option<String> {
    names
        .iter()
        .find(|name| nc.anims.get(name).is_some())
        .map(|name| (*name).to_string())
}

pub(super) fn add_aura(m: &mut NativeMove) {
    m.fx = Some("aura".into());
    m.afterimage = Some(AfterImageSpec {
        time: Some(20),
        length: Some(8),
        pal_contrast: Some([110, 150, 240]),
        ..Default::default()
    });
}

pub(super) fn sound_if_silent(m: &mut NativeMove, at: i32) {
    if m.sounds.is_empty() {
        m.sounds.push(MoveSound {
            at,
            snd: [5, 4],
            fight: true,
        });
    }
}

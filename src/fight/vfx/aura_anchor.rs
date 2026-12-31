use ume_engine::fighter::Fighter;
use ume_engine::flags::asf;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct AuraAnchor {
    pub x: f32,
    pub y: f32,
}

fn knocked_down(f: &Fighter) -> bool {
    f.state_type == 'L' || (f.move_type == 'H' && f.ghv.fall)
}

pub(crate) fn aura_anchor(f: &Fighter) -> Option<AuraAnchor> {
    if !f.alive || f.destroyed || f.has_assert(asf::INVISIBLE) || knocked_down(f) {
        return None;
    }
    let fr = f.frame()?;
    let key = f
        .sprite_remap
        .iter()
        .find(|(from, _, t)| *t != 0 && *from == (fr.group, fr.index))
        .map_or((fr.group, fr.index), |(_, to, _)| *to);
    if key.0 < 0 || !f.anim_def.sprites.contains_key(&key) {
        return None;
    }
    let dx = (f.draw_offset.x + fr.x * f.lscl * f.anim_def.scale_x) * f.facing;
    let dy = fr.y * f.lscl * f.anim_def.scale_y;
    Some(AuraAnchor {
        x: f.pos.x + dx,
        y: f.pos.y + dy,
    })
}

#[cfg(test)]
#[path = "aura_anchor_tests.rs"]
mod tests;

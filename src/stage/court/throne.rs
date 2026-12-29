use super::scenery::on_screen;
use super::BLOOD;
use crate::boss_arena::glow::{additive, faded, wave};
use crate::boss_arena::view::View;
use crate::gfx::*;
use crate::render::{DrawOpts, Gfx, MatchRenderer};
use crate::toolkit::glow::glow;
use ume_engine::chardef::AnimFrame;
use ume_engine::fighter::Fighter;
use ume_engine::matchs::Match;
use ume_engine::move_preview::frame_at;

const DAIS: (f32, f32) = (0.5, 0.476);
const FAR: f32 = 0.34;
const SITS: i32 = 11;
const COMMANDS: i32 = 195;
const RISES: i32 = 0;
const WORRIED_AT: u32 = 2;
const DUSK: Color = Color::new(0.86, 0.80, 0.88, 1.0);

fn pose(left: u32, orders: bool) -> i32 {
    if orders {
        COMMANDS
    } else if left <= WORRIED_AT {
        RISES
    } else {
        SITS
    }
}

fn shown(villain: &Fighter, anim: i32, ticks: u32) -> Option<AnimFrame> {
    let def = villain.sprite_def();
    let anim = def.anims.get(&anim).or_else(|| def.anims.get(&RISES))?;
    let mut frame = anim.frames.get(frame_at(anim, ticks))?.clone();
    if villain.form > 0 && frame.group == 1 {
        let own = [1 + i32::from(villain.form), 2, 1];
        let drawn = |group: &i32| def.sprites.contains_key(&(*group, frame.index));
        frame.group = own.into_iter().find(drawn)?;
    }
    Some(frame)
}

pub(super) fn draw(g: &mut Gfx, view: &View, m: &Match, [shx, shy]: [f32; 2]) {
    let Some(ordeal) = m.ordeal.as_ref().filter(|ordeal| ordeal.court.sits()) else {
        return;
    };
    let Some(villain) = m.idx(ordeal.id).map(|i| &m.fighters[i]) else {
        return;
    };
    let orders = ordeal.court.order > 0;
    let anim = pose(ordeal.court.left(), orders);
    let Some(frame) = shown(villain, anim, m.game_time.max(0) as u32) else {
        return;
    };
    let (x, y) = on_screen(view, m, DAIS);
    let far = FAR * view.zoom;
    if orders {
        let beat = wave(m, 0.3, 0.0);
        let chest = y - 26.0 * view.scale;
        additive(|| {
            glow(
                x,
                chest,
                view.height * 0.11,
                faded(BLOOD, 0.35 + 0.25 * beat),
            )
        });
    }
    let world = (
        (x - view.middle) / view.scale + view.camera_x,
        (y - view.ground) / view.scale,
    );
    let scale = villain.sprite_scale().map(|k| k * far);
    let opts = DrawOpts {
        tint: DUSK,
        remap: &villain.remap,
        ..Default::default()
    };
    let small = AnimFrame {
        x: frame.x * far,
        y: frame.y * far,
        ..frame
    };
    MatchRenderer::draw_sprite(
        g,
        m,
        villain.sprite_def(),
        &small,
        world.0,
        world.1,
        1.0,
        villain.lscl,
        scale,
        &opts,
        shx,
        shy,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn he_stands_to_give_orders_and_when_the_guard_is_almost_gone() {
        assert_eq!(pose(12, false), SITS);
        assert_eq!(pose(12, true), COMMANDS);
        assert_eq!(pose(WORRIED_AT, false), RISES);
    }
}

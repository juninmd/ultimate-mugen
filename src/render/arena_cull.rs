use ume_engine::fighter::Fighter;
use ume_engine::matchs::Match;

const MARGIN: f32 = 160.0;

pub(super) fn in_view(m: &Match, f: &Fighter) -> bool {
    if !m.power_arena {
        return true;
    }
    let half = m.view_w * 0.5;
    let from_center = f.pos.x - m.camera.x;
    if from_center.abs() < half + MARGIN {
        return true;
    }
    if crate::mirage::gaps(m, f).any(|gap| (from_center + gap).abs() < half + MARGIN) {
        return true;
    }
    if !f.is_helper {
        return false;
    }
    let Some((left, right)) = sprite_span(f) else {
        return false;
    };
    from_center + left < half && from_center + right > -half
}

fn sprite_span(f: &Fighter) -> Option<(f32, f32)> {
    let fr = f.sprite_frame()?;
    let def = f.sprite_def();
    let spr = def.sprites.get(&(fr.group, fr.index))?;
    let k = spr.scale * f.lscl * def.scale_x * f.draw_scale[0] * fr.xscale;
    let (back, front) = (spr.axis_x * k, (spr.width - spr.axis_x) * k);
    let mirrored = (f.facing < 0.0) ^ fr.flip_h;
    Some(if mirrored {
        (-front, back)
    } else {
        (-back, front)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use ume_engine::chardef::{AnimFrame, Animation, CharDef, Sprite};
    use ume_engine::common::{common_def, flat_stage};

    fn beam_match(stretch: f32) -> Match {
        let mut def = CharDef::empty("beam");
        def.sprites.insert(
            (9, 0),
            Sprite {
                image: None,
                width: 512.0,
                height: 90.0,
                axis_x: 0.0,
                axis_y: 40.0,
                scale: 1.0,
            },
        );
        let frame = AnimFrame {
            group: 9,
            index: 0,
            x: 0.0,
            y: 0.0,
            time: -1,
            flip_h: false,
            flip_v: false,
            blend: ume_formats::air::Blend::None,
            alpha: None,
            xscale: 1.0,
            yscale: 1.0,
            angle: 0.0,
            clsn1: vec![],
            clsn2: vec![],
            interp: None,
        };
        def.anims.insert(
            0,
            Animation {
                id: 0,
                frames: vec![frame],
                loop_start: 0,
                total_time: -1,
            },
        );
        let mut m = Match::new(common_def(), None, flat_stage());
        m.add_player(Arc::new(def), 0, 0, 1);
        m.enable_power_arena();
        let f = &mut m.fighters[0];
        f.is_helper = true;
        f.pos.x = m.camera.x - 4000.0;
        f.change_anim_own(0, 1);
        f.draw_scale = [stretch, 1.0];
        m
    }

    #[test]
    fn a_beam_fired_off_screen_is_drawn_when_it_crosses_the_view() {
        let mut m = beam_match(9.0);
        assert!(in_view(&m, &m.fighters[0]));
        m.fighters[0].facing = -1.0;
        assert!(
            !in_view(&m, &m.fighters[0]),
            "the same beam aimed away stays culled"
        );
    }

    #[test]
    fn far_helpers_and_fighters_stay_culled() {
        let mut m = beam_match(1.0);
        assert!(!in_view(&m, &m.fighters[0]));
        m.fighters[0].draw_scale = [9.0, 1.0];
        m.fighters[0].is_helper = false;
        assert!(
            !in_view(&m, &m.fighters[0]),
            "only helpers stretch across the map"
        );
    }
}

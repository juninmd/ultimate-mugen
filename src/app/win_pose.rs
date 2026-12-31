use ume_engine::chardef::CharDef;

const WIN: i32 = 181;
const BODY: f32 = 0.6;

fn heights(d: &CharDef, anim: i32) -> impl Iterator<Item = f32> + '_ {
    d.anims
        .get(&anim)
        .into_iter()
        .flat_map(|a| a.frames.iter())
        .map(|f| {
            d.sprites
                .get(&(f.group, f.index))
                .map_or(0.0, |s| s.height * s.scale)
        })
}

pub(crate) fn drawable(d: &CharDef, anim: i32) -> i32 {
    if anim != WIN {
        return anim;
    }
    let body = heights(d, 0)
        .filter(|tall| *tall > 0.0)
        .fold(f32::MAX, f32::min)
        * BODY;
    let (shown, frames) = heights(d, WIN).fold((0, 0), |(shown, frames), tall| {
        (shown + usize::from(tall >= body), frames + 1)
    });
    if frames > 0 && shown * 2 >= frames {
        WIN
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ume_engine::chardef::Sprite;

    fn fighter(win: &str, tall: f32) -> CharDef {
        let mut d = CharDef::empty("probe");
        d.anims = ume_formats::air::parse_air(&format!(
            "[Begin Action 0]\n0,0,0,0,5\n[Begin Action 181]\n{win}"
        ));
        for (key, height) in [((0, 0), 161.0), ((181, 0), tall)] {
            d.sprites.insert(
                key,
                Sprite {
                    image: None,
                    width: 90.0,
                    height,
                    axis_x: 45.0,
                    axis_y: height,
                    scale: 1.0,
                },
            );
        }
        d
    }

    #[test]
    fn a_win_pose_that_shows_only_a_prop_gives_way_to_the_stance() {
        assert_eq!(drawable(&fighter("181,0,0,0,8\n", 87.0), WIN), 0);
        assert_eq!(drawable(&fighter("181,0,0,0,8\n", 130.0), WIN), WIN);
    }

    #[test]
    fn a_win_pose_that_is_mostly_blank_gives_way_to_the_stance() {
        assert_eq!(
            drawable(
                &fighter("181,0,0,0,8\n-1,-1,0,0,8\n-1,-1,0,0,-1\n", 130.0),
                WIN
            ),
            0
        );
        assert_eq!(drawable(&fighter("", 130.0), WIN), 0);
    }

    #[test]
    fn other_poses_are_left_as_they_are() {
        assert_eq!(drawable(&fighter("181,0,0,0,8\n", 87.0), -2000), -2000);
    }
}

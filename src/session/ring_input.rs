use super::street_input;
use crate::controls::Controls;
use crate::ring3d::Stage;
use ume_engine::input::k;
use ume_engine::matchs::Match;

const STEER: u32 = k::U | k::D | k::L | k::R;
const SHOULDERS: [(u32, u32); 4] = [
    (k::SLOT1, k::GUARD),
    (k::SLOT2, k::TAG),
    (k::SLOT3, k::LANE_DOWN),
    (k::SLOT4, k::LANE_UP),
];

#[derive(Clone, Copy)]
struct Sight {
    side_view: bool,
    turned: f32,
    forward: f32,
}

fn shoulders(raw: u32, pad: u32) -> u32 {
    let held = SHOULDERS.into_iter().filter(|(slot, _)| pad & slot != 0);
    held.fold(raw & !(pad & k::SLOT_MASK), |bits, (_, means)| bits | means)
}

fn steer(raw: u32, sight: Sight, facing: f32) -> u32 {
    let along = |plus: bool| if plus { k::R } else { k::L };
    let across = |plus: bool| if plus { k::LANE_DOWN } else { k::LANE_UP };
    let (turned, forward) = (sight.turned > 0.0, sight.forward > 0.0);
    let (up, right) = if sight.side_view {
        (across(!turned), along(turned))
    } else {
        (along(forward), across(forward))
    };
    let (down, left) = if sight.side_view {
        (across(turned), along(!turned))
    } else {
        (along(!forward), across(!forward))
    };
    let mut out = raw & !(STEER | k::LANE_MASK | k::GUARD | k::TAG);
    for (bit, means) in [
        (k::U, up),
        (k::D, down),
        (k::L, left),
        (k::R, right),
        (k::LANE_UP, k::JUMP),
        (k::LANE_DOWN, k::DODGE),
        (k::GUARD, along(facing < 0.0)),
    ] {
        if raw & bit != 0 {
            out |= means;
        }
    }
    if sight.side_view {
        out |= raw & (k::U | k::D) | k::MOTION;
    }
    out
}

pub(super) fn read(
    m: &Match,
    stage: &mut Stage,
    c: &mut Controls,
    pilot: (usize, usize),
    duo: bool,
) -> u32 {
    let (slot, fighter) = pilot;
    super::driver::follow(c, slot, m.fighters[fighter].id);
    let script = c.touch.macro_q[slot.min(1)].front().copied();
    let raw = c.player_bits(slot, duo);
    if m.ring3d.is_none() && !m.lanes.active {
        return raw;
    }
    if let Some(script) = script {
        return script | k::MOTION;
    }
    let raw = shoulders(raw, c.pad_info.get(slot).map_or(0, |pad| pad.bits));
    if m.lanes.active {
        return street_input::steer(raw);
    }
    if stage.camera_pressed(raw & k::TAG != 0, slot) {
        stage.swap_camera();
    }
    let forward = m
        .roots()
        .find(|f| f.side == stage.hero())
        .map_or(1.0, |f| f.facing);
    steer(
        raw,
        Sight {
            side_view: stage.side_view(),
            turned: stage.turned(),
            forward,
        },
        m.fighters[fighter].facing,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const BEHIND: Sight = Sight {
        side_view: false,
        turned: 1.0,
        forward: 1.0,
    };
    const SIDE: Sight = Sight {
        side_view: true,
        turned: 1.0,
        forward: 1.0,
    };

    #[test]
    fn from_behind_up_closes_in_and_the_sides_circle() {
        assert_eq!(steer(k::U | k::X, BEHIND, 1.0), k::R | k::X);
        assert_eq!(steer(k::R, BEHIND, 1.0), k::LANE_DOWN);
        let crossed = Sight {
            forward: -1.0,
            ..BEHIND
        };
        assert_eq!(steer(k::U, crossed, -1.0), k::L);
        assert_eq!(steer(k::R, crossed, -1.0), k::LANE_UP);
    }

    #[test]
    fn the_second_player_steers_by_the_same_screen() {
        assert_eq!(steer(k::U, BEHIND, -1.0), k::R);
        assert_eq!(steer(k::GUARD, BEHIND, -1.0), k::R);
        assert_eq!(steer(k::GUARD, BEHIND, 1.0), k::L);
    }

    #[test]
    fn from_the_side_the_arrows_still_make_motions_without_jumping() {
        assert_eq!(
            steer(k::D | k::R, SIDE, 1.0),
            k::LANE_DOWN | k::R | k::D | k::MOTION
        );
        let mirrored = Sight {
            turned: -1.0,
            ..SIDE
        };
        assert_eq!(
            steer(k::U | k::R, mirrored, 1.0),
            k::LANE_DOWN | k::L | k::U | k::MOTION
        );
    }

    #[test]
    fn pad_shoulders_defend_and_dodge_while_number_keys_stay_shortcuts() {
        assert_eq!(
            shoulders(k::SLOT1 | k::SLOT3 | k::X, k::SLOT1 | k::SLOT3),
            k::GUARD | k::LANE_DOWN | k::X
        );
        assert_eq!(shoulders(k::SLOT1, 0), k::SLOT1);
    }

    #[test]
    fn jump_and_dodge_have_their_own_keys_in_both_cameras() {
        for sight in [BEHIND, SIDE] {
            assert_eq!(
                steer(k::LANE_UP | k::LANE_DOWN, sight, 1.0) & k::RING_MASK & !k::MOTION,
                k::JUMP | k::DODGE
            );
        }
    }
}

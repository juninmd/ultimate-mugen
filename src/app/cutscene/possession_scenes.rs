use super::*;
use crate::app::cutscene::possession::{CHALLENGER, POSSESSION, TOGETHER};

const LEFT: Spot = spot(400.0, FLOOR, 330.0);
const RIGHT: Spot = spot(880.0, FLOOR, 340.0);

pub(super) fn possession(beat: &Beat, set: &Set) -> Shot {
    let [moon, sun, _] = set.arena;
    match beat.kind {
        POSSESSION => taken(beat, moon, sun),
        CHALLENGER => rescue(beat, moon),
        TOGETHER => together(beat, moon, sun),
        _ => freed(beat, sun),
    }
}

fn shade_close(plate: &'static str, pose: i32) -> Shot {
    shot(
        plate,
        view(720.0, 330.0, 1.45),
        view(760.0, 330.0, 1.62),
        7.0,
        vec![actor(Role::Shade, pose, spot(870.0, 616.0, 430.0))],
    )
}

fn taken(beat: &Beat, moon: &'static str, sun: &'static str) -> Shot {
    let fallen = actor(Role::Boss, KNEEL, RIGHT).held();
    match beat.page {
        0 => shot(
            moon,
            view(560.0, 380.0, 1.1),
            view(790.0, 440.0, 1.6),
            8.0,
            with_ally(
                vec![fallen, actor(Role::Hero, IDLE, LEFT)],
                beat,
                spot(205.0, FLOOR - 10.0, 315.0),
            ),
        ),
        1 => shot(
            moon,
            view(820.0, 440.0, 1.7),
            view(850.0, 455.0, 1.9),
            7.0,
            vec![fallen],
        ),
        2 => shot(
            moon,
            view(560.0, 330.0, 1.45),
            view(520.0, 330.0, 1.62),
            7.0,
            vec![actor(Role::Hero, REEL, spot(410.0, 612.0, 420.0)).held()],
        ),
        3 => {
            let stolen = actor(Role::Shade, POWER, spot(640.0, FLOOR - 16.0, 360.0))
                .turned()
                .shadowed()
                .held();
            shot(
                moon,
                view(640.0, 330.0, 1.7),
                view(640.0, 380.0, 1.0),
                4.0,
                vec![stolen],
            )
            .into(sun)
            .with(Effect::Awaken)
            .titled()
        }
        _ => {
            let cast = vec![
                actor(Role::Boss, TAUNT, spot(900.0, FLOOR - 14.0, 370.0)),
                actor(Role::Shade, IDLE, spot(560.0, FLOOR, 340.0)),
            ];
            shot(
                sun,
                view(700.0, 390.0, 1.3),
                view(660.0, 370.0, 1.05),
                6.0,
                cast,
            )
        }
    }
}

fn rescue(beat: &Beat, moon: &'static str) -> Shot {
    match beat.page {
        0 => {
            let champion =
                actor(Role::Hero, IDLE, LEFT).from(WALK, spot(-120.0, FLOOR, 330.0), 2.6);
            shot(
                moon,
                view(640.0, 360.0, 1.0),
                view(600.0, 400.0, 1.2),
                6.0,
                vec![actor(Role::Shade, IDLE, RIGHT), champion],
            )
            .titled()
        }
        1 => hero_close(moon, IDLE),
        _ => shade_close(moon, TAUNT),
    }
}

fn together(beat: &Beat, moon: &'static str, sun: &'static str) -> Shot {
    match beat.page {
        0 => shot(
            moon,
            view(560.0, 380.0, 1.1),
            view(790.0, 440.0, 1.6),
            7.0,
            vec![
                actor(Role::Shade, KNEEL, RIGHT).held(),
                actor(Role::Hero, IDLE, LEFT),
            ],
        ),
        1 => shot(
            moon,
            view(640.0, 330.0, 1.7),
            view(640.0, 380.0, 1.0),
            4.0,
            vec![actor(Role::Boss, POWER, spot(640.0, FLOOR - 16.0, 370.0)).held()],
        )
        .into(sun)
        .with(Effect::Awaken)
        .titled(),
        2 => hero_close(sun, IDLE),
        3 => shade_close(sun, POWER),
        _ => {
            let cast = vec![
                actor(Role::Boss, TAUNT, spot(1010.0, FLOOR - 12.0, 355.0)),
                actor(Role::Shade, IDLE, spot(760.0, FLOOR, 335.0)),
                actor(Role::Hero, IDLE, spot(360.0, FLOOR, 330.0)),
            ];
            shot(
                sun,
                view(640.0, 380.0, 1.28),
                view(640.0, 360.0, 1.0),
                5.0,
                with_ally(cast, beat, spot(170.0, FLOOR - 10.0, 315.0)),
            )
        }
    }
}

fn freed(beat: &Beat, sun: &'static str) -> Shot {
    match beat.page {
        0 => shot(
            sun,
            view(640.0, 360.0, 1.0),
            view(640.0, 440.0, 1.55),
            7.0,
            vec![actor(Role::Hero, KNEEL, spot(640.0, FLOOR, 330.0)).held()],
        )
        .with(Effect::Dawn)
        .titled(),
        1 => {
            let cast = vec![
                actor(Role::Rival, IDLE, spot(330.0, FLOOR, 325.0)),
                actor(Role::Hero, IDLE, spot(660.0, FLOOR, 330.0)).turned(),
            ];
            shot(
                sun,
                view(560.0, 420.0, 1.2),
                view(480.0, 440.0, 1.45),
                6.0,
                cast,
            )
        }
        _ => face_off(sun, IDLE, beat),
    }
}

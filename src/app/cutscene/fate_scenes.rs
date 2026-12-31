use super::*;
use crate::app::cutscene::fate::*;

pub(super) fn fate(beat: &Beat, set: &Set) -> Shot {
    match beat.kind {
        VERDICT | SPARED | SEIZED => verdict(beat, set),
        ANSWER | PROVOKED | RESPECTED | SILENT => answer(beat, set),
        FORK => fork(set),
        PACT | SOLD | REFUSED => pact(beat, set),
        THRONE | CROWNED => throne(beat, set),
        SHATTERED => shattered(beat, set),
        _ => usurper(beat, set),
    }
}

const NEAR: f32 = 560.0;

fn beaten(x: f32) -> Actor {
    actor(Role::Rival, KNEEL, spot(x, NEAR, 300.0))
        .held()
        .turned()
}

fn verdict(beat: &Beat, set: &Set) -> Shot {
    match (beat.kind, beat.page) {
        (VERDICT, _) => {
            let cast = vec![
                beaten(500.0),
                actor(Role::Hero, IDLE, spot(205.0, NEAR, 310.0)).from(
                    WALK,
                    spot(-140.0, NEAR, 310.0),
                    1.4,
                ),
            ];
            shot(
                set.wide,
                view(640.0, 360.0, 1.0),
                view(560.0, 390.0, 1.12),
                9.0,
                cast,
            )
        }
        (SPARED, 0) => shot(
            set.wide,
            view(560.0, 390.0, 1.12),
            view(520.0, 420.0, 1.3),
            6.0,
            vec![
                beaten(640.0),
                actor(Role::Hero, IDLE, spot(410.0, NEAR, 310.0)).from(
                    WALK,
                    spot(205.0, NEAR, 310.0),
                    1.6,
                ),
            ],
        ),
        (SPARED, _) => shot(
            set.wide,
            view(560.0, 330.0, 1.45),
            view(520.0, 330.0, 1.62),
            6.0,
            vec![actor(Role::Rival, IDLE, spot(410.0, 612.0, 420.0))],
        )
        .titled(),
        (_, 0) => shot(
            set.wide,
            view(560.0, 400.0, 1.2),
            view(560.0, 420.0, 1.35),
            6.0,
            vec![
                beaten(640.0),
                actor(Role::Hero, POWER, spot(400.0, NEAR, 310.0)).held(),
            ],
        )
        .with(Effect::Rush),
        _ => shot(
            set.wide,
            view(640.0, 330.0, 1.7),
            view(640.0, 380.0, 1.0),
            4.0,
            vec![actor(Role::Hero, POWER, spot(640.0, GROUND, 350.0)).held()],
        )
        .with(Effect::Awaken)
        .titled(),
    }
}

fn answer(beat: &Beat, set: &Set) -> Shot {
    let arena = set.arena[0];
    match (beat.kind, beat.page) {
        (ANSWER, _) => {
            let rival = actor(Role::Boss, TAUNT, spot(500.0, FLOOR + 40.0, 360.0));
            shot(
                arena,
                view(640.0, 400.0, 1.0),
                view(560.0, 410.0, 1.14),
                9.0,
                vec![
                    rival,
                    actor(Role::Hero, IDLE, spot(190.0, FLOOR + 40.0, 330.0)),
                ],
            )
        }
        (PROVOKED, 0) => hero_close(arena, TAUNT),
        (PROVOKED, _) => boss_close(arena, POWER).with(Effect::Rush),
        (RESPECTED, 0) => hero_close(arena, IDLE),
        (RESPECTED, _) => face_off(arena, IDLE, beat),
        (_, 0) => shot(
            arena,
            view(420.0, 400.0, 1.5),
            view(640.0, 390.0, 1.2),
            6.0,
            vec![
                actor(Role::Boss, IDLE, spot(910.0, FLOOR, 350.0)),
                actor(Role::Hero, WALK, spot(560.0, FLOOR, 330.0)).from(
                    WALK,
                    spot(180.0, FLOOR, 330.0),
                    6.0,
                ),
            ],
        ),
        _ => boss_close(arena, IDLE),
    }
}

fn fork(set: &Set) -> Shot {
    let [near, far] = set.path.map(|[x, y, h]| spot(x, y, h));
    shot(
        set.wide,
        view(near.x, 440.0, 1.5),
        view(far.x, 380.0, 1.15),
        9.0,
        vec![actor(
            Role::Hero,
            IDLE,
            spot(near.x - 120.0, near.y + 40.0, near.h * 1.5),
        )],
    )
}

fn pact(beat: &Beat, set: &Set) -> Shot {
    let looming = |x| actor(Role::Boss, IDLE, spot(x, 606.0, 470.0)).shadowed();
    match (beat.kind, beat.page) {
        (PACT, _) => shot(
            set.close,
            view(640.0, 400.0, 1.0),
            view(560.0, 400.0, 1.16),
            9.0,
            vec![
                looming(500.0),
                actor(Role::Hero, IDLE, spot(200.0, GROUND, 290.0)),
            ],
        ),
        (SOLD, 0) => shot(
            set.close,
            view(720.0, 330.0, 1.3),
            view(760.0, 330.0, 1.55),
            6.0,
            vec![looming(800.0)],
        ),
        (SOLD, _) => shot(
            set.close,
            view(640.0, 330.0, 1.7),
            view(640.0, 380.0, 1.0),
            4.0,
            vec![actor(Role::Hero, POWER, spot(640.0, GROUND, 350.0)).held()],
        )
        .with(Effect::Awaken)
        .titled(),
        (_, 0) => hero_close(set.close, IDLE),
        _ => shot(
            set.close,
            view(720.0, 340.0, 1.1),
            view(760.0, 330.0, 1.4),
            7.0,
            vec![looming(800.0)],
        ),
    }
}

fn throne(beat: &Beat, set: &Set) -> Shot {
    let seat = spot(650.0, 580.0, 330.0);
    match (beat.kind, beat.page) {
        (THRONE, _) => {
            let fallen = actor(Role::Boss, KNEEL, spot(180.0, GROUND, 330.0))
                .held()
                .turned();
            shot(
                set.close,
                view(640.0, 360.0, 1.0),
                view(600.0, 340.0, 1.12),
                9.0,
                vec![
                    fallen,
                    actor(Role::Hero, IDLE, spot(480.0, 612.0, 320.0)).from(
                        WALK,
                        spot(260.0, GROUND, 340.0),
                        2.2,
                    ),
                ],
            )
        }
        (_, 0) => shot(
            set.close,
            view(420.0, 430.0, 1.4),
            view(640.0, 380.0, 1.15),
            6.0,
            vec![actor(Role::Hero, IDLE, seat).from(WALK, spot(240.0, GROUND, 350.0), 4.0)],
        ),
        (_, 1) => hero_close(set.close, IDLE),
        _ => shot(
            set.close,
            view(650.0, 330.0, 1.9),
            view(640.0, 360.0, 1.0),
            9.0,
            vec![actor(Role::Hero, IDLE, seat).shadowed()],
        )
        .titled(),
    }
}

fn shattered(beat: &Beat, set: &Set) -> Shot {
    let homeward = |role, x: f32, h: f32| {
        actor(role, IDLE, spot(x, GROUND, h)).from(WALK, spot(x - 420.0, GROUND, h), 4.5)
    };
    match (beat.page, beat.who) {
        (0, _) => {
            let hero = actor(Role::Hero, STRIKE, spot(600.0, 600.0, 340.0)).from(
                DASH,
                spot(-60.0, GROUND, 340.0),
                0.5,
            );
            shot(
                set.close,
                view(560.0, 400.0, 1.15),
                view(680.0, 380.0, 1.4),
                2.0,
                vec![hero],
            )
            .with(Effect::Shards)
        }
        (1, 0) => shot(
            set.dawn,
            view(500.0, 460.0, 1.5),
            view(640.0, 420.0, 1.1),
            9.0,
            vec![homeward(Role::Hero, 640.0, 320.0)],
        )
        .with(Effect::Dawn)
        .titled(),
        (1, _) => shot(
            set.dawn,
            view(560.0, 330.0, 1.45),
            view(520.0, 330.0, 1.6),
            6.0,
            vec![actor(Role::Rival, WIN, spot(410.0, 612.0, 420.0)).held()],
        )
        .with(Effect::Dawn),
        _ => {
            let cast = vec![
                homeward(Role::Ally, 330.0, 305.0),
                homeward(Role::Rival, 900.0, 305.0),
                homeward(Role::Hero, 620.0, 325.0),
            ];
            shot(
                set.dawn,
                view(560.0, 450.0, 1.35),
                view(640.0, 420.0, 1.05),
                9.0,
                cast,
            )
            .with(Effect::Dawn)
            .titled()
        }
    }
}

fn usurper(beat: &Beat, set: &Set) -> Shot {
    let hall = set.arena[0];
    let shade = |pose| actor(Role::Shade, pose, spot(870.0, 616.0, 440.0));
    match (beat.kind, beat.page) {
        (USURPER, 0) => shot(
            set.close,
            view(640.0, 330.0, 1.8),
            view(640.0, 370.0, 1.05),
            7.0,
            vec![actor(Role::Shade, IDLE, spot(650.0, 580.0, 330.0))],
        )
        .titled(),
        (USURPER, 1) => shot(
            hall,
            view(720.0, 330.0, 1.45),
            view(760.0, 330.0, 1.62),
            7.0,
            vec![shade(IDLE)],
        ),
        (USURPER, 2) => hero_close(hall, IDLE),
        (USURPER, _) => {
            let cast = vec![
                actor(Role::Hero, STRIKE, spot(520.0, FLOOR, 330.0)).from(
                    DASH,
                    spot(120.0, FLOOR, 330.0),
                    0.45,
                ),
                actor(Role::Shade, STRIKE, spot(780.0, FLOOR, 330.0)).from(
                    DASH,
                    spot(1160.0, FLOOR, 330.0),
                    0.45,
                ),
            ];
            shot(
                hall,
                view(640.0, 420.0, 1.35),
                view(640.0, 400.0, 1.12),
                6.0,
                cast,
            )
            .with(Effect::Clash)
        }
        (_, 0) => shot(
            hall,
            view(760.0, 420.0, 1.3),
            view(820.0, 440.0, 1.6),
            7.0,
            vec![actor(Role::Shade, KNEEL, spot(860.0, FLOOR, 340.0)).held()],
        ),
        _ => shot(
            hall,
            view(700.0, 400.0, 1.3),
            view(560.0, 390.0, 1.05),
            8.0,
            vec![actor(Role::Shade, IDLE, spot(300.0, FLOOR, 320.0)).from(
                WALK,
                spot(820.0, FLOOR, 330.0),
                7.0,
            )],
        )
        .with(Effect::Shards)
        .titled(),
    }
}

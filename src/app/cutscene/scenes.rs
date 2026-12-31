use super::*;

const AWAY: Spot = spot(205.0, FLOOR - 10.0, 315.0);

pub(super) fn prologue(beat: &Beat, set: &Set) -> Shot {
    let [near, far] = set.path.map(|[x, y, h]| spot(x, y, h));
    match beat.page {
        0 => shot(
            set.wide,
            view(640.0, 250.0, 1.35),
            view(640.0, 360.0, 1.0),
            9.0,
            vec![],
        )
        .titled(),
        1 => shot(
            set.close,
            view(640.0, 220.0, 1.55),
            view(640.0, 400.0, 1.12),
            6.0,
            vec![actor(Role::Boss, IDLE, spot(905.0, 580.0, 330.0)).shadowed()],
        ),
        2 => shot(
            set.wide,
            view(far.x, 430.0, 1.9),
            view(near.x, 450.0, 1.8),
            6.0,
            vec![actor(Role::Hero, IDLE, near).from(WALK, far, 4.0)],
        ),
        _ => hero_close(set.wide, IDLE),
    }
}

pub(super) fn before_the_boss(beat: &Beat, set: &Set) -> Shot {
    let [near, far] = set.path.map(|[x, y, h]| spot(x, y, h));
    match (beat.who, beat.turn) {
        (0, _) => shot(
            set.wide,
            view(640.0, 360.0, 1.0),
            view(far.x, 400.0, 1.4),
            8.0,
            vec![actor(Role::Hero, IDLE, far).from(WALK, near, 7.0)],
        )
        .titled(),
        (2, 0) => shot(
            set.close,
            view(640.0, 180.0, 1.6),
            view(640.0, 400.0, 1.15),
            4.0,
            vec![actor(Role::Boss, INTRO, spot(650.0, 580.0, 340.0)).held()],
        ),
        (2, _) if beat.page + 1 == beat.pages => face_off(set.arena[0], TAUNT, beat),
        (2, _) => boss_close(set.arena[0], TAUNT),
        _ => hero_close(
            if beat.turn == 0 {
                set.wide
            } else {
                set.arena[0]
            },
            IDLE,
        ),
    }
}

pub(super) fn first_awakening(beat: &Beat, set: &Set) -> Shot {
    let [moon, sun, _] = set.arena;
    let hurt = actor(Role::Boss, KNEEL, spot(880.0, FLOOR, 350.0)).held();
    match beat.page {
        0 => {
            let cast = vec![hurt, actor(Role::Hero, IDLE, spot(400.0, FLOOR, 330.0))];
            shot(
                moon,
                view(560.0, 380.0, 1.1),
                view(790.0, 440.0, 1.6),
                8.0,
                with_ally(cast, beat, AWAY),
            )
        }
        1 => shot(
            moon,
            view(820.0, 440.0, 1.7),
            view(850.0, 455.0, 1.9),
            7.0,
            vec![hurt],
        ),
        2 => shot(
            moon,
            view(640.0, 230.0, 1.25),
            view(640.0, 210.0, 1.75),
            7.0,
            vec![],
        )
        .into(sun)
        .with(Effect::Awaken),
        3 => shot(
            sun,
            view(640.0, 330.0, 1.7),
            view(640.0, 380.0, 1.0),
            4.0,
            vec![actor(Role::Boss, POWER, spot(640.0, FLOOR - 16.0, 370.0)).held()],
        )
        .with(Effect::Awaken)
        .titled(),
        4 => hero_close(sun, IDLE),
        _ => face_off(sun, TAUNT, beat),
    }
}

pub(super) fn last_awakening(beat: &Beat, set: &Set) -> Shot {
    let [_, sun, void] = set.arena;
    match beat.page {
        0 => {
            let cast = vec![
                actor(Role::Hero, STRIKE, spot(520.0, FLOOR, 330.0)).from(
                    DASH,
                    spot(120.0, FLOOR, 330.0),
                    0.45,
                ),
                actor(Role::Boss, STRIKE, spot(780.0, FLOOR, 350.0)).from(
                    DASH,
                    spot(1160.0, FLOOR, 350.0),
                    0.45,
                ),
            ];
            shot(
                sun,
                view(640.0, 420.0, 1.35),
                view(640.0, 400.0, 1.12),
                6.0,
                cast,
            )
            .with(Effect::Clash)
        }
        1 => hero_close(sun, STRIKE).with(Effect::Rush),
        2 => boss_close(sun, IDLE),
        3 => shot(
            sun,
            view(640.0, 220.0, 1.25),
            view(640.0, 200.0, 1.8),
            7.0,
            vec![],
        )
        .into(void)
        .with(Effect::Awaken),
        4 => shot(
            void,
            view(640.0, 310.0, 1.7),
            view(640.0, 360.0, 1.0),
            4.0,
            vec![actor(Role::Boss, POWER, spot(640.0, FLOOR - 50.0, 380.0)).held()],
        )
        .with(Effect::Awaken)
        .titled(),
        _ => face_off(void, IDLE, beat),
    }
}

pub(super) fn last_trial(beat: &Beat, set: &Set) -> Shot {
    let [_, void, eye] = set.arena;
    let fallen = actor(Role::Boss, KNEEL, spot(860.0, FLOOR, 350.0)).held();
    match beat.page {
        0 => {
            let cast = vec![fallen, actor(Role::Hero, IDLE, spot(400.0, FLOOR, 330.0))];
            shot(
                void,
                view(560.0, 380.0, 1.1),
                view(780.0, 430.0, 1.55),
                8.0,
                with_ally(cast, beat, AWAY),
            )
        }
        1 => shot(
            void,
            view(800.0, 440.0, 1.6),
            view(840.0, 455.0, 1.9),
            7.0,
            vec![fallen],
        ),
        2 => shot(
            void,
            view(640.0, 230.0, 1.2),
            view(640.0, 200.0, 1.7),
            7.0,
            vec![],
        )
        .into(eye)
        .with(Effect::Awaken),
        3 => shot(
            eye,
            view(640.0, 300.0, 1.7),
            view(640.0, 360.0, 1.0),
            4.0,
            vec![actor(Role::Boss, POWER, spot(640.0, FLOOR - 60.0, 380.0)).held()],
        )
        .with(Effect::Awaken)
        .titled(),
        4 => hero_close(eye, IDLE),
        5 => shot(
            eye,
            view(300.0, 430.0, 1.6),
            view(960.0, 430.0, 1.5),
            9.0,
            vec![],
        ),
        _ => face_off(eye, TAUNT, beat),
    }
}

const FAR_THRONE: Spot = spot(640.0, 354.0, 82.0);

pub(super) fn audience(beat: &Beat, set: &Set) -> Shot {
    let [hall, _, court] = set.arena;
    let kneels = actor(Role::Boss, KNEEL, spot(860.0, FLOOR, 350.0)).held();
    let seated = actor(Role::Boss, SIT, FAR_THRONE);
    match beat.page {
        0 => {
            let cast = vec![kneels, actor(Role::Hero, IDLE, spot(400.0, FLOOR, 330.0))];
            shot(
                hall,
                view(560.0, 380.0, 1.1),
                view(780.0, 430.0, 1.55),
                8.0,
                with_ally(cast, beat, AWAY),
            )
        }
        1 => shot(
            hall,
            view(760.0, 330.0, 1.45),
            view(800.0, 330.0, 1.7),
            6.0,
            vec![actor(Role::Boss, TAUNT, spot(870.0, 616.0, 440.0))],
        ),
        2 => shot(
            court,
            view(640.0, 280.0, 2.1),
            view(640.0, 360.0, 1.0),
            6.0,
            vec![seated],
        )
        .with(Effect::Awaken)
        .titled(),
        3 => shot(
            court,
            view(640.0, 300.0, 1.2),
            view(640.0, 262.0, 2.2),
            7.0,
            vec![seated],
        ),
        4 => {
            let mut close = hero_close(court, IDLE);
            close.cast.insert(0, seated);
            close
        }
        5 => shot(
            court,
            view(420.0, 300.0, 1.5),
            view(860.0, 300.0, 1.5),
            9.0,
            vec![seated],
        ),
        _ => {
            let cast = vec![seated, actor(Role::Hero, IDLE, spot(400.0, FLOOR, 330.0))];
            shot(
                court,
                view(640.0, 300.0, 1.6),
                view(640.0, 360.0, 1.0),
                5.0,
                with_ally(cast, beat, AWAY),
            )
        }
    }
}

pub(super) fn downfall(beat: &Beat, set: &Set) -> Shot {
    let arena = set.arena[2];
    let fallen = actor(Role::Boss, KNEEL, spot(860.0, FLOOR, 350.0)).held();
    match beat.page {
        0 => {
            let cast = vec![
                actor(Role::Boss, REEL, spot(860.0, FLOOR, 350.0)).held(),
                actor(Role::Hero, STRIKE, spot(660.0, FLOOR, 330.0)).from(
                    DASH,
                    spot(-80.0, FLOOR, 330.0),
                    0.55,
                ),
            ];
            shot(
                arena,
                view(560.0, 390.0, 1.15),
                view(740.0, 425.0, 1.45),
                1.2,
                cast,
            )
            .with(Effect::Strike)
        }
        1 => hero_close(arena, STRIKE).with(Effect::Rush),
        2 => shot(
            arena,
            view(800.0, 420.0, 1.5),
            view(840.0, 455.0, 1.8),
            7.0,
            vec![fallen],
        ),
        3 => shot(
            arena,
            view(840.0, 455.0, 1.8),
            view(700.0, 385.0, 1.2),
            7.0,
            vec![fallen],
        )
        .with(Effect::Shards),
        4 => shot(
            arena,
            view(640.0, 210.0, 1.7),
            view(640.0, 360.0, 1.0),
            8.0,
            vec![],
        )
        .into(set.dawn)
        .with(Effect::Dawn),
        _ => shot(
            set.dawn,
            view(760.0, 480.0, 1.35),
            view(800.0, 520.0, 1.6),
            8.0,
            vec![Actor {
                at: spot(860.0, GROUND, 330.0),
                ..fallen
            }],
        )
        .with(Effect::Dawn),
    }
}

pub(super) fn ending(beat: &Beat, set: &Set) -> Shot {
    let [near, far] = set.path.map(|[x, y, h]| spot(x, y, h));
    match (beat.who, beat.page) {
        (2, _) => {
            let cast = vec![
                actor(Role::Boss, REACH, spot(850.0, GROUND, 340.0)).held(),
                actor(Role::Hero, IDLE, spot(420.0, GROUND, 320.0)),
            ];
            shot(
                set.dawn,
                view(700.0, 460.0, 1.2),
                view(790.0, 520.0, 1.6),
                8.0,
                cast,
            )
            .with(Effect::Dawn)
        }
        (1, _) => hero_close(set.dawn, WIN).with(Effect::Dawn),
        (_, 2) => shot(
            set.dawn,
            view(640.0, 200.0, 1.5),
            view(640.0, 360.0, 1.0),
            9.0,
            vec![],
        )
        .with(Effect::Dawn)
        .titled(),
        _ => {
            let hero = actor(Role::Hero, IDLE, near).from(WALK, far, 8.0);
            let hero = if far.x > near.x { hero.turned() } else { hero };
            let mut cast = vec![hero];
            if beat.ally {
                let beside = |s: Spot| spot(s.x + s.h * 0.55, s.y - s.h * 0.06, s.h);
                cast.insert(
                    0,
                    Actor {
                        role: Role::Ally,
                        travel: Some((WALK, beside(far), 8.0)),
                        at: beside(near),
                        ..hero
                    },
                );
            }
            shot(
                set.dawn,
                view(far.x, 440.0, 2.0),
                view(near.x, 420.0, 1.3),
                9.0,
                cast,
            )
            .with(Effect::Dawn)
        }
    }
}

pub(super) fn rival(beat: &Beat, set: &Set) -> Shot {
    if beat.page == 0 || beat.page >= beat.pages - 1 {
        face_off(set.arena[0], IDLE, beat)
    } else if beat.who == 2 {
        boss_close(set.arena[0], TAUNT)
    } else {
        hero_close(set.arena[0], IDLE)
    }
}

pub(super) fn reinforcement(beat: &Beat, set: &Set) -> Shot {
    match beat.page {
        0 => {
            let ally = actor(Role::Ally, IDLE, spot(330.0, GROUND, 315.0)).from(
                WALK,
                spot(-120.0, GROUND, 315.0),
                2.6,
            );
            let hero = actor(Role::Hero, IDLE, spot(640.0, GROUND, 330.0)).turned();
            shot(
                set.wide,
                view(560.0, 440.0, 1.1),
                view(470.0, 490.0, 1.35),
                5.0,
                vec![ally, hero],
            )
            .titled()
        }
        1 => shot(
            set.wide,
            view(560.0, 330.0, 1.45),
            view(520.0, 330.0, 1.62),
            6.0,
            vec![actor(Role::Ally, IDLE, spot(410.0, 580.0, 420.0))],
        ),
        _ => {
            let boss = actor(Role::Boss, IDLE, spot(1010.0, FLOOR, 350.0)).shadowed();
            let cast = vec![
                actor(Role::Ally, IDLE, spot(230.0, FLOOR - 10.0, 315.0)),
                actor(Role::Hero, IDLE, spot(470.0, FLOOR, 330.0)),
                boss,
            ];
            shot(
                set.arena[0],
                view(520.0, 400.0, 1.35),
                view(640.0, 360.0, 1.0),
                5.0,
                cast,
            )
        }
    }
}

use super::*;
use crate::app::cutscene::interlude::{DAWN, EVE, NIGHTMARE, RISE, WATCH};

pub(super) fn interlude(beat: &Beat, set: &Set) -> Shot {
    match beat.kind {
        WATCH => throne(beat, set),
        NIGHTMARE => nightmare(beat, set.arena[2]),
        DAWN => dawn(beat, set.arena[2], set.dawn),
        EVE => eve(beat, set),
        RISE => rise(beat, set.arena[0]),
        _ => next_throne(beat, set),
    }
}

fn enthroned(set: &Set) -> Shot {
    let boss = actor(Role::Boss, IDLE, spot(870.0, 616.0, 440.0)).shadowed();
    shot(
        set.close,
        view(740.0, 330.0, 1.3),
        view(790.0, 330.0, 1.55),
        7.0,
        vec![boss],
    )
}

fn throne(beat: &Beat, set: &Set) -> Shot {
    let [near, far] = set.path.map(|[x, y, h]| spot(x, y, h));
    match beat.page {
        0 => {
            let boss = actor(Role::Boss, IDLE, spot(905.0, 580.0, 330.0)).shadowed();
            shot(
                set.close,
                view(905.0, 420.0, 1.9),
                view(640.0, 380.0, 1.05),
                8.0,
                vec![boss],
            )
            .titled()
        }
        1 => {
            let boss = actor(Role::Boss, IDLE, spot(905.0, 570.0, 360.0)).shadowed();
            let kneeling = actor(Role::Rival, KNEEL, spot(420.0, 606.0, 320.0)).held();
            shot(
                set.close,
                view(640.0, 400.0, 1.05),
                view(560.0, 420.0, 1.3),
                7.0,
                vec![boss, kneeling],
            )
        }
        2 => enthroned(set),
        _ => shot(
            set.wide,
            view(near.x, 450.0, 1.9),
            view(far.x, 400.0, 1.3),
            8.0,
            vec![actor(Role::Hero, IDLE, far).from(WALK, near, 7.0)],
        ),
    }
}

fn nightmare(beat: &Beat, arena: &'static str) -> Shot {
    match beat.page {
        0 => shot(
            arena,
            view(640.0, 360.0, 1.0),
            view(640.0, 440.0, 1.5),
            8.0,
            vec![actor(Role::Hero, IDLE, spot(640.0, FLOOR, 270.0))],
        )
        .titled(),
        1 => shot(
            arena,
            view(720.0, 330.0, 1.45),
            view(760.0, 330.0, 1.62),
            7.0,
            vec![actor(Role::Shade, IDLE, spot(870.0, 616.0, 440.0)).shadowed()],
        ),
        2 => hero_close(arena, IDLE),
        _ => {
            let cast = vec![
                actor(Role::Hero, STRIKE, spot(520.0, FLOOR, 330.0)).from(
                    DASH,
                    spot(120.0, FLOOR, 330.0),
                    0.45,
                ),
                actor(Role::Shade, STRIKE, spot(780.0, FLOOR, 330.0))
                    .from(DASH, spot(1160.0, FLOOR, 330.0), 0.45)
                    .shadowed(),
            ];
            shot(
                arena,
                view(640.0, 420.0, 1.35),
                view(640.0, 400.0, 1.12),
                6.0,
                cast,
            )
            .with(Effect::Clash)
        }
    }
}

fn dawn(beat: &Beat, arena: &'static str, morning: &'static str) -> Shot {
    let fallen = actor(Role::Shade, KNEEL, spot(850.0, FLOOR, 330.0)).held();
    match beat.page {
        0 => shot(
            arena,
            view(640.0, 360.0, 1.0),
            view(760.0, 440.0, 1.45),
            7.0,
            vec![actor(Role::Hero, IDLE, spot(420.0, FLOOR, 330.0)), fallen],
        )
        .with(Effect::Shards),
        1 => shot(
            arena,
            view(830.0, 430.0, 1.6),
            view(850.0, 440.0, 1.75),
            6.0,
            vec![fallen],
        ),
        _ => shot(
            morning,
            view(640.0, 500.0, 1.7),
            view(640.0, 420.0, 1.15),
            8.0,
            vec![actor(Role::Hero, KNEEL, spot(640.0, GROUND, 320.0)).held()],
        )
        .with(Effect::Dawn)
        .titled(),
    }
}

fn eve(beat: &Beat, set: &Set) -> Shot {
    let rival = |pose| actor(Role::Rival, pose, spot(330.0, GROUND, 315.0));
    let hero = actor(Role::Hero, IDLE, spot(660.0, GROUND, 330.0)).turned();
    match beat.page {
        0 => shot(
            set.wide,
            view(560.0, 440.0, 1.1),
            view(500.0, 480.0, 1.3),
            5.0,
            vec![
                rival(IDLE).from(WALK, spot(-120.0, GROUND, 315.0), 2.6),
                hero,
            ],
        )
        .titled(),
        1 => shot(
            set.wide,
            view(560.0, 330.0, 1.45),
            view(520.0, 330.0, 1.62),
            6.0,
            vec![actor(Role::Rival, IDLE, spot(410.0, 580.0, 420.0))],
        ),
        2 => {
            let boss = actor(Role::Boss, POWER, spot(870.0, FLOOR, 400.0)).shadowed();
            shot(
                set.arena[0],
                view(640.0, 360.0, 1.0),
                view(700.0, 390.0, 1.2),
                7.0,
                vec![boss, actor(Role::Rival, IDLE, spot(330.0, FLOOR, 310.0))],
            )
        }
        3 => hero_close(set.wide, IDLE),
        _ => shot(
            set.wide,
            view(500.0, 460.0, 1.35),
            view(500.0, 430.0, 1.1),
            6.0,
            vec![rival(WIN).held(), hero],
        ),
    }
}

fn rise(beat: &Beat, arena: &'static str) -> Shot {
    let down = actor(Role::Hero, KNEEL, spot(430.0, FLOOR, 330.0)).held();
    match beat.page {
        0 => shot(
            arena,
            view(640.0, 360.0, 1.0),
            view(520.0, 440.0, 1.45),
            7.0,
            vec![down, actor(Role::Boss, IDLE, spot(880.0, FLOOR, 350.0))],
        ),
        1 => boss_close(arena, TAUNT),
        2 => shot(
            arena,
            view(470.0, 430.0, 1.6),
            view(500.0, 440.0, 1.75),
            6.0,
            vec![down],
        ),
        _ => shot(
            arena,
            view(640.0, 330.0, 1.7),
            view(640.0, 380.0, 1.0),
            4.0,
            vec![actor(Role::Hero, POWER, spot(640.0, FLOOR - 16.0, 350.0)).held()],
        )
        .with(Effect::Awaken)
        .titled(),
    }
}

fn next_throne(beat: &Beat, set: &Set) -> Shot {
    match beat.page {
        0 => shot(
            set.wide,
            view(640.0, 360.0, 1.0),
            view(640.0, 300.0, 1.5),
            9.0,
            vec![],
        ),
        1 => enthroned(set),
        _ => shot(
            set.close,
            view(640.0, 180.0, 1.6),
            view(640.0, 400.0, 1.15),
            4.0,
            vec![actor(Role::Boss, INTRO, spot(650.0, 580.0, 340.0)).held()],
        )
        .with(Effect::Awaken)
        .titled(),
    }
}

use super::goku::BODY;
use super::*;
use std::sync::Arc;
use ume_engine::commands::parse_command;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::input::k;
use ume_engine::matchs::Match;

pub const HALF: f32 = 554.0 * 5.0;
pub const LIFE: f32 = 1_000_000.0;
pub const AIM: u32 = k::X | k::Y | k::PILOT;
const TELEPORT: &str = include_str!("../../../../assets/chars/scripts/goku_ssj4_ki_teleport.cns");
const GENKI_OVERLAYS: [&str; 3] = [
    include_str!("../../../../assets/chars/scripts/goku_ssj4_genki_dama.cns"),
    include_str!("../../../../assets/chars/scripts/goku_ssj4_genki_dama_sphere.cns"),
    include_str!("../../../../assets/chars/scripts/goku_ssj4_genki_dama_burst.cns"),
];
const TELEPORT_ROUTE: &str = "
[Statedef -1]

[State -1, Ki Teleport]
type = ChangeState
value = 1350
triggerall = command = \"ki_teleport\"
trigger1 = Ctrl
";

pub fn teleport_char() -> Arc<ume_engine::chardef::CharDef> {
    let mut d = mugen_char("goku", &format!("{TELEPORT_ROUTE}\n{TELEPORT}"));
    let def = Arc::get_mut(&mut d).unwrap();
    def.anims.insert(
        1300,
        anim(1300, (0..7).map(|_| frame(5, vec![], vec![HURT])).collect()),
    );
    def.commands = [
        ("ki_teleport", "/x+y"),
        ("hold_x", "/x"),
        ("hold_y", "/y"),
        ("holdfwd", "/$F"),
        ("holdback", "/$B"),
        ("holdup", "/$U"),
        ("holddown", "/$D"),
    ]
    .iter()
    .map(|(name, input)| parse_command(name, input, 1, 1))
    .collect();
    d
}

pub fn genki_char() -> Arc<ume_engine::chardef::CharDef> {
    let mut d = mugen_char("goku", &format!("{BODY}\n{}", GENKI_OVERLAYS.join("\n")));
    let def = Arc::get_mut(&mut d).unwrap();
    let sphere = [-300.0, -300.0, 300.0, 300.0];
    for (id, attack) in [
        (3100, None),
        (3101, None),
        (3110, Some(sphere)),
        (3111, None),
        (3112, None),
        (3113, None),
        (1465, None),
        (3200, None),
        (3201, None),
        (3202, None),
        (3210, None),
    ] {
        def.anims.insert(
            id,
            anim(
                id,
                vec![frame(-1, attack.into_iter().collect(), vec![HURT])],
            ),
        );
    }
    def.commands = [
        ("genki_dama", "/y+z"),
        ("genki_hold", "/y+z"),
        ("dragon_fist", "/x+z"),
        ("hold_y", "/y"),
        ("hold_z", "/z"),
        ("holddown", "/$D"),
    ]
    .iter()
    .map(|(name, input)| parse_command(name, input, 1, 1))
    .collect();
    d
}

pub fn teleport_arena(arena_bounds: bool) -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(teleport_char(), 0, 0, 1);
    m.add_player(mugen_char("foe", ""), 1, 0, 1);
    if arena_bounds {
        m.enable_power_arena();
        m.arena_half = 600.0;
    }
    (m.stage.bound_left, m.stage.bound_right) = (-600.0, 600.0);
    m.start_round();
    while m.round_state != 2 {
        m.tick(&[0, 0]);
    }
    let foe = &mut m.fighters[1];
    (
        foe.pos.x,
        foe.pos.y,
        foe.ground_level,
        foe.life,
        foe.life_max,
    ) = (80.0, 0.0, 0.0, LIFE, LIFE);
    let goku = &mut m.fighters[0];
    (
        goku.pos.x,
        goku.pos.y,
        goku.ground_level,
        goku.facing,
        goku.power,
    ) = (0.0, 0.0, 0.0, 1.0, 0.0);
    for _ in 0..40 {
        m.tick(&[0, 0]);
    }
    m
}

pub fn ghost_world(m: &Match) -> (f32, f32) {
    let shadow = m
        .explods
        .iter()
        .find(|e| e.id == 1351)
        .expect("the landing shadow exists");
    let f = &m.fighters[0];
    (
        f.pos.x + shadow.bind_off.x * f.facing,
        f.pos.y + shadow.bind_off.y,
    )
}

pub fn aim(m: &mut Match, direction: u32, ticks: usize) {
    for _ in 0..ticks {
        m.tick(&[AIM | direction, 0]);
    }
}

pub fn genki_arena(foe_at: f32) -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(genki_char(), 0, 0, 1);
    m.add_player(mugen_char("foe", ""), 1, 0, 1);
    m.enable_power_arena();
    m.arena_half = HALF;
    (m.stage.bound_left, m.stage.bound_right) = (-HALF, HALF);
    m.start_round();
    while m.round_state != 2 {
        m.tick(&[0, 0]);
    }
    let foe = &mut m.fighters[1];
    (
        foe.pos.x,
        foe.pos.y,
        foe.ground_level,
        foe.life,
        foe.life_max,
    ) = (foe_at, 0.0, 0.0, LIFE, LIFE);
    let goku = &mut m.fighters[0];
    (
        goku.pos.x,
        goku.pos.y,
        goku.ground_level,
        goku.facing,
        goku.power,
    ) = (0.0, 0.0, 0.0, 1.0, 3000.0);
    m
}

pub fn sphere(m: &Match) -> Option<&ume_engine::fighter::Fighter> {
    m.fighters
        .iter()
        .find(|f| f.is_helper && f.helper_id == 3110 && f.alive)
}

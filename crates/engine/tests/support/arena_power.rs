use super::{anim, frame, mugen_char, HURT, REACH};
use std::sync::Arc;
use ume_engine::chardef::{CharDef, FormInfo};
use ume_engine::commands::parse_command;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::input::k;
use ume_engine::matchs::Match;

const PLAYER: &str = "
[Statedef -3]
[State -3, Scale]
type = Helper
trigger1 = Time = 0 && NumHelper(999999) = 0
id = 999999
stateno = 999999
pos = 0,0
postype = p1

[Statedef 999999]
type = S
movetype = I
physics = N
anim = 0

[Statedef -1]
[State -1, Cast]
type = ChangeState
value = 1000
trigger1 = command = \"cast\" && Ctrl

[Statedef 1000]
type = S
movetype = A
physics = N
anim = 1000
ctrl = 0

[State 1000, Shot]
type = Projectile
trigger1 = Time = 1
projanim = 1001
velocity = 2,0
projremove = 0

[State 1000, Fx]
type = Explod
trigger1 = Time = 1
anim = 1001
removetime = 30
bindtime = 1

[State 1000, Helper]
type = Helper
trigger1 = Time = 1
id = 77
stateno = 1001
pos = 20,-30
postype = p1

[State 1000, End]
type = ChangeState
trigger1 = Time = 4
value = 0
ctrl = 1

[Statedef 1001]
type = S
movetype = A
physics = N
anim = 1001
ctrl = 0

[State 1001, Hit]
type = HitDef
trigger1 = Time = 0
attr = S, NP
damage = 120
hitflag = MAF
guardflag = MA

[State 1001, End]
type = DestroySelf
trigger1 = Time = 20
";

const SPAM: &str = "
[Statedef -2]
[State -2, Shot]
type = Projectile
trigger1 = 1
projanim = 0
projremovetime = -1
velocity = 0,0

[State -2, Fx]
type = Explod
trigger1 = 1
anim = 0
removetime = -1

[State -2, Helper]
type = Helper
trigger1 = 1
id = 77
stateno = 0
pos = 0,0
postype = p1

[State -2, Super]
type = SuperPause
trigger1 = Time % 30 = 1
time = 30
anim = -1
";

const LINKED_BODY: &str = "
[Statedef -2]
[State -2, Guardian]
type = Helper
trigger1 = !IsHelper && NumHelper(88) = 0
id = 88
stateno = 0
pos = 0,0
postype = p1
";

fn player() -> Arc<CharDef> {
    let mut def = mugen_char("hero", PLAYER);
    let d = Arc::get_mut(&mut def).unwrap();
    d.anims
        .insert(1000, anim(1000, vec![frame(-1, vec![], vec![HURT])]));
    d.anims
        .insert(1001, anim(1001, vec![frame(-1, vec![REACH], vec![HURT])]));
    d.commands = vec![parse_command("cast", "x", 1, 1)];
    def
}

fn spammer() -> Arc<CharDef> {
    mugen_char("spammer", SPAM)
}

fn linked_player() -> Arc<CharDef> {
    let mut second = mugen_char("second", &format!("{LINKED_BODY}\n{PLAYER}"));
    let d = Arc::get_mut(&mut second).unwrap();
    d.anims
        .insert(1000, anim(1000, vec![frame(-1, vec![], vec![HURT])]));
    d.anims
        .insert(1001, anim(1001, vec![frame(-1, vec![REACH], vec![HURT])]));
    d.commands = vec![parse_command("cast", "x", 1, 1)];
    let mut def = player();
    Arc::get_mut(&mut def).unwrap().forms = vec![FormInfo {
        name: "Second Body".into(),
        cost: 100.0,
        attack: 1.2,
        defense: 1.1,
        target: Some(second),
        target_form: 0,
        look: None,
    }];
    def
}

pub(crate) fn arena() -> Match {
    arena_with(player())
}

pub(crate) fn linked_arena() -> Match {
    arena_with(linked_player())
}

fn arena_with(hero: Arc<CharDef>) -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(hero, 0, 0, 1);
    m.add_player(mugen_char("target", ""), 1, 0, 2);
    for _ in 0..99 {
        m.add_player(spammer(), 1, 0, 2);
    }
    m.team_simul = true;
    m.start_round();
    m.enable_power_arena();
    m.enable_swarm(100);
    let idle = vec![0u32; m.root_indices().len()];
    while m.round_state != 2 {
        m.tick(&idle);
    }
    for f in m.fighters.iter_mut().skip(2).filter(|f| !f.is_helper) {
        (f.pos.x, f.pos.y, f.ground_level) = (-180.0, 0.0, 0.0);
    }
    m
}

pub(crate) fn hold(m: &mut Match, bits: u32, ticks: usize) {
    let mut inputs = vec![0u32; m.root_indices().len()];
    inputs[0] = bits | k::PILOT;
    for _ in 0..ticks {
        m.tick(&inputs);
    }
}

pub(crate) fn player_owner(m: &Match, id: u32) -> bool {
    m.fighters[0].id == id
        || m.fighters
            .iter()
            .any(|f| f.id == id && f.root == m.fighters[0].id)
}

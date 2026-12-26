use super::{anim, frame, mugen_char, HURT};
use std::sync::Arc;
use ume_engine::chardef::CharDef;
use ume_engine::commands::parse_command;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::matchs::Match;

pub const HALF: f32 = 554.0 * 5.0;
pub const LIFE: f32 = 1_000_000.0;
pub const BODY: &str = "
[Statedef -2]

[State -2, Body Size]
type = Helper
trigger1 = !IsHelper && NumHelper(999999) = 0
id = 999999
stateno = 999999
pos = 0,0
postype = p1

[Statedef 999999]
type = S
movetype = I
physics = N
anim = 9999

[State 999999, Body Size]
type = VarSet
trigger1 = 1
fvar(16) = 1
";

pub struct Kit<'a> {
    pub scripts: &'a [&'a str],
    pub commands: &'a [(&'a str, &'a str)],
    pub anims: &'a [i32],
    pub strikes: &'a [(i32, [f32; 4])],
}

impl Kit<'_> {
    pub fn fighter(&self) -> Arc<CharDef> {
        let mut def = mugen_char("goku", &format!("{}\n{BODY}", self.scripts.join("\n")));
        let d = Arc::get_mut(&mut def).unwrap();
        for &id in self.anims {
            let strike = self.strikes.iter().filter(|(at, _)| *at == id);
            let pose = frame(4, strike.map(|(_, area)| *area).collect(), vec![HURT]);
            d.anims.insert(id, anim(id, vec![pose; 10]));
        }
        d.commands = self
            .commands
            .iter()
            .map(|(name, input)| parse_command(name, input, 1, 1))
            .collect();
        def
    }

    pub fn against(&self, foe: Arc<CharDef>, at: (f32, f32), power: f32) -> Match {
        let mut m = Match::new(common_def(), None, flat_stage());
        m.add_player(self.fighter(), 0, 0, 1);
        m.add_player(foe, 1, 0, 1);
        m.enable_power_arena();
        m.arena_half = HALF;
        (m.stage.bound_left, m.stage.bound_right) = (-HALF, HALF);
        m.start_round();
        while m.round_state != 2 {
            m.tick(&[0, 0]);
        }
        let foe = &mut m.fighters[1];
        (foe.pos.x, foe.pos.y, foe.ground_level, foe.facing) = (at.0, at.1, at.1, -1.0);
        (foe.life, foe.life_max) = (LIFE, LIFE);
        let goku = &mut m.fighters[0];
        (goku.pos.x, goku.facing, goku.power) = (0.0, 1.0, power);
        m
    }

    pub fn fight(&self, at: (f32, f32), power: f32) -> Match {
        self.against(mugen_char("foe", ""), at, power)
    }
}

pub fn play(m: &mut Match, bits: u32, hold: usize, after: usize) -> f32 {
    for tick in 0..hold + after {
        m.tick(&[if tick < hold { bits } else { 0 }, 0]);
    }
    LIFE - m.fighters[1].life
}

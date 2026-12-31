use crate::support;

use support::{duel, enter, mugen_char};
use ume_engine::matchs::{Match, ARENA_HALF_WIDTH, ENGINE_STATE_ARENA_EXIT};

const VICTIM_STATES: &str = "
[Statedef 235]
type = S
movetype = H
physics = N
ctrl = 0

[State 235, stay grounded]
type = PosSet
trigger1 = Pos Y > 0
y = 0

[State 235, launch]
type = VelSet
trigger1 = Time = 0
x = -15
y = 0

[State 235, accelerate]
type = VelMul
trigger1 = Time >= 15
x = 1.05

[State 235, bounce]
type = VelSet
trigger1 = BackEdgeBodyDist < 5
x = 4

[State 235, splat on the wall]
type = ChangeState
trigger1 = BackEdgeBodyDist < 5
value = 0

[Statedef 236]
type = S
movetype = H
physics = N
ctrl = 0

[State 236, stay grounded]
type = PosSet
trigger1 = Pos Y > 0
y = 0

[State 236, launch]
type = VelSet
trigger1 = Time = 0
x = -15
y = 0

[State 236, accelerate]
type = VelMul
trigger1 = Time >= 15
x = 1.05
";

fn arena_victim(state: i32) -> Match {
    let fighter = mugen_char("arena fighter", VICTIM_STATES);
    let mut battle = duel(fighter.clone(), fighter);
    battle.enable_power_arena();
    battle.fighters[0].facing = 1.0;
    enter(&mut battle, 0, state);
    battle
}

#[test]
fn a_wall_splat_bounces_off_the_platform_rim_in_the_arena() {
    let mut battle = arena_victim(235);
    for _ in 0..120 {
        battle.tick(&[0, 0]);
    }
    let player = &battle.fighters[0];
    assert_ne!(
        player.state_no, 235,
        "BackEdgeBodyDist must reach the rim so the splat ends"
    );
    assert!(player.alive);
    assert!(
        player.pos.x.abs() <= ARENA_HALF_WIDTH,
        "the victim stays on the platform (x = {})",
        player.pos.x
    );
}

#[test]
fn a_hit_state_that_never_lets_go_rings_out_instead_of_flying_away_forever() {
    let mut battle = arena_victim(236);
    let start_zoom = battle.zoom;
    let mut widest = battle.zoom;
    let mut rang_out = false;
    for _ in 0..240 {
        battle.tick(&[0, 0]);
        widest = widest.max(battle.zoom);
        let player = &battle.fighters[0];
        rang_out |= player.state_no == ENGINE_STATE_ARENA_EXIT || !player.alive;
        assert!(
            player.pos.x.abs() < ARENA_HALF_WIDTH * 2.0,
            "the victim must not keep sliding over the void (x = {})",
            player.pos.x
        );
    }
    assert!(
        rang_out,
        "sliding past the platform edge in a hit state is a ring out"
    );
    assert!(
        widest < start_zoom.max(1.0) * 4.0,
        "the camera must not zoom out without limit (zoom {widest})"
    );
}

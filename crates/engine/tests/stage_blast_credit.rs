use crate::support;
use support::*;
use ume_engine::stage_objects::Breakable;

fn barrel(x: f32, life: f32, score: f32) -> Breakable {
    let mut b = Breakable::new(1, x, 0.0, 18.0, 50.0, life);
    b.blast_radius = 96.0;
    b.blast_damage = 70.0;
    b.blast_launch = [4.5, -5.2];
    b.score = score;
    b
}

#[test]
fn a_chain_reaction_scores_for_the_fighter_who_lit_it() {
    let mut m = duel(mugen_char("p1", ""), mugen_char("p2", ""));
    m.stage.bound_left = -680.0;
    m.stage.bound_right = 680.0;
    m.objects.any_collector = false;
    m.objects.collector_side = 1;

    m.objects.add(barrel(300.0, 50.0, 10.0));
    m.objects.add(barrel(385.0, 120.0, 20.0));
    let mut crate_near = Breakable::new(0, 345.0, 0.0, 20.0, 42.0, 40.0);
    crate_near.score = 30.0;
    m.objects.add(crate_near);

    m.camera.x = 340.0;
    m.fighters[0].pos.x = 220.0;
    m.fighters[1].pos.x = 290.0;
    m.fighters[1].state_no = 5050;
    m.fighters[1].physics = 'N';
    m.fighters[1].move_type = 'H';
    m.fighters[1].ghv.fall = true;
    m.fighters[1].vel.x = 5.0;

    for _ in 0..40 {
        m.tick(&[0, 0]);
    }

    assert!(
        m.objects.breakables.iter().all(|b| b.broken),
        "the whole chain must break"
    );
    assert_eq!(
        m.fighters[1].score_total, 60.0,
        "the slammed fighter lit every breakable in the chain"
    );
    assert_eq!(m.fighters[0].score_total, 0.0, "the bystander gets nothing");
}

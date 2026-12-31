use crate::support;
use support::arena_power::{arena, hold, linked_arena, player_owner};
use ume_engine::input::k;

#[test]
fn a_hundred_fighters_do_not_starve_the_player_effects() {
    let mut m = arena();
    let target = m.fighters[1].id;
    let target_idx = m.idx(target).unwrap();
    let hero_x = m.fighters[0].pos.x;
    {
        let t = &mut m.fighters[target_idx];
        (
            t.pos.x,
            t.pos.y,
            t.ground_level,
            t.life,
            t.life_max,
            t.unhittable,
        ) = (hero_x + 50.0, 0.0, 0.0, 100_000.0, 100_000.0, 0);
    }
    hold(&mut m, 0, 2);
    let scale = m
        .fighters
        .iter()
        .find(|f| f.is_helper && f.helper_id == 999999 && f.root == m.fighters[0].id);
    assert!(
        scale.is_some(),
        "the player's permanent helper was never spawned"
    );

    assert!(
        m.projectiles.len() >= 192,
        "the crowd filled the shared projectile budget"
    );
    assert!(
        m.explods.len() >= 192,
        "the crowd filled the shared explod budget"
    );
    assert!(
        m.fighters.iter().filter(|f| f.is_helper).count() >= 64,
        "the crowd filled the shared helper budget"
    );
    let before = m.fighters[target_idx].life;
    hold(&mut m, k::X, 4);
    assert!(m.pause.is_none(), "a CPU super paused or froze the arena");
    let hero = m
        .fighters
        .iter()
        .find(|f| f.root == m.fighters[0].id && !f.is_helper)
        .unwrap()
        .id;
    assert!(
        m.fighters
            .iter()
            .any(|f| f.is_helper && f.helper_id == 77 && f.root == hero),
        "the player's attack helper was never spawned"
    );
    assert!(
        m.projectiles
            .iter()
            .any(|p| player_owner(&m, p.owner) || p.root == hero),
        "the player's projectile was never spawned"
    );
    assert!(
        m.explods.iter().any(|e| player_owner(&m, e.owner)),
        "the player's explod was never spawned"
    );
    assert!(
        m.fighters[target_idx].life < before,
        "the player's power did not hit its target"
    );
}

#[test]
fn a_linked_transformation_keeps_its_helpers_and_powers_in_the_crowd() {
    let mut m = linked_arena();
    let hero = m.fighters[0].id;
    m.fighters[0].power = 3000.0;
    assert!(m.try_transform(0), "the transformation starts");
    hold(&mut m, 0, 70);
    assert_eq!(m.fighters[0].def.name, "second");
    assert!(
        m.fighters
            .iter()
            .any(|f| f.is_helper && f.helper_id == 88 && f.root == hero),
        "the transformed body's helper was starved by the crowd"
    );
    let target = m.fighters[1].id;
    let idx = m.idx(target).unwrap();
    let x = m.fighters[0].pos.x;
    m.fighters[0].facing = 1.0;
    {
        let t = &mut m.fighters[idx];
        (
            t.pos.x,
            t.pos.y,
            t.ground_level,
            t.life,
            t.life_max,
            t.unhittable,
        ) = (x + 50.0, 0.0, 0.0, 100_000.0, 100_000.0, 0);
    }
    let before = m.fighters[idx].life;
    hold(&mut m, k::X, 4);
    assert!(
        m.fighters[idx].life < before,
        "the transformed body hit its target"
    );
}

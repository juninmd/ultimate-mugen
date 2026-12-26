use crate::support::goku_ssj4::*;
use ume_engine::input::k;
use ume_engine::matchs::Event;

#[test]
fn genki_dama_never_shrinks_from_charge_through_flight() {
    let mut m = genki_arena(2200.0);
    let (mut radii, mut scales) = (vec![], vec![]);
    for _ in 0..140 {
        m.tick(&[k::Y | k::Z, 0]);
        if let Some(s) = sphere(&m).filter(|s| s.angle_draw && s.state_time > 0) {
            radii.push(s.fvars[0]);
            scales.push(s.draw_scale[0]);
        }
    }
    assert!(radii.len() > 100, "the sphere was visible while charging");
    assert!(
        radii.windows(2).all(|pair| pair[1] >= pair[0] - 1e-3),
        "radius never drops while charging: {radii:?}"
    );
    assert!(
        scales.windows(2).all(|pair| pair[1] >= pair[0] - 1e-4),
        "visual scale never drops while charging: {scales:?}"
    );
    let charged = *radii.last().unwrap();
    let charged_scale = *scales.last().unwrap();
    assert!(
        charged > 250.0,
        "the old condensation bug was reached: {charged}"
    );
    let mut flight = 0;
    for _ in 0..60 {
        m.tick(&[0, 0]);
        if let Some(s) = sphere(&m) {
            if s.state_no == 3120 {
                flight += 1;
                assert!(
                    s.fvars[0] >= charged - 1e-3,
                    "radius preserved in flight: {} < {charged}",
                    s.fvars[0]
                );
                assert!(
                    s.fvars[9] >= charged - 1e-3,
                    "full size preserved in flight: {} < {charged}",
                    s.fvars[9]
                );
                assert!(
                    s.draw_scale[0] >= charged_scale - 1e-4,
                    "visual scale preserved in flight: {} < {charged_scale}",
                    s.draw_scale[0]
                );
            }
        }
    }
    assert!(
        flight > 5,
        "the sphere stayed in flight long enough to check"
    );
}

#[test]
fn a_missed_genki_dama_explodes_on_the_ground_and_cleans_up() {
    let mut m = genki_arena(400.0);
    for _ in 0..40 {
        m.tick(&[k::Y | k::Z, 0]);
    }
    assert!(sphere(&m).is_some(), "the sphere was charged");
    m.fighters[1].alive = false;
    m.round_state = 2;
    let id = sphere(&m).unwrap().id;
    m.events.clear();
    let (mut burst, mut explosive, mut shake, mut sound, mut max_y) =
        (false, false, false, false, f32::MIN);
    for _ in 0..220 {
        m.tick(&[0, 0]);
        if m.round_state != 2 {
            m.round_state = 2;
        }
        if let Some(s) = m.fighters.iter().find(|f| f.id == id && f.alive) {
            max_y = max_y.max(s.pos.y);
            if s.state_no == 3120 {
                assert!(
                    s.fvars[9] >= s.fvars[0] - 1e-3,
                    "flight keeps the charged size"
                );
            }
            if s.state_no == 3121 {
                burst = true;
                explosive |= m
                    .explods
                    .iter()
                    .any(|e| e.owner == id && (e.cur.anim == 3113 || e.cur.anim == 1465));
                shake |= m.shake_time > 0 || m.shake_elapsed > 0 || m.shake_ampl != 0.0;
                sound |= m
                    .events
                    .iter()
                    .any(|event| matches!(event, Event::Sound { .. }));
            }
        }
    }
    assert!(
        burst,
        "the missed Genki Dama entered its ground burst state"
    );
    assert!(
        explosive,
        "the ground explosion spawned its shockwave and spark VFX"
    );
    assert!(shake, "the ground explosion shakes the screen");
    assert!(sound, "the ground explosion emits sound events");
    assert!(
        max_y <= 1.0,
        "the sphere never passes through the floor: {max_y}"
    );
    assert!(
        m.fighters.iter().all(|f| f.id != id || !f.alive),
        "the exploded sphere is cleaned up"
    );
}

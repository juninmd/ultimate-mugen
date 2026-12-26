use crate::support::goku_ssj4::*;
use ume_engine::input::k;

#[test]
fn teleport_targets_the_full_stage_and_zooms_out_to_show_it() {
    let mut m = teleport_arena(false);
    let start_zoom = m.zoom;
    assert!(
        (start_zoom - 1.0).abs() < 1e-3,
        "normal view starts at {start_zoom}"
    );
    let mut zooms = vec![];
    for _ in 0..100 {
        aim(&mut m, k::R, 1);
        zooms.push(m.zoom);
    }
    let (x, _) = ghost_world(&m);
    assert!(
        x > 500.0 && x <= 600.0,
        "the target leaves the old viewport and reaches the stage bound: {x}"
    );
    assert!(
        zooms.windows(2).all(|pair| pair[1] >= pair[0] - 1e-4),
        "the zoom does not jump back in: {zooms:?}"
    );
    assert!(
        zooms
            .iter()
            .any(|zoom| *zoom > 1.05 && *zoom < m.zoom - 0.05),
        "the zoom is gradual: {zooms:?}"
    );
    assert!(m.zoom > 2.5, "the whole stage fits: zoom {}", m.zoom);
    let left = m.camera.x - m.view_w / 2.0;
    let right = m.camera.x + m.view_w / 2.0;
    assert!(
        left <= m.stage.bound_left + 12.0 && right >= m.stage.bound_right - 12.0,
        "view {left}..{right} covers the stage"
    );
    for _ in 0..220 {
        m.tick(&[0, 0]);
    }
    assert!(
        (m.zoom - 1.0).abs() < 0.02,
        "normal camera returns after the teleport: {}",
        m.zoom
    );
}

#[test]
fn teleport_targets_the_full_arena_and_restores_the_camera_when_cancelled() {
    let mut m = teleport_arena(true);
    for _ in 0..80 {
        aim(&mut m, k::R, 1);
    }
    let (x, _) = ghost_world(&m);
    assert!(x > 500.0 && x <= 600.0, "the arena bound is reachable: {x}");
    assert!(
        m.view_w >= m.stage.bound_right - m.stage.bound_left,
        "the arena is entirely visible: {} wide",
        m.view_w
    );
    let own = m.fighters[0].def.clone();
    m.change_state(0, 0, own);
    for _ in 0..220 {
        m.tick(&[0, 0]);
    }
    assert!(
        (m.zoom - 1.0).abs() < 0.02,
        "cancelling restores the normal camera: {}",
        m.zoom
    );
}

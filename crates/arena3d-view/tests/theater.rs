use glam::Vec3;
use ume_arena3d::{Bout, Intent, Level};
use ume_arena3d_view::{Framing, Hero, Kit, Mode, Theater};

const FRAMING: Framing = Framing { aspect: 16.0 / 9.0, shift: [0.0, 0.0], shadows: true, smooth_edges: true, calm: false };

fn asset(name: &str) -> Vec<u8> {
    std::fs::read(format!("{}/../../assets/arena3d/{name}.glb", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn kit() -> Kit {
    Kit::read(&asset("arena"), &asset("alvor"), &asset("vespera")).unwrap()
}

fn play(bout: &mut Bout, theater: &mut Theater, frames: usize, mut look: impl FnMut(&Theater)) {
    for frame in 0..frames {
        let intent = Intent { z: 1.0, light: frame % 20 == 0, wave: frame % 130 == 60, ..Default::default() };
        let beat = bout.advance(1.0 / 60.0, theater.rail.steer(intent));
        theater.update(bout, beat, FRAMING);
        look(theater);
    }
}

#[test]
fn both_sides_of_the_cape_and_the_debris_are_lit_from_the_side_that_is_seen() {
    let mut theater = Theater::new(&kit(), [Hero::Alvor, Hero::Vespera], Mode::Behind);
    let mut bout = Bout::exhibition(3);
    let (mut agree, mut against) = (0, 0);
    play(&mut bout, &mut theater, 600, |theater| {
        let stage = theater.stage();
        let stage = stage.borrow();
        let loose = &stage.scene.loose;
        for corner in loose.indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|i| loose.vertices[corner[i] as usize]);
            let [pa, pb, pc] = [a, b, c].map(|v| Vec3::from(v.position));
            let facing = (pb - pa).cross(pc - pa);
            let [x, y, z, _] = a.normal.map(f32::from);
            if facing.dot(Vec3::new(x, y, z)) > 0.0 {
                agree += 1;
            } else {
                against += 1;
            }
        }
    });
    assert!(agree > 10_000);
    assert!(against * 50 < agree, "{against} triangles face away from their normal, {agree} do not");
}

#[test]
fn a_whole_match_never_shows_a_broken_number() {
    let kit = kit();
    for mode in [Mode::Behind, Mode::Side] {
        let mut theater = Theater::new(&kit, [Hero::Vespera, Hero::Alvor], mode);
        let mut bout = Bout::versus(Level::Hard, 11);
        play(&mut bout, &mut theater, 3600, |theater| {
            let stage = theater.stage();
            let stage = stage.borrow();
            let scene = &stage.scene;
            assert!(scene.view.proj.iter().flatten().all(|v| v.is_finite()));
            assert!(scene.bodies.iter().flat_map(|b| b.joints.iter().flatten().flatten()).all(|v| v.is_finite()));
            assert!(scene.loose.vertices.iter().all(|v| v.position.iter().all(|p| p.is_finite() && p.abs() < 200.0)));
            assert!(scene.loose.vertices.len() < usize::from(u16::MAX));
        });
    }
}

#[test]
fn a_pillar_never_stays_between_the_camera_and_the_player() {
    const FIRST: usize = 1;
    let mut theater = Theater::new(&kit(), [Hero::Alvor, Hero::Vespera], Mode::Behind);
    let mut bout = Bout::versus(Level::Hard, 11);
    bout.skip_entrance();
    let (mut covered, mut longest) = ([0; 6], 0);
    for frame in 0..7200 {
        let beat = bout.advance(1.0 / 60.0, theater.rail.steer(Intent { x: 1.0, z: if frame % 300 < 90 { 1.0 } else { 0.0 }, ..Default::default() }));
        theater.update(&mut bout, beat, FRAMING);
        let stage = theater.stage();
        let stage = stage.borrow();
        let eye = Vec3::from_slice(&stage.scene.view.eye);
        let hero = &bout.world.fighters[0];
        let sight = Vec3::new(hero.x - eye.x, 0.0, hero.z - eye.z);
        for (i, pillar) in bout.world.pillars.iter().enumerate() {
            let to = Vec3::new(pillar.x - eye.x, 0.0, pillar.z - eye.z);
            let along = to.dot(sight) / sight.length_squared();
            let tall = pillar.standing() && stage.scene.bodies[0].joints[FIRST + i][3][1] > -2.5;
            covered[i] = if tall && along > 0.0 && along < 0.7 && (to - sight * along).length() < 0.6 { covered[i] + 1 } else { 0 };
            longest = longest.max(covered[i]);
        }
    }
    assert!(longest < 12, "the player was hidden for {longest} frames");
}

#[test]
fn the_side_camera_keeps_both_fighters_on_screen() {
    let mut theater = Theater::new(&kit(), [Hero::Alvor, Hero::Vespera], Mode::Side);
    let mut bout = Bout::versus(Level::Easy, 5);
    bout.skip_entrance();
    play(&mut bout, &mut theater, 90, |_| {});
    let stage = theater.stage();
    let proj = glam::Mat4::from_cols_array_2d(&stage.borrow().scene.view.proj);
    for f in &bout.world.fighters {
        let at = proj.project_point3(Vec3::new(f.x, f.y + 1.0, f.z));
        assert!(at.x.abs() < 1.0 && at.y.abs() < 1.0, "fighter {} is at {at}", f.id);
    }
}

use super::comic::Heads;
use super::{dialogue_art, face_off};
use crate::gfx::*;
use crate::poly;
use crate::ui::Ui;
use ume_engine::fighter::Fighter;
use ume_engine::matchs::{Match, BASE_W};

const SPOKEN: [(f32, f32); 2] = [(8.0, 108.0), (100.0, 210.0)];
const SIZE: f32 = 7.4;
const LONG: usize = 26;
const ROOT: f32 = 4.0;
const CORNER: f32 = 10.0;
const REACH: f32 = 15.0;
const LEAST_DROP: f32 = 6.0;
const FACE: f32 = 17.0;
const MARGIN: f32 = 6.0;

struct Plate {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

fn halves(line: &str) -> (String, String) {
    let words: Vec<&str> = line.split(' ').collect();
    let total = line.chars().count();
    if total <= LONG {
        return (line.to_string(), String::new());
    }
    let mut seen = 0;
    let cut = words.iter().position(|word| {
        seen += word.chars().count() + 1;
        seen * 2 >= total
    });
    let cut = cut.map_or(words.len(), |at| at + 1);
    (words[..cut].join(" "), words[cut..].join(" "))
}

fn clear_of_face(plate: &Plate, side: usize, mouth: (f32, f32)) -> f32 {
    let (left, right) = (mouth.0 - FACE - plate.w, mouth.0 + FACE);
    if right <= plate.x || left >= plate.x {
        return plate.x;
    }
    let fits = |x: f32| (MARGIN..=BASE_W - plate.w - MARGIN).contains(&x);
    let (outer, inner) = if side == 0 {
        (left, right)
    } else {
        (right, left)
    };
    let Some(free) = [outer, inner].into_iter().find(|x| fits(*x)) else {
        return plate.x;
    };
    let hidden = ((plate.y + plate.h + FACE - mouth.1) / FACE).clamp(0.0, 1.0);
    plate.x + (free - plate.x) * hidden
}

fn tail(plate: &Plate, mouth: (f32, f32)) -> [(f32, f32); 3] {
    let root = mouth.0.clamp(plate.x + CORNER, plate.x + plate.w - CORNER);
    let base = plate.y + plate.h - 0.3;
    let (dx, dy) = (mouth.0 - root, (mouth.1 - base).max(LEAST_DROP));
    let k = (REACH / dx.hypot(dy)).min(0.8);
    [
        (root - ROOT, base),
        (root + ROOT, base),
        (root + dx * k, base + (dy * k).max(LEAST_DROP)),
    ]
}

pub(super) fn draw(ui: &Ui, p: &impl Fn(f32, f32) -> Vec2, s: f32, m: &Match, heads: &Heads) {
    let lead = |side: usize| m.roots().find(|f| f.side == side);
    let (Some(one), Some(two)) = (lead(0), lead(1)) else {
        return;
    };
    let now = m.round_time as f32;
    for (side, (f, other)) in [(one, two), (two, one)].into_iter().enumerate() {
        let (from, to) = SPOKEN[side];
        if now < from || now > to || !face_off::speaks(f) {
            continue;
        }
        let line = face_off::line(f, other, side == 1, face_off::pick(m));
        let seen = ((now - from) / 6.0)
            .min(1.0)
            .min((to - now) / 8.0)
            .clamp(0.0, 1.0);
        let head = heads[side].map(|(x, y)| {
            let (zero, one) = (p(0.0, 0.0), p(1.0, 1.0));
            (
                (ui.x(x) - zero.x) / (one.x - zero.x),
                (ui.y(y) - zero.y) / (one.y - zero.y),
            )
        });
        speak(
            ui,
            p,
            s,
            &Said {
                f,
                side,
                line: &line,
                letters: ((now - from) * 1.5) as usize + 1,
                seen,
                head,
            },
        );
    }
}

struct Said<'a> {
    f: &'a Fighter,
    side: usize,
    line: &'a str,
    letters: usize,
    seen: f32,
    head: Option<(f32, f32)>,
}

fn speak(ui: &Ui, p: &impl Fn(f32, f32) -> Vec2, s: f32, said: &Said) {
    let a = said.seen;
    let font = (SIZE * s).max(9.0) as u16;
    let wide = |line: &str| measure_text(line, Some(&ui.body), (SIZE * s) as u16, 1.0).width / s;
    let (first, second) = halves(said.line);
    let w = wide(&first).max(wide(&second)) + 14.0;
    let h = if second.is_empty() { 17.0 } else { 27.0 };
    let x = if said.side == 0 {
        (BASE_W * 0.27 - w / 2.0).max(MARGIN)
    } else {
        (BASE_W * 0.73 - w / 2.0).min(BASE_W - w - MARGIN)
    };
    let mut plate = Plate {
        x,
        y: 58.0 + said.side as f32 * 14.0,
        w,
        h,
    };
    let mouth = said.head.unwrap_or((x + w * 0.5, plate.y + h + REACH));
    plate.x = clear_of_face(&plate, said.side, mouth);
    let x = plate.x;
    let [r, g, b] = said.f.def.color;
    let color = Color::from_rgba(r, g, b, 255);
    let framed = frame(p, s, &plate, color, a);
    let paper = if framed {
        Color::new(0.98, 0.96, 0.89, 0.96 * a)
    } else {
        Color::new(0.93, 0.94, 0.98, 0.96 * a)
    };
    poly::solid(&tail(&plate, mouth).map(|(x, y)| p(x, y)), paper);

    let whole = said.f.def.display_name.to_uppercase();
    let tab_for =
        |name: &str| measure_text(name, Some(&ui.display), (5.6 * s) as u16, 1.0).width / s + 8.0;
    let name = if tab_for(&whole) + 4.0 <= w {
        whole.as_str()
    } else {
        whole.split_whitespace().next().unwrap_or("")
    };
    let tab = tab_for(name);
    poly::solid(
        &placed(p, poly::slanted(x + 2.0, plate.y - 7.5, tab, 7.5, 2.0)),
        poly::with_a(color, 0.95 * a),
    );
    let write = |text: &str, dx: f32, dy: f32, face: &Font, font_size: u16, color: Color| {
        let at = p(x + dx, plate.y + dy);
        draw_text_ex(
            text,
            at.x,
            at.y,
            TextParams {
                font: Some(face),
                font_size,
                color,
                ..Default::default()
            },
        );
    };
    write(
        name,
        5.0,
        -1.7,
        &ui.display,
        (5.6 * s).max(9.0) as u16,
        Color::new(1.0, 1.0, 1.0, a),
    );
    let ink = Color::new(0.08, 0.06, 0.16, a);
    let start: String = first.chars().take(said.letters).collect();
    let rest: String = second
        .chars()
        .take(said.letters.saturating_sub(first.chars().count() + 1))
        .collect();
    write(&start, 7.0, 10.4, &ui.body, font, ink);
    write(&rest, 7.0, 20.4, &ui.body, font, ink);
}

fn placed(p: &impl Fn(f32, f32) -> Vec2, shape: Vec<Vec2>) -> Vec<Vec2> {
    shape.into_iter().map(|at| p(at.x, at.y)).collect()
}

fn frame(p: &impl Fn(f32, f32) -> Vec2, s: f32, at: &Plate, color: Color, a: f32) -> bool {
    let plate = |shift: (f32, f32)| {
        placed(
            p,
            poly::chamfer(at.x + shift.0, at.y + shift.1, at.w, at.h, 3.5),
        )
    };
    poly::solid(&plate((1.5, 1.8)), Color::new(0.0, 0.0, 0.0, 0.35 * a));
    let framed = dialogue_art::draw_frame(p, s, at.x, at.y, at.w, at.h, 0.96 * a);
    if !framed {
        poly::grad_v(
            &plate((0.0, 0.0)),
            Color::new(1.0, 1.0, 1.0, 0.96 * a),
            Color::new(0.86, 0.88, 0.96, 0.96 * a),
        );
        poly::outline(&plate((0.0, 0.0)), 1.1 * s, poly::with_a(color, a));
    }
    framed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tail_leaves_the_box_on_the_side_of_who_speaks() {
        let plate = Plate {
            x: 200.0,
            y: 72.0,
            w: 120.0,
            h: 27.0,
        };
        for (mouth, left) in [
            ((110.0, 90.0), true),
            ((230.0, 130.0), true),
            ((290.0, 130.0), false),
            ((400.0, 60.0), false),
        ] {
            let [a, b, tip] = tail(&plate, mouth);
            let root = (a.0 + b.0) / 2.0;
            assert_eq!(root < plate.x + plate.w / 2.0, left, "{mouth:?}");
            assert!(
                (mouth.0 - tip.0).abs() <= (mouth.0 - root).abs() && tip.1 > plate.y + plate.h,
                "{mouth:?} {tip:?}"
            );
        }
    }

    #[test]
    fn the_box_never_covers_the_face_of_who_speaks() {
        for side in [0, 1] {
            for step in 0..40 {
                let mouth = (20.0 + step as f32 * 10.0, 80.0);
                let plate = Plate {
                    x: 100.0 + side as f32 * 100.0,
                    y: 72.0,
                    w: 120.0,
                    h: 27.0,
                };
                let x = clear_of_face(&plate, side, mouth);
                assert!(
                    mouth.0 <= x - 10.0 || mouth.0 >= x + plate.w + 10.0,
                    "side {side} mouth {mouth:?} box {x}"
                );
                assert!((MARGIN..=BASE_W - plate.w - MARGIN).contains(&x));
                assert_eq!(clear_of_face(&plate, side, (mouth.0, 150.0)), plate.x);
            }
        }
    }

    #[test]
    fn a_long_line_breaks_near_its_middle_and_loses_no_word() {
        let line = "Eu esperava por esta luta desde o primeiro dia.";
        let (first, second) = halves(line);
        assert_eq!(format!("{first} {second}"), line);
        assert!(first.chars().count().abs_diff(second.chars().count()) <= 12);
        assert_eq!(halves("Venha!"), ("Venha!".to_string(), String::new()));
    }
}

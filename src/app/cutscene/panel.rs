use super::stagecraft::{light, Speaker, LETTERBOX};
use super::Page;
use crate::app::App;
use crate::comic::balloon::{Balloon, Caption};
use crate::comic::lettering::{sfx, Sfx};
use crate::comic::panel::Panel;
use crate::comic::{CREAM, INK};
use crate::gfx::*;
use crate::i18n::tr3;
use crate::poly;
use crate::ui::*;

const FLOOR: f32 = 652.0;
const CEILING: f32 = 130.0;
const MARGIN: f32 = 44.0;
const ROOM: f32 = 340.0;
const TAIL: f32 = 150.0;
const TEXT_SIZE: f32 = 23.0;
const LETTERS_PER_SECOND: f32 = 48.0;

pub(super) fn spoken(page: &Page, t: f32) -> (usize, bool) {
    let total = page.text.chars().count();
    let shown = ((t * LETTERS_PER_SECOND) as usize).min(total);
    (shown, shown >= total)
}

impl App {
    pub(super) fn scene_bars(&self, (act, scene): (&str, &str), accent: Color, page: usize, pages: usize) {
        self.ui.rect(0.0, 0.0, VW, 56.0, BLACK);
        self.ui.rect(0.0, VH - LETTERBOX, VW, LETTERBOX, BLACK);
        self.ui.text(act, 94.0, 24.0, 14.0, light(accent), Align::Left, true);
        self.ui.text(scene, 94.0, 44.0, 18.0, WHITE, Align::Left, true);
        self.ui.text(&format!("{}/{}", page + 1, pages), 1186.0, 38.0, 15.0, hex("#a49cc0"), Align::Right, true);
    }

    pub(super) fn scene_card(&self, (title, sub): (&str, &str), accent: Color, t: f32) {
        let since = if crate::tweaks::current().reduce_motion { 9.0 } else { t - 0.8 };
        let size = self.fit_size(title, 58.0, 26.0, 560.0);
        sfx(&self.ui, &Sfx { text: title, x: 94.0, y: 156.0, size, slope: -0.02, fill: poly::lerp_c(light(accent), CREAM, 0.6), edge: INK }, since * 1.6);
        Caption { text: sub, x: 98.0, y: 178.0, wide: 600.0, size: 19.0 }.draw(&self.ui, since - 0.5);
    }

    pub(super) fn scene_panel(&self, name: &str, col: Color, page: &Page, t: f32, speaker: Option<Speaker>) {
        let (letters, done) = spoken(page, t);
        let since = if crate::tweaks::current().reduce_motion { 9.0 } else { t };
        let area = match speaker {
            None => {
                let mut told = Caption { text: &page.text, x: 90.0, y: 0.0, wide: 900.0, size: TEXT_SIZE };
                told.y = FLOOR - told.tall(&self.ui);
                told.write(&self.ui, since, letters)
            }
            Some(speaker) => self.scene_balloon(name, col, &page.text, (since, letters), &speaker),
        };
        if done {
            let s = self.ui.s;
            let c = vec2(self.ui.x(area.x + area.w + 4.0), self.ui.y(area.y + area.h));
            let blink = 0.5 + 0.5 * (self.ui.t * 5.0).sin().abs();
            let arrow = |k: f32| [c + vec2(-8.0, -9.0) * s * k, c + vec2(9.0, 0.0) * s * k, c + vec2(-8.0, 9.0) * s * k];
            poly::solid(&arrow(1.5), alpha(INK, blink));
            poly::solid(&arrow(0.8), alpha(CREAM, blink));
        }
    }

    fn scene_balloon(&self, name: &str, col: Color, text: &str, (t, letters): (f32, usize), speaker: &Speaker) -> Rect {
        let (x, wide, beside) = place(speaker);
        let mut balloon = Balloon { text, x, y: 0.0, wide, size: TEXT_SIZE, tail: speaker.mouth, accent: poly::lerp_c(INK, col, 0.55) };
        let half = balloon.area(&self.ui).h * 0.5;
        balloon.y = if beside { (speaker.home.1 + 24.0).clamp(CEILING + half, FLOOR - half) } else { FLOOR - half };
        if !beside {
            balloon.tail = tail_tip((x, balloon.y), speaker.mouth);
        } else if let Some(shoulder) = speaker.alone {
            balloon.tail.0 += shoulder * 0.45 * (x - speaker.mouth.0).signum();
        }
        balloon.write(&self.ui, t, letters);
        let area = balloon.area(&self.ui);
        let size = self.fit_size(name, 17.0, 11.0, 330.0);
        let (wide, y) = (self.ui.measure(name, size, true) + 28.0, area.y - 10.0);
        let left = if speaker.mouth.0 < x { area.x + area.w - wide * 0.86 } else { area.x - wide * 0.14 };
        let tag = Panel::new([(left + 6.0, y), (left + wide, y - 3.0), (left + wide - 6.0, y + 26.0), (left, y + 28.0)]);
        tag.fill(&self.ui, col, poly::lerp_c(col, INK, 0.45));
        tag.border(&self.ui, 3.0, INK);
        self.ui.text_bold(name, left + wide * 0.5, y + 19.0, size, WHITE, INK, Align::Center);
        area
    }
}

fn place(speaker: &Speaker) -> (f32, f32, bool) {
    let x = speaker.home.0;
    if let Some(shoulder) = speaker.alone {
        let right = x <= VW * 0.5;
        let room = if right { VW - x } else { x } - shoulder - MARGIN;
        if room >= ROOM {
            let wide = room.min(560.0);
            let near = shoulder + wide * 0.5 + (room - wide) * 0.3;
            return (if right { x + near } else { x - near }, wide - TEXT_SIZE * 3.4, true);
        }
    }
    ((x * 0.45 + VW * 0.275).clamp(430.0, VW - 430.0), 640.0, false)
}

fn tail_tip(from: (f32, f32), mouth: (f32, f32)) -> (f32, f32) {
    let (dx, dy) = (mouth.0 - from.0, (mouth.1 - from.1).min(-1.0));
    let reach = TAIL / dy.abs().max(TAIL);
    (from.0 + (dx * reach).clamp(-TAIL * 1.6, TAIL * 1.6), from.1 + dy * reach)
}

pub(super) fn hint(kind: u8, last: bool) -> &'static str {
    if kind == 0 {
        return tr3(
            "ENTER/A avançar · START pular · ESC/B voltar",
            "ENTER/A next · START skip · ESC/B back",
            "ENTER/A avanzar · START saltar · ESC/B volver",
        );
    }
    if last {
        tr3("ENTER/A voltar ao menu · ESC/START pular", "ENTER/A back to menu · ESC/START skip", "ENTER/A volver al menú · ESC/START saltar")
    } else {
        tr3("ENTER/A avançar · ESC/START pular", "ENTER/A next · ESC/START skip", "ENTER/A avanzar · ESC/START saltar")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tail_points_at_the_speaker_without_crossing_the_scene() {
        for mouth in [(200.0, 180.0), (1100.0, 300.0), (640.0, 560.0)] {
            let from = (640.0, 600.0);
            let tip = tail_tip(from, mouth);
            assert!(tip.1 < from.1 && from.1 - tip.1 <= TAIL + 0.01);
            assert!((tip.0 - from.0) * (mouth.0 - from.0) >= 0.0);
        }
    }

    #[test]
    fn a_balloon_beside_a_lone_speaker_stays_on_screen_and_off_the_face() {
        for x in [200.0, 480.0, 640.0, 700.0, 1000.0] {
            let speaker = Speaker { mouth: (x, 200.0), home: (x, 200.0), alone: Some(180.0) };
            let (at, wide, beside) = place(&speaker);
            assert!(beside);
            let half = (wide + TEXT_SIZE * 2.7) * 0.5;
            assert!(at - half >= 20.0 && at + half <= VW - 20.0, "{x}: {at} {wide}");
            assert!((at - x).abs() - half >= 150.0, "{x}: {at} {wide}");
        }
        let crowded = Speaker { mouth: (300.0, 200.0), home: (300.0, 200.0), alone: None };
        assert!(!place(&crowded).2);
    }
}

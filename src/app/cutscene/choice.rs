use super::direction::{self, Beat};
use super::fate::{self, FORK};
use super::fate_offers::{offers, Offer, Road};
use super::{panel, plates, stagecraft};
use crate::app::{alpha, App, Screen};
use crate::comic::panel::Panel;
use crate::comic::{spring_in, CREAM, INK};
use crate::controls::nav;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::poly;
use crate::ui::*;

const RIGHT: f32 = 1194.0;
const BOTTOM: f32 = 552.0;
const CARD: (f32, f32) = (560.0, 92.0);
const GAP: f32 = 14.0;
const HOT_REACH: f32 = 22.0;
const DEALT_AFTER: f32 = 0.09;
const STEADY: f32 = 0.45;

fn slot(index: usize, count: usize) -> Rect {
    let (w, h) = CARD;
    let y = BOTTOM - (count - index) as f32 * (h + GAP) + GAP;
    Rect::new(RIGHT - w, y, w, h)
}

impl App {
    pub(super) fn choice_screen(&mut self, kind: u8, cursor: usize, t: f32) {
        let hero = self.sel.0;
        let Some(boss) = self.scene_boss(kind) else {
            return self.cutscene_done(kind);
        };
        let names = self.fate_names(kind, hero, boss);
        let (script, chapter) = (fate::script(kind, &names), fate::chapter(kind, &names));
        let options = offers(kind, &names, &self.weighed_roads(kind));
        let Some(said) = script.first().filter(|_| !options.is_empty()) else {
            return self.cutscene_done(kind);
        };
        let cursor = cursor.min(options.len() - 1);
        let mut t = t + get_frame_time();
        let boss_id = self.reg.chars[boss]
            .id
            .trim_start_matches("umf:")
            .to_string();
        let set = plates::for_scene(&boss_id, kind);
        plates::warm(set);
        let beat = Beat {
            kind,
            page: 0,
            pages: 1,
            who: said.who,
            turn: 0,
            ally: false,
            form: 1,
        };
        let shot = direction::direct(&beat, set);
        let cast = self.scene_cast(kind, hero, boss);
        self.play_shot(&shot, &beat, &cast, t);
        let tone = rgb(self.reg.chars[boss].color);
        self.scene_bars((&chapter.0, &chapter.1), tone, 0, 1);
        let (name, color, speaker) = match said.who {
            2 => (self.reg.chars[boss].name.to_uppercase(), tone, Some(boss)),
            0 => (
                tr3("NARRADOR", "NARRATOR", "NARRADOR").to_string(),
                hex("#a49cc0"),
                None,
            ),
            who => self.scene_guest(kind, who),
        };
        self.scene_panel(
            &name,
            color,
            said,
            t,
            speaker.map(|index| (index, super::actors::veil(&shot, said.who))),
        );
        let (typed, done) = panel::spoken(said, t);
        let ready = done
            .then_some(t - (typed as f32 / panel::LETTERS_PER_SECOND))
            .unwrap_or(0.0);
        if done {
            for (index, option) in options.iter().enumerate() {
                self.choice_card(
                    option,
                    slot(index, options.len()),
                    index == cursor,
                    ready - index as f32 * DEALT_AFTER,
                );
            }
        }
        self.ui.text(
            tr3(
                "Cima/Baixo escolhe · Enter/A confirma",
                "Up/Down chooses · Enter/A confirms",
                "Arriba/Abajo elige · Enter/A confirma",
            ),
            1240.0,
            702.0,
            14.0,
            alpha(WHITE, 0.6),
            Align::Right,
            false,
        );
        let touched = (0..options.len()).find(|&index| {
            let Rect { x, y, w, h } = slot(index, options.len());
            done && self.tapped_in(x, y, w, h)
        });
        let confirmed = self.c.pressed(nav::OK | nav::START) || is_key_pressed(KeyCode::Space);
        if !done && (confirmed || self.tap_any()) {
            t = typed_by(said);
        } else if done && ready > STEADY && (confirmed || touched.is_some()) {
            self.audio.sfx("confirm");
            return self.fate_picks(options[touched.unwrap_or(cursor)].pick);
        }
        let step = if self.c.pressed(nav::DOWN | nav::RIGHT) {
            1
        } else if self.c.pressed(nav::UP | nav::LEFT) {
            options.len() - 1
        } else {
            0
        };
        let page = (cursor + step) % options.len();
        if page != cursor {
            self.audio.sfx("select");
        }
        self.screen = Screen::Cutscene { kind, page, t };
    }

    fn weighed_roads(&self, kind: u8) -> Vec<Road> {
        let Some(roads) = self.roads().filter(|_| kind == FORK) else {
            return vec![];
        };
        let hard = self.hard_road(roads);
        let weigh = |(side, &who): (usize, &usize)| Road {
            who,
            name: self.reg.chars[who].name.clone(),
            strength: self.strength(who).round() as i32,
            hard: side == hard,
        };
        roads.iter().enumerate().map(weigh).collect()
    }

    fn choice_card(&mut self, option: &Offer, at: Rect, hot: bool, since: f32) {
        let k = if crate::tweaks::current().reduce_motion {
            1.0
        } else {
            spring_in(since / 0.3)
        };
        let reach = if hot { HOT_REACH } else { 0.0 };
        let x = at.x - reach + (1.0 - k) * 620.0;
        let (w, h) = (at.w + reach, at.h);
        let sheet = Panel::new([
            (x + 16.0, at.y),
            (x + w, at.y - 4.0),
            (x + w - 12.0, at.y + h),
            (x, at.y + h + 4.0),
        ]);
        sheet.drop_shadow(&self.ui);
        let (top, bottom) = if hot {
            (CREAM, poly::lerp_c(CREAM, option.color, 0.5))
        } else {
            (
                Color::new(0.09, 0.06, 0.17, 0.93),
                Color::new(0.04, 0.02, 0.09, 0.95),
            )
        };
        sheet.fill(&self.ui, top, bottom);
        sheet.border(
            &self.ui,
            if hot { 4.0 } else { 2.5 },
            if hot { INK } else { alpha(option.color, 0.85) },
        );
        poly::solid(
            &Panel::new([
                (x + 16.0, at.y),
                (x + 30.0, at.y),
                (x + 14.0, at.y + h + 3.0),
                (x, at.y + h + 4.0),
            ])
            .screen(&self.ui),
            option.color,
        );
        let mut left = x + 44.0;
        if let Some(who) = option.face {
            let size = h - 16.0;
            self.face_tile(who, left, at.y + 8.0, size, 1.0);
            self.ui
                .rect_lines(left, at.y + 8.0, size, size, 2.0, option.color);
            left += size + 16.0;
        }
        let wide = x + w - 26.0 - left;
        let (title, text) = if hot {
            (INK, INK)
        } else {
            (stagecraft::light(option.color), WHITE)
        };
        self.ui.text(
            &option.title,
            left,
            at.y + 33.0,
            self.fit_size(&option.title, 25.0, 15.0, wide),
            title,
            Align::Left,
            true,
        );
        for (row, line) in crate::profile::wrap(&option.effect, wide, |line| {
            self.ui.measure(line, 17.0, false)
        })
        .iter()
        .take(2)
        .enumerate()
        {
            self.ui.text(
                line,
                left,
                at.y + 57.0 + row as f32 * 21.0,
                17.0,
                text,
                Align::Left,
                false,
            );
        }
    }
}

fn typed_by(said: &super::Page) -> f32 {
    said.text.chars().count() as f32 / panel::LETTERS_PER_SECOND
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cards_never_cover_each_other_the_dialogue_or_the_bars() {
        for count in 1..=3 {
            let cards: Vec<Rect> = (0..count).map(|index| slot(index, count)).collect();
            assert!(cards
                .windows(2)
                .all(|pair| pair[0].y + pair[0].h < pair[1].y));
            assert!(cards
                .iter()
                .all(|card| card.y > 60.0 && card.y + card.h <= BOTTOM && card.x > 600.0));
        }
    }
}

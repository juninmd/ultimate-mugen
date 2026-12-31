use super::comic_cast::{Figure, Look};
use super::*;
use crate::comic::balloon::Caption;
use crate::comic::burst::star;
use crate::comic::lettering::{sfx, Sfx};
use crate::comic::panel::{Focus, Panel};
use crate::comic::{spring_in, tone, INK};
use crate::poly;
use crate::render::still::Still;

#[path = "journey/layout.rs"]
mod layout;

pub(super) const MOST_KEPT: usize = 10;
const STEP: f32 = 0.18;
const WIN: i32 = 181;
const GOLD: Color = Color::new(1.0, 0.82, 0.25, 1.0);

#[derive(Default)]
pub struct Journey {
    taken: bool,
    moments: Vec<Moment>,
    last: Option<(usize, Still)>,
}

struct Moment {
    feat: Feat,
    scene: String,
    accent: Color,
    foe: String,
    still: Still,
}

#[derive(Clone, Debug, PartialEq)]
struct Feat {
    mode: Mode,
    hero: String,
    step: usize,
}

impl Feat {
    fn outlives(&self, new: &Feat) -> bool {
        self.mode == new.mode && self.hero == new.hero && self.step < new.step
    }
}

pub(super) struct Masthead<'a> {
    pub title: &'a str,
    pub stamp: &'a str,
    pub area: Rect,
}

impl App {
    fn feat_underway(&self) -> Option<(Feat, Color)> {
        if self.replaying.is_some() {
            return None;
        }
        let hero = self.player_char_id();
        match self.mode {
            Mode::Story => {
                let run = self.story.as_ref().filter(|run| run.is_boss_fight())?;
                let [r, g, b] = run.stage_accent();
                Some((
                    Feat {
                        mode: self.mode,
                        hero,
                        step: run.stage,
                    },
                    Color::new(r, g, b, 1.0),
                ))
            }
            Mode::Arcade => {
                let run = self.arcade.as_ref()?;
                Some((
                    Feat {
                        mode: self.mode,
                        hero,
                        step: run.index,
                    },
                    rgb(self.reg.chars.get(self.sel.1)?.color),
                ))
            }
            _ => None,
        }
    }

    pub(crate) fn journey_watch(&mut self) {
        let Some(session) = self.session.as_ref() else {
            return;
        };
        if session.m.round_state != 3 || !session.m.won_by_ko {
            self.journey.taken &= session.m.round_state >= 3;
            self.journey.last = self
                .journey
                .last
                .take()
                .filter(|_| session.m.round_state >= 3);
            return;
        }
        if std::mem::replace(&mut self.journey.taken, true) || !self.mode.told_as_a_comic() {
            return;
        }
        let Ok(side) = usize::try_from(session.m.winner_side) else {
            return;
        };
        let Some(still) = Still::of_knockout(&mut self.g, &session.m, side) else {
            return;
        };
        self.journey.last = Some((side, still.clone()));
        let Some((feat, accent)) = self.feat_underway().filter(|_| side == 0) else {
            return;
        };
        let Some(session) = self.session.as_ref() else {
            return;
        };
        let foe = self
            .reg
            .chars
            .get(self.sel.1)
            .map_or(String::new(), |entry| entry.name.to_uppercase());
        let moments = &mut self.journey.moments;
        moments.retain(|moment| moment.feat.outlives(&feat));
        if moments.len() == MOST_KEPT {
            moments.remove(0);
        }
        moments.push(Moment {
            feat,
            scene: session.stage.id.to_string(),
            accent,
            foe,
            still,
        });
    }

    pub(super) fn journey_last(&self, side: usize) -> Option<&Still> {
        self.journey
            .last
            .as_ref()
            .filter(|(winner, _)| *winner == side)
            .map(|(_, still)| still)
    }

    fn journey_moments(&self) -> Vec<usize> {
        let hero = self.player_char_id();
        let own = |moment: &Moment| moment.feat.mode == self.mode && moment.feat.hero == hero;
        (0..self.journey.moments.len())
            .filter(|&i| own(&self.journey.moments[i]))
            .collect()
    }

    pub(super) fn journey_still(&mut self, step: usize, panel: &Panel) -> bool {
        let Some(at) = self
            .journey_moments()
            .into_iter()
            .find(|&i| self.journey.moments[i].feat.step == step)
        else {
            return false;
        };
        self.journey_picture(at, panel, 4.0);
        true
    }

    fn journey_picture(&mut self, at: usize, panel: &Panel, ink: f32) {
        let calm = crate::tweaks::current().reduce_motion;
        let scene = std::mem::take(&mut self.journey.moments[at].scene);
        let middle = panel.middle();
        if self.comic_thumb(
            panel,
            &scene,
            Focus::on(640.0, 440.0, 1.3),
            Color::new(0.8, 0.78, 0.86, 1.0),
        ) {
            set_clip(Some(&panel.screen(&self.ui)));
        } else {
            set_clip(Some(&panel.screen(&self.ui)));
            tone::sunburst(
                &self.ui,
                middle,
                16,
                if calm { 0.0 } else { self.ui.t * 0.05 },
                alpha(INK, 0.25),
            );
        }
        self.journey.moments[at].scene = scene;
        let moment = &self.journey.moments[at];
        moment
            .still
            .scene(&self.ui, panel.bounds(), moment.accent, ink);
        set_clip(None);
    }

    pub(super) fn journey_strip(&mut self, corner: (f32, f32), t: f32) {
        for (order, at) in self.journey_moments().into_iter().take(8).enumerate() {
            let since = if crate::tweaks::current().reduce_motion {
                99.0
            } else {
                t - order as f32 * STEP
            };
            if since <= 0.0 {
                continue;
            }
            let shown = layout::strip(corner, order).arriving(since, (460.0, 0.0));
            let color = self.journey.moments[at].accent;
            shown.drop_shadow(&self.ui);
            shown.fill(&self.ui, color, poly::lerp_c(INK, color, 0.3));
            self.journey_picture(at, &shown, 1.5);
            shown.border(&self.ui, 3.0, INK);
        }
    }

    pub(super) fn journey_told(&self) -> bool {
        !self.journey_moments().is_empty()
    }

    pub(super) fn journey_cover(&mut self, masthead: &Masthead, accent: Color, t: f32) {
        let moments = self.journey_moments();
        let (cover, panels) = layout::cover(masthead.area, moments.len());
        for (order, (&at, panel)) in moments.iter().zip(&panels).enumerate() {
            let since = t - order as f32 * STEP;
            if since <= 0.0 {
                continue;
            }
            let from = if panel.middle().0 < cover.middle().0 {
                -620.0
            } else {
                620.0
            };
            let shown = panel.arriving(since, (from, 0.0));
            let color = self.journey.moments[at].accent;
            shown.drop_shadow(&self.ui);
            shown.fill(&self.ui, color, poly::lerp_c(INK, color, 0.3));
            self.journey_picture(at, &shown, 2.5);
            shown.border(&self.ui, 4.0, INK);
            let area = shown.bounds();
            let foe = format!("K.O. · {}", self.journey.moments[at].foe);
            let size = self.fit_size(&foe, 14.0, 8.0, area.w * 0.6);
            Caption {
                text: &foe,
                x: area.x + 12.0,
                y: area.y + area.h - size * 1.92 - 16.0,
                wide: area.w,
                size,
            }
            .draw(&self.ui, since - 0.15);
        }
        self.journey_hero(
            masthead,
            &cover,
            accent,
            t - panels.len() as f32 * STEP * 0.5,
        );
    }

    fn journey_hero(&mut self, masthead: &Masthead, cover: &Panel, accent: Color, t: f32) {
        if t <= 0.0 {
            return;
        }
        let who = self.sel.0;
        let (own, clock) = (rgb(self.reg.chars[who].color), self.preview_t);
        let shown = cover.arriving(t, (0.0, 420.0));
        let area = shown.bounds();
        let (cx, base) = (area.x + area.w / 2.0, area.y + area.h);
        shown.drop_shadow(&self.ui);
        shown.fill(&self.ui, GOLD, own);
        set_clip(Some(&shown.screen(&self.ui)));
        let turn = if crate::tweaks::current().reduce_motion {
            0.0
        } else {
            self.ui.t * 0.07
        };
        tone::sunburst(
            &self.ui,
            (cx, area.y + area.h * 0.55),
            20,
            turn,
            Color::new(1.0, 1.0, 1.0, 0.3),
        );
        tone::halftone(
            &self.ui,
            Rect::new(area.x, area.y + area.h * 0.45, area.w, area.h * 0.55),
            tone::Dense::Bottom,
            alpha(INK, 0.5),
        );
        self.comic_figure(
            &Figure {
                who,
                pose: WIN,
                x: cx,
                bottom: base + area.h * 0.06,
                tall: area.h * 0.82,
                mirror: false,
                look: Look::Inked(WHITE),
            },
            clock,
        );
        set_clip(None);
        shown.border(&self.ui, 5.0, INK);
        let size = self.fit_size(masthead.title, 58.0, 20.0, area.w * 0.86);
        let x = cx - self.ui.measure(masthead.title, size, true) * 0.52;
        sfx(
            &self.ui,
            &Sfx {
                text: masthead.title,
                x,
                y: area.y + size * 1.15,
                size,
                slope: 0.0,
                fill: accent,
                edge: INK,
            },
            t - 0.25,
        );
        let name = self.reg.chars[who].name.to_uppercase();
        let size = self.fit_size(&name, 40.0, 18.0, area.w * 0.8);
        self.ui
            .text_bold(&name, cx, base - 18.0, size, WHITE, INK, Align::Center);
        self.journey_stamp(
            masthead.stamp,
            (area.x + area.w - 58.0, base - 172.0),
            t - 0.7,
        );
    }

    fn journey_stamp(&self, stamp: &str, (x, y): (f32, f32), t: f32) {
        if t <= 0.0 || stamp.is_empty() {
            return;
        }
        let k = 2.0 - spring_in(t / 0.3);
        let ui = &self.ui;
        star(ui, (x, y), 74.0 * k, Color::new(0.9, 0.12, 0.14, 1.0));
        for (row, word) in stamp.split(' ').enumerate() {
            let size = if row == 0 { 19.0 } else { 46.0 };
            ui.text_bold(
                word,
                x,
                y - 14.0 + row as f32 * 38.0,
                size * k,
                WHITE,
                INK,
                Align::Center,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feat(mode: Mode, hero: &str, step: usize) -> Feat {
        Feat {
            mode,
            hero: hero.into(),
            step,
        }
    }

    #[test]
    fn a_new_run_drops_the_pictures_of_the_old_one() {
        let old = [0, 1, 2, 3].map(|step| feat(Mode::Story, "hero", step));
        let kept = |new: &Feat| old.iter().filter(|moment| moment.outlives(new)).count();
        assert_eq!(kept(&feat(Mode::Story, "hero", 0)), 0);
        assert_eq!(kept(&feat(Mode::Story, "hero", 4)), 4);
        assert_eq!(kept(&feat(Mode::Story, "hero", 2)), 2);
        assert_eq!(kept(&feat(Mode::Story, "another", 4)), 0);
        assert_eq!(kept(&feat(Mode::Arcade, "hero", 4)), 0);
    }
}

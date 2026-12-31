use super::*;
use crate::i18n::tr3;

use direction::Beat;
use std::sync::Arc;
use ume_engine::chardef::CharDef;

mod actors;
#[path = "cutscene/ally.rs"]
mod ally;
#[path = "cutscene/ally_pick.rs"]
mod ally_pick;
mod backdrop;
mod bloom;
#[path = "cutscene/boss_intro.rs"]
mod boss_intro;
#[path = "cutscene/boss_pick.rs"]
mod boss_pick;
mod bust;
mod caldera;
mod casting;
mod champion_pick;
mod choice;
#[path = "cutscene/climax.rs"]
mod climax;
mod court;
#[path = "cutscene/direction.rs"]
mod direction;
#[path = "cutscene/effects.rs"]
mod effects;
#[path = "cutscene/endings.rs"]
mod endings;
mod eyes;
pub(crate) mod fate;
mod fate_cast;
mod fate_offers;
mod ghost_deck;
mod impact;
pub(crate) mod interlude;
mod lights;
mod memories;
mod mirage;
mod moonless;
#[path = "cutscene/panel.rs"]
mod panel;
#[path = "cutscene/pick_strip.rs"]
mod pick_strip;
#[path = "cutscene/plates.rs"]
mod plates;
pub(crate) mod possession;
mod rival;
mod skip;
mod skyfall;
#[path = "cutscene/stagecraft.rs"]
mod stagecraft;
mod storm;
#[path = "cutscene/story.rs"]
mod story;
pub(crate) mod story_chapters;
#[path = "cutscene/titles.rs"]
pub(crate) mod titles;
mod toll;
mod transition;
mod weather;
mod whiteout;

pub struct Page {
    pub who: u8,
    pub text: String,
}
pub(crate) fn pg(who: u8, text: impl Into<String>) -> Page {
    Page {
        who,
        text: crate::i18n::cutscene_lines::shown(&text.into()).to_string(),
    }
}

pub fn script(kind: u8, hero: &str, hero_quote: &str, boss: &str, boss_line: &str) -> Vec<Page> {
    script_for(kind, hero, hero, hero_quote, boss, boss_line)
}

fn guess_boss_id(name: &str) -> &str {
    let lower = name.strip_prefix("umf:").unwrap_or(name).to_lowercase();
    for id in crate::boss::FINAL_BOSSES {
        if lower.contains(id) || (id == "byakuren" && lower.contains("kuchiki")) {
            return id;
        }
    }
    ""
}

pub fn script_for(
    kind: u8,
    hero_id: &str,
    hero: &str,
    hero_quote: &str,
    boss: &str,
    boss_line: &str,
) -> Vec<Page> {
    script_for_boss(
        kind,
        hero_id,
        hero,
        hero_quote,
        guess_boss_id(boss),
        boss,
        boss_line,
    )
}

pub fn script_for_boss(
    kind: u8,
    hero_id: &str,
    hero: &str,
    hero_quote: &str,
    boss_id: &str,
    boss_name: &str,
    boss_line: &str,
) -> Vec<Page> {
    let id = crate::boss::clean_id(boss_id);
    match kind {
        0 => story::opening_script(hero_id, hero),
        1 | 2 | 3 | 4 | 5 => {
            if crate::boss::profile(id).is_some() && id != "oboro" {
                crate::boss::dialogue::script(kind, hero, hero_quote, id, boss_name, boss_line)
                    .into_iter()
                    .map(|p| Page {
                        who: p.who,
                        text: p.text,
                    })
                    .collect()
            } else if kind == 1 {
                story::preboss_script(hero_id, boss_name, boss_line)
            } else if kind == 3 {
                story::awakening_script(hero_id, hero)
            } else if kind == 4 {
                climax::climax_script(hero_id, hero, boss_name)
            } else if kind == 5 {
                climax::defeat_script(hero_id, hero, boss_name)
            } else {
                endings::ending_script(hero_id, hero, hero_quote)
            }
        }
        21 if id == "garan" => caldera::script(hero_id, boss_name),
        21 if id == "marlow" => ghost_deck::script(hero_id, boss_name),
        21 if id == "valdric" => skyfall::script(hero_id, boss_name),
        21 if id == "sylene" => whiteout::script(hero_id, boss_name),
        21 if id == "shion" => moonless::script(hero_id, boss_name),
        21 if id == "suzume" => mirage::script(hero_id, boss_name),
        21 if id == "kaname" => toll::script(hero_id, boss_name),
        21 if id == "byakuren" => bloom::script(hero_id, boss_name),
        arcade::AUDIENCE => court::script(hero_id, boss_name),
        21 => storm::script(hero_id, boss_name),
        10 => rival::script(hero_id, hero, id, boss_name),
        _ => endings::ending_script(hero_id, hero, hero_quote),
    }
}

impl App {
    pub(super) fn cutscene(&mut self) {
        let Screen::Cutscene {
            kind,
            mut page,
            mut t,
        } = self.screen
        else {
            return;
        };
        if kind == 6 {
            self.route_storyboard_screen();
            return;
        }
        if nemesis::is_page(kind) {
            self.nemesis_page(kind, t);
            return;
        }
        if kind == arcade::ALLY_PICK {
            self.ally_pick_screen(page, t);
            return;
        }
        if kind == arcade::BOSS_PICK {
            self.boss_pick_screen(page, t);
            return;
        }
        if kind == possession::CHAMPION_PICK {
            self.champion_pick_screen(page, t);
            return;
        }
        if fate::is_choice(kind) {
            self.choice_screen(kind, page, t);
            return;
        }
        if kind == crate::app::arcade::rivalry::RIVAL_AFTER {
            self.rivalry_choice_screen(kind, page, t);
            return;
        }
        if arcade::boss_intro::is(kind) {
            self.boss_intro_card(t);
            return;
        }
        if kind == arcade::chronicle::ARCADE_CHRONICLE {
            self.arcade_chronicle_screen(t);
            return;
        }
        if arcade::destiny::is(kind) {
            self.destiny_pick_screen(page, t);
            return;
        }
        let hero = self.sel.0;
        let Some(boss) = self.scene_boss(kind) else {
            self.cutscene_done(kind);
            return;
        };
        let boss_id = self.reg.chars[boss]
            .id
            .trim_start_matches("umf:")
            .to_string();
        let script = self.scene_script(kind, hero, boss);
        if page >= script.len() {
            self.cutscene_played(kind);
            return;
        }
        let set = plates::for_scene(&boss_id, kind);
        plates::warm(set);
        let cur = &script[page];
        let beat = Beat {
            kind,
            page,
            pages: script.len(),
            who: cur.who,
            turn: script[..page].iter().filter(|p| p.who == cur.who).count(),
            ally: self.arcade_ally().is_some(),
            form: direction::boss_form(&boss_id, kind, page),
        };
        let shot = direction::direct(&beat, set);
        if t == 0.0 {
            if let Some(cue) = effects::cue(shot.effect) {
                self.audio.sfx(cue);
            }
        }
        t += get_frame_time();
        let cast = self.scene_cast(kind, hero, boss);
        self.play_shot(&shot, &beat, &cast, t);
        self.scene_journey(&beat, t);
        let (hero_name, boss_name) = (
            self.reg.chars[hero].name.clone(),
            self.reg.chars[boss].name.clone(),
        );
        let hero_col = rgb(self.reg.chars[hero].color);
        let boss_col =
            titles::tone(&boss_id, beat.form).unwrap_or_else(|| rgb(self.reg.chars[boss].color));
        let titles = self.scene_titles(kind, hero, boss);
        let chapter = &titles.chapter;
        self.scene_bars((&chapter.0, &chapter.1), boss_col, page, script.len());
        if shot.titled {
            let card = &titles.card;
            self.scene_card((&card.0, &card.1), boss_col, t);
        }
        let (name, col, speaker) = match cur.who {
            1 => (hero_name.to_uppercase(), hero_col, Some(hero)),
            2 => (
                titles::speaker(beat.form, &boss_id, &boss_name),
                boss_col,
                Some(boss),
            ),
            3..=5 => self.scene_guest(kind, cur.who),
            _ => (
                tr3("NARRADOR", "NARRATOR", "NARRADOR").to_string(),
                hex("#a49cc0"),
                None,
            ),
        };
        self.scene_panel(
            &name,
            col,
            cur,
            t,
            speaker.map(|index| (index, actors::veil(&shot, cur.who))),
        );
        self.ui.text(
            panel::hint(kind, kind == 2 && page + 1 == script.len()),
            1240.0,
            702.0,
            14.0,
            Color::new(1.0, 1.0, 1.0, 0.45),
            Align::Right,
            false,
        );
        if kind == 0 {
            if let Some(txt) = self
                .sp
                .as_ref()
                .and_then(|sp| sp.intro_text((t * 60.0) as i64))
            {
                self.ui.text(
                    &txt,
                    VW / 2.0,
                    96.0,
                    26.0,
                    hex("#ffcc33"),
                    Align::Center,
                    true,
                );
            }
        }
        let adv = self.c.pressed(nav::OK) || self.tap_any() || is_key_pressed(KeyCode::Space);
        if arcade::intro_back_returns_to_select(kind) && self.c.pressed(nav::BACK) {
            self.screen = self.arcade_cancel_to_select();
            return;
        }
        let skip = if kind == 0 {
            self.skip_chip_start()
        } else {
            self.skip_chip()
        };
        if skip || self.c.pressed(nav::START) || (kind != 0 && self.c.pressed(nav::BACK)) {
            self.cutscene_done(kind);
            return;
        }
        if adv {
            if !panel::spoken(cur, t).1 {
                t = 99.0;
            } else {
                page += 1;
                t = 0.0;
                self.audio.sfx("select");
            }
        }
        if let Screen::Cutscene { .. } = self.screen {
            self.screen = Screen::Cutscene { kind, page, t };
        }
    }

    fn cutscene_played(&mut self, kind: u8) {
        if [2, fate::CROWNED].contains(&kind) && self.next_boss().is_some() {
            self.screen = Screen::Cutscene {
                kind: interlude::AFTER,
                page: 0,
                t: 0.0,
            };
            return;
        }
        self.cutscene_done(kind);
    }

    pub(crate) fn cutscene_done(&mut self, kind: u8) {
        if kind == 6 {
            self.route_storyboard_done();
            return;
        }
        if kind == arcade::chronicle::ARCADE_CHRONICLE {
            self.arcade_chronicle_done();
            return;
        }
        if kind == story_chapters::STORY_BOSS_CHAPTER {
            self.story_boss_chapter_done();
            return;
        }
        if kind == 0 {
            self.begin_arcade_first_fight();
            return;
        }
        if kind == 1 && self.offers_ally() {
            self.screen = Screen::Cutscene {
                kind: arcade::ALLY_PICK,
                page: 0,
                t: 0.0,
            };
            return;
        }
        if kind == possession::POSSESSION {
            self.choose_champion();
            return;
        }
        if ![5, possession::FREED].contains(&kind) && !fate::is(kind) {
            plates::release();
        }
        if kind == 10 {
            let hero = crate::boss::clean_id(&self.reg.chars[self.sel.0].id);
            let rival = crate::boss::clean_id(&self.reg.chars[self.sel.1].id);
            let _ = crate::modes::rivalry::note_pre(&hero, &rival);
        }
        if self.falls_asleep(kind) || self.fate_moves_on(kind) {
            return;
        }
        self.screen = match kind {
            interlude::WATCH | interlude::DAWN | interlude::EVE if self.rival_waits() => {
                Screen::Cutscene {
                    kind: 10,
                    page: 0,
                    t: 0.0,
                }
            }
            1 | 3 | 4 | 7 | 10 | 21 | arcade::AUDIENCE | arcade::ALLY_PICK => {
                Screen::Vs { t: 0.0, step: 0 }
            }
            interlude::WATCH..=interlude::RISE
            | interlude::DAWN
            | possession::CHALLENGER
            | possession::TOGETHER => Screen::Vs { t: 0.0, step: 0 },
            possession::FREED => Screen::Cutscene {
                kind: self.phase_scene(self.arcade_boss_phase()),
                page: 0,
                t: 0.0,
            },
            5 => {
                self.start_arcade_destiny_or(2);
                return;
            }
            _ => {
                if self.arcade_show_chronicle(crate::app::arcade::chronicle::ChronicleNext::Menu) {
                    return;
                }
                self.replaying = None;
                self.session = None;
                self.team = None;
                self.arcade = None;
                Screen::Menu {
                    cur: menu_return::slot(),
                }
            }
        };
    }
}

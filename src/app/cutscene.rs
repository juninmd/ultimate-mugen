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
#[path = "cutscene/boss_pick.rs"]
mod boss_pick;
#[path = "cutscene/climax.rs"]
mod climax;
#[path = "cutscene/direction.rs"]
mod direction;
#[path = "cutscene/effects.rs"]
mod effects;
#[path = "cutscene/endings.rs"]
mod endings;
mod eyes;
mod impact;
mod lights;
mod memories;
mod transition;
mod weather;
#[path = "cutscene/panel.rs"]
mod panel;
#[path = "cutscene/pick_strip.rs"]
mod pick_strip;
#[path = "cutscene/plates.rs"]
mod plates;
mod rival;
mod storm;
mod skip;
#[path = "cutscene/stagecraft.rs"]
mod stagecraft;
#[path = "cutscene/story.rs"]
mod story;
#[path = "cutscene/titles.rs"]
mod titles;

pub struct Page {
    pub who: u8,
    pub text: String,
}
pub(self) fn pg(who: u8, text: impl Into<String>) -> Page {
    Page { who, text: crate::i18n::cutscene_lines::shown(&text.into()).to_string() }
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

pub fn script_for(kind: u8, hero_id: &str, hero: &str, hero_quote: &str, boss: &str, boss_line: &str) -> Vec<Page> {
    script_for_boss(kind, hero_id, hero, hero_quote, guess_boss_id(boss), boss, boss_line)
}

pub fn script_for_boss(kind: u8, hero_id: &str, hero: &str, hero_quote: &str, boss_id: &str, boss_name: &str, boss_line: &str) -> Vec<Page> {
    let id = crate::boss::clean_id(boss_id);
    match kind {
        0 => story::opening_script(hero_id, hero),
        1 | 2 | 3 | 4 | 5 => {
            if crate::boss::profile(id).is_some() && id != "oboro" {
                crate::boss::dialogue::script(kind, hero, hero_quote, id, boss_name, boss_line)
                    .into_iter()
                    .map(|p| Page { who: p.who, text: p.text })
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
        21 => storm::script(hero_id, boss_name),
        10 => rival::script(hero_id, hero, id, boss_name),
        _ => endings::ending_script(hero_id, hero, hero_quote),
    }
}

impl App {
    fn native_quote(&self, i: usize, boss_line: bool) -> String {
        match &self.reg.chars[i].src {
            crate::registry::Src::Native(nc) => {
                crate::i18n::fighter_lines::shown(if boss_line { nc.intro.as_deref() } else { nc.win_quote.as_deref() }.unwrap_or_default()).to_string()
            }
            _ => String::new(),
        }
    }

    fn scene_fighter(&self, index: usize, pal: i32, preview: bool) -> Option<Arc<CharDef>> {
        let entry = &self.reg.chars[index];
        if entry.mugen {
            return entry.stream_full(pal);
        }
        #[cfg(target_arch = "wasm32")]
        let preview = preview || !matches!(crate::web_sprites::ready(entry), Ok(true));
        if preview { entry.load_preview(pal).ok() } else { entry.load(pal).ok() }
    }

    fn scene_cast(&self, kind: u8, hero: usize, boss: usize) -> actors::Cast {
        let opening = kind == 0;
        actors::Cast {
            hero: self.scene_fighter(hero, self.side_pal(0), opening),
            boss: self.scene_fighter(boss, self.side_pal(1), opening),
            ally: self.arcade_ally().and_then(|ally| self.scene_fighter(ally, 1, false)),
        }
    }

    fn scene_script(&self, kind: u8, hero: usize, boss: usize) -> Vec<Page> {
        let (hero_id, hero_name) = (&self.reg.chars[hero].id, &self.reg.chars[hero].name);
        let ally = self.arcade_ally().map(|i| &self.reg.chars[i]);
        if let (7, Some(ally)) = (kind, ally) {
            return ally::arrival_script(&ally.id, hero_name);
        }
        let boss_id = self.reg.chars[boss].id.clone();
        let mut script = script_for_boss(kind, hero_id, hero_name, &self.native_quote(hero, false), &boss_id, &self.reg.chars[boss].name, &self.native_quote(boss, true));
        if let (2, Some(ally)) = (kind, ally) {
            script.insert(script.len() - 1, ally::farewell_page(hero_name, &ally.name));
        }
        script
    }

    pub(super) fn cutscene(&mut self) {
        let Screen::Cutscene { kind, mut page, mut t } = self.screen else { return; };
        if kind == 6 { self.route_storyboard_screen(); return; }
        if nemesis::is_page(kind) { self.nemesis_page(kind, t); return; }
        if kind == arcade::ALLY_PICK { self.ally_pick_screen(page, t); return; }
        if kind == arcade::BOSS_PICK { self.boss_pick_screen(page, t); return; }
        let hero = self.sel.0;
        let Some(boss) = (if kind == 0 { self.boss_idx() } else { Some(self.sel.1) }) else { self.cutscene_done(kind); return; };
        let boss_id = self.reg.chars[boss].id.trim_start_matches("umf:").to_string();
        let script = self.scene_script(kind, hero, boss);
        if page >= script.len() { self.cutscene_done(kind); return; }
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
            if let Some(cue) = effects::cue(shot.effect) { self.audio.sfx(cue); }
        }
        t += get_frame_time();
        let cast = self.scene_cast(kind, hero, boss);
        self.play_shot(&shot, &beat, &cast, t);
        self.scene_journey(&beat, t);
        let (hero_name, boss_name) = (self.reg.chars[hero].name.clone(), self.reg.chars[boss].name.clone());
        let ally = self.arcade_ally();
        let ally_name = ally.map(|i| self.reg.chars[i].name.clone()).unwrap_or_default();
        let hero_col = rgb(self.reg.chars[hero].color);
        let boss_col = match beat.form { 4 => hex("#4fe3d2"), 3 => hex("#00f0ff"), 2 => hex("#ffbe3d"), _ => rgb(self.reg.chars[boss].color) };
        let chapter = titles::chapter_title(kind, &hero_name, &boss_id, &boss_name);
        self.scene_bars((&chapter.0, &chapter.1), boss_col, page, script.len());
        if shot.titled {
            let card = titles::card(kind, &hero_name, &boss_id, &boss_name, &ally_name);
            self.scene_card((&card.0, &card.1), boss_col, t);
        }
        let (name, col) = match cur.who {
            1 => (hero_name.to_uppercase(), hero_col),
            2 => (titles::speaker(beat.form, &boss_id, &boss_name), boss_col),
            3 => (ally_name.to_uppercase(), ally.map_or(WHITE, |i| rgb(self.reg.chars[i].color))),
            _ => (tr3("NARRADOR", "NARRATOR", "NARRADOR").to_string(), hex("#a49cc0")),
        };
        let speaker = match cur.who { 1 => Some(hero), 2 => Some(boss), 3 => ally, _ => None };
        self.scene_panel(&name, col, cur, t, speaker);
        self.ui.text(panel::hint(kind, kind == 2 && page + 1 == script.len()), 1240.0, 702.0, 14.0, Color::new(1.0, 1.0, 1.0, 0.45), Align::Right, false);
        if kind == 0 {
            if let Some(txt) = self.sp.as_ref().and_then(|sp| sp.intro_text((t * 60.0) as i64)) {
                self.ui.text(&txt, VW / 2.0, 96.0, 26.0, hex("#ffcc33"), Align::Center, true);
            }
        }
        let adv = self.c.pressed(nav::OK) || self.tap_any() || is_key_pressed(KeyCode::Space);
        if arcade::intro_back_returns_to_select(kind) && self.c.pressed(nav::BACK) {
            self.screen = self.arcade_cancel_to_select();
            return;
        }
        let skip = if kind == 0 { self.skip_chip_start() } else { self.skip_chip() };
        if skip || self.c.pressed(nav::START) || (kind != 0 && self.c.pressed(nav::BACK)) {
            self.cutscene_done(kind);
            return;
        }
        if adv {
            if !panel::spoken(cur, t).1 { t = 99.0; } else { page += 1; t = 0.0; self.audio.sfx("select"); }
        }
        if let Screen::Cutscene { .. } = self.screen { self.screen = Screen::Cutscene { kind, page, t }; }
    }

    pub(crate) fn cutscene_done(&mut self, kind: u8) {
        if kind == 6 { self.route_storyboard_done(); return; }
        if kind == 0 {
            self.begin_arcade_first_fight();
            return;
        }
        if kind == 1 && self.offers_ally() {
            self.screen = Screen::Cutscene { kind: arcade::ALLY_PICK, page: 0, t: 0.0 };
            return;
        }
        if kind != 5 { plates::release(); }
        self.screen = match kind {
            1 | 3 | 4 | 7 | 10 | 21 | arcade::ALLY_PICK => Screen::Vs { t: 0.0, step: 0 },
            5 => Screen::Cutscene { kind: 2, page: 0, t: 0.0 },
            _ => {
                self.replaying = None;
                self.session = None;
                self.team = None;
                self.arcade = None;
                Screen::Menu { cur: menu_return::slot() }
            }
        };
    }
}

use super::*;

pub(super) struct Titles {
    pub chapter: (String, String),
    pub card: (String, String),
}

impl App {
    fn native_quote(&self, i: usize, boss_line: bool) -> String {
        match &self.reg.chars[i].src {
            crate::registry::Src::Native(nc) => crate::i18n::fighter_lines::shown(
                if boss_line {
                    nc.intro.as_deref()
                } else {
                    nc.win_quote.as_deref()
                }
                .unwrap_or_default(),
            )
            .to_string(),
            _ => String::new(),
        }
    }

    pub(super) fn scene_fighter(
        &self,
        index: usize,
        pal: i32,
        preview: bool,
    ) -> Option<Arc<CharDef>> {
        let entry = &self.reg.chars[index];
        if entry.mugen {
            return entry.stream_full(pal);
        }
        #[cfg(target_arch = "wasm32")]
        let preview = preview || !matches!(crate::web_sprites::ready(entry), Ok(true));
        if preview {
            entry.load_preview(pal).ok()
        } else {
            entry.load(pal).ok()
        }
    }

    pub(super) fn scene_cast(&self, kind: u8, hero: usize, boss: usize) -> actors::Cast {
        let opening = kind == 0;
        let far =
            (interlude::previewed(kind) || fate::foretold(kind)) && cfg!(target_arch = "wasm32");
        let [rival, shade] = self.scene_guests(kind);
        actors::Cast {
            hero: self.scene_fighter(hero, self.side_pal(0), opening),
            boss: self.scene_fighter(boss, self.side_pal(1), opening || far),
            ally: self
                .arcade_ally()
                .or(self.fate_friend(kind))
                .and_then(|ally| self.scene_fighter(ally, 1, false)),
            rival: rival.and_then(|rival| {
                self.scene_fighter(
                    rival,
                    self.side_pal(usize::from(interlude::is(kind) || fate::is(kind))),
                    false,
                )
            }),
            shade: shade.and_then(|shade| self.scene_fighter(shade, self.side_pal(0), false)),
        }
    }

    pub(super) fn scene_script(&self, kind: u8, hero: usize, boss: usize) -> Vec<Page> {
        let (hero_id, hero_name) = (&self.reg.chars[hero].id, &self.reg.chars[hero].name);
        let ally = self.arcade_ally().map(|i| &self.reg.chars[i]);
        if let (7, Some(ally)) = (kind, ally) {
            return ally::arrival_script(&ally.id, hero_name);
        }
        if super::story_chapters::is(kind) {
            let stage = self.story.as_ref().map(|r| r.stage).unwrap_or(0);
            let boss_id = &self.reg.chars[boss].id;
            let boss_name = &self.reg.chars[boss].name;
            return super::story_chapters::script(stage, boss_id, boss_name, hero_id, hero_name);
        }
        if interlude::is(kind) {
            let names = self.interlude_names(kind, hero, boss);
            return interlude::script(
                kind,
                &names,
                &self.reg.chars[boss].id,
                &self.native_quote(hero, false),
            );
        }
        if possession::is(kind) {
            return possession::script(kind, &self.possession_names(kind, hero, boss));
        }
        if fate::is(kind) {
            return fate::script(kind, &self.fate_names(kind, hero, boss));
        }
        let boss_id = self.reg.chars[boss].id.clone();
        let mut script = if kind == 2 {
            let rival_beaten = self.arcade.as_ref().is_some_and(|r| r.chronicle.rival_won);
            let no_continues = self
                .arcade
                .as_ref()
                .is_some_and(|r| r.chronicle.continues == 0);
            if let Some(s) = self.destiny_ending_script(rival_beaten, no_continues) {
                s
            } else {
                let base = script_for_boss(
                    kind,
                    hero_id,
                    hero_name,
                    &self.native_quote(hero, false),
                    &boss_id,
                    &self.reg.chars[boss].name,
                    &self.native_quote(boss, true),
                );
                crate::app::cutscene::endings::enrich_ending(
                    base,
                    hero_id,
                    hero_name,
                    rival_beaten,
                    no_continues,
                )
            }
        } else {
            script_for_boss(
                kind,
                hero_id,
                hero_name,
                &self.native_quote(hero, false),
                &boss_id,
                &self.reg.chars[boss].name,
                &self.native_quote(boss, true),
            )
        };
        if let (2, Some(ally)) = (kind, ally) {
            script.insert(script.len() - 1, ally::farewell_page(hero_name, &ally.name));
        }
        self.fate_edits(kind, &mut script);
        script
    }

    pub(super) fn name(&self, index: Option<usize>) -> &str {
        index.map_or("", |i| &self.reg.chars[i].name)
    }

    fn interlude_names(&self, kind: u8, hero: usize, boss: usize) -> interlude::Names<'_> {
        interlude::Names {
            hero: self.name(Some(hero)),
            boss: self.name(Some(boss)),
            rival: self.name(self.scene_guests(kind)[0]),
        }
    }

    fn possession_names(&self, kind: u8, hero: usize, boss: usize) -> possession::Names<'_> {
        possession::Names {
            hero_id: &self.reg.chars[hero].id,
            hero: self.name(Some(hero)),
            boss: self.name(Some(boss)),
            puppet: self.name(self.scene_guests(kind)[1]),
            eclipse: crate::boss::clean_id(&self.reg.chars[boss].id)
                == crate::boss::FINAL_BOSSES[0],
        }
    }

    pub(super) fn scene_titles(&self, kind: u8, hero: usize, boss: usize) -> Titles {
        let (hero_name, boss_name, boss_id) = (
            self.name(Some(hero)),
            self.name(Some(boss)),
            &self.reg.chars[boss].id,
        );
        if interlude::is(kind) {
            let names = self.interlude_names(kind, hero, boss);
            return Titles {
                chapter: interlude::chapter(kind, &names),
                card: interlude::card(kind, &names),
            };
        }
        if possession::is(kind) {
            let names = self.possession_names(kind, hero, boss);
            return Titles {
                chapter: possession::chapter(kind, &names),
                card: possession::card(kind, &names),
            };
        }
        if fate::is(kind) {
            let names = self.fate_names(kind, hero, boss);
            return Titles {
                chapter: fate::chapter(kind, &names),
                card: fate::card(kind, &names),
            };
        }
        if super::story_chapters::is(kind) {
            let stage = self.story.as_ref().map(|r| r.stage).unwrap_or(0);
            return Titles {
                chapter: super::story_chapters::chapter_title(stage, boss_name),
                card: super::story_chapters::card(stage, boss_name),
            };
        }
        Titles {
            chapter: titles::chapter_title(kind, hero_name, boss_id, boss_name),
            card: titles::card(
                kind,
                hero_name,
                boss_id,
                boss_name,
                self.name(self.arcade_ally()),
            ),
        }
    }

    pub(super) fn scene_guest(&self, kind: u8, who: u8) -> (String, Color, Option<usize>) {
        let [rival, shade] = self.scene_guests(kind);
        let (guest, color) = match who {
            interlude::RIVAL => (rival, None),
            interlude::SHADE => (shade, Some(hex("#b06cff"))),
            _ => (self.arcade_ally(), None),
        };
        let color = color
            .or(guest.map(|i| rgb(self.reg.chars[i].color)))
            .unwrap_or(WHITE);
        (self.name(guest).to_uppercase(), color, guest)
    }
}

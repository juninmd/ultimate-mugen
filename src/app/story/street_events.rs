use crate::app::App;
use crate::gfx::*;
use crate::story::events::{deal, forced, fork, words, Guest, Kind, Setup, StreetEvents};
use crate::story::StoryRun;
use crate::toolkit::comic::balloon::Caption;
use crate::ui::*;

const NEWS_X: f32 = 40.0;
const NEWS_Y: f32 = 136.0;
const NEWS_WIDE: f32 = 372.0;
const SIGN: (f32, f32, f32, f32) = (928.0, 176.0, 312.0, 48.0);
const SIGN_GAP: f32 = 58.0;
const TICK: f32 = 1.0 / 60.0;

impl App {
    fn story_guest_slot(&self, run: &StoryRun) -> Option<usize> {
        let stage = run.script_stage()?;
        let player = self.player_char_id();
        let taken =
            stage.alt_boss == player || stage.boss == player || stage.alt_boss == stage.boss;
        self.story_char(&stage.alt_boss).filter(|_| !taken)
    }

    fn story_guest(&self, slot: usize) -> Option<Guest> {
        let entry = &self.reg.chars[slot];
        #[cfg(target_arch = "wasm32")]
        if !crate::web_sprites::ready(entry).unwrap_or(false) {
            return None;
        }
        let def = entry.load(1).ok()?;
        Some(Guest {
            def,
            name: entry.name.clone(),
        })
    }

    pub(super) fn story_events(&self, run: &StoryRun, gated: bool) -> StreetEvents {
        let guest = self.story_guest_slot(run).is_some();
        let roads = match forced() {
            _ if run.is_boss_fight() => [None, None],
            _ if crate::story::pact::calms_street(&run.pacts, run.stage) => [None, None],
            Some(kind) => [Some(kind), None],
            None => fork(&deal(run.seed, run.stage, guest), run.wave),
        };
        self.story_events_on(run, roads, gated)
    }

    pub(crate) fn story_events_on(
        &self,
        run: &StoryRun,
        roads: [Option<Kind>; 2],
        gated: bool,
    ) -> StreetEvents {
        let wanted = roads.iter().flatten().any(|kind| kind.needs_guest());
        let guest = self
            .story_guest_slot(run)
            .filter(|_| wanted)
            .and_then(|slot| self.story_guest(slot));
        StreetEvents::new(Setup {
            seed: run.seed,
            stage: run.stage,
            wave: run.wave,
            roads,
            boss: run.is_boss_fight(),
            arena: run.stage_arena(),
            level: run.ai_level(self.ai_level),
            guest,
            gated,
        })
    }

    pub(super) fn story_street_hud(&self) {
        let Some(session) = self.session.as_ref() else {
            return;
        };
        let Some(events) = session.events.as_ref() else {
            return;
        };
        self.story_street_talk(&events.life.speech.lines);
        if let Some(news) = events.news.as_ref() {
            let t = news.age as f32 * TICK;
            let h = Caption {
                text: news.title,
                x: NEWS_X,
                y: NEWS_Y,
                wide: NEWS_WIDE,
                size: 25.0,
            }
            .draw(&self.ui, t);
            Caption {
                text: &news.text,
                x: NEWS_X + 14.0,
                y: NEWS_Y + h + 4.0,
                wide: NEWS_WIDE,
                size: 18.0,
            }
            .draw(&self.ui, t - 0.12);
        }
        if session.m.lanes.gate && events.waits_at_the_fork() {
            self.story_road_signs(events);
        }
    }

    fn story_road_signs(&self, events: &StreetEvents) {
        let (x, y, w, h) = SIGN;
        self.ui.text(
            words::choose_road(),
            x + w,
            y - 12.0,
            16.0,
            hex("#ffe08a"),
            Align::Right,
            true,
        );
        for (row, kind) in events.fork.into_iter().flatten().enumerate() {
            let top = y + row as f32 * SIGN_GAP;
            let chosen = (row == 1) == events.lower;
            let accent = if chosen {
                hex("#ffb02e")
            } else {
                hex("#5a5470")
            };
            self.ui.adapted_glass(x, top, w, h, accent, 1.0);
            let ink = if chosen { WHITE } else { hex("#a49cc0") };
            let way = if row == 0 { -1.0 } else { 1.0 };
            let (cx, cy) = (x + 26.0, top + h * 0.5);
            let arrow = [(-9.0, -way * 6.0), (9.0, -way * 6.0), (0.0, way * 9.0)]
                .map(|(dx, dy)| vec2(self.ui.x(cx + dx), self.ui.y(cy + dy)));
            crate::poly::solid(&arrow, accent);
            self.ui.text(
                words::label(kind),
                x + 50.0,
                cy + 7.0,
                20.0,
                ink,
                Align::Left,
                true,
            );
        }
    }
}

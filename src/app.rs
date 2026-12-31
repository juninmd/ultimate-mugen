//! Screens and game flow.
use crate::audio::Audio;
use crate::controls::{nav, Controls};
use crate::gfx::*;
use crate::registry::Registry;
use crate::render::{DrawOpts, Gfx, MatchRenderer};
use crate::session::{Pilot, Session};
use crate::settings::{Rules, Settings, WindowWatch, FX_LEVELS, IMPACT, QUALITY, RESOLUTIONS};
use crate::stages::Stage;
use crate::ui::*;
use std::fmt::Write;
use std::sync::Arc;
use ume_engine::ai::Ai;
use ume_engine::chardef::CharDef;

pub(crate) mod arcade;
pub(crate) mod cutscene;
mod fight_seed;
mod keyedit;
pub(crate) mod keyedit_note;
mod loading;
mod opaque_box;
pub(crate) use opaque_box::{opaque_box, opaque_box_above};
mod attract;
mod char_tuning_screen;
mod lite_tick;
mod market;
mod market_links;
mod market_text;
mod menu_brawl;
mod menu_epic;
mod menu_epic_front;
mod menu_fighters;
mod mugen_catalog;
mod mugen_gallery;
mod pause;
mod photo_mode;
mod photo_overlay;
mod portrait_bust;
mod portrait_shrink;
mod rating;
mod rating_badge;
mod replay_browser;
mod results_record;
mod results_stats;
mod select_author;
mod select_backdrop;
mod select_category;
mod select_chip_layout;
mod select_chips;
mod select_commands;
mod select_compare;
mod select_cursor;
mod select_grid;
mod select_grid_fx;
mod select_hero;
mod select_hero_art;
mod select_hero_card;
mod select_marks;
mod select_mode;
mod select_palette;
mod select_panel_fx;
mod select_profile;
mod select_roster;
mod select_rules;
mod select_scroll;
mod select_search;
mod select_slam;
mod select_squad;
mod select_stats;
mod select_tags;
mod select_team_chips;
mod select_thumb;
mod select_view;
mod settings_screen;
mod simple_hud;
mod story;
mod story_screen;
mod survival;
mod text_fit;
mod time_attack_hud;
mod tournament;
mod tournament_screen;
mod tower;
mod tower_screen;
mod trials_hud;
mod tutorial_hud;
mod update_banner;
mod versus;
mod versus_score;
mod vs_emblem;
mod vs_epic;
mod vs_lightning;
pub(crate) use select_rules::cycle_rules;
pub(crate) mod arena_limits;
mod arena_pick;
mod arena_rows;
pub(crate) mod arena_setup;
pub(crate) mod boss_pick;
mod boss_setup;
pub(crate) mod boss_squad;
mod difficulty;
mod face_tile;
mod fight_prompts;
mod first_fight_hint;
mod menu_device;
mod menu_focus;
mod menu_icons;
mod menu_return;
mod menu_tiles;
mod menu_view;
mod mode;
mod onboarding;
mod results_progress;
mod screen;
mod screen_fade;
mod select_lockin;
mod team;
pub use mode::Mode;
pub use screen::Screen;
pub use team::Team;
mod boss_load;
mod comic_cast;
mod epilogue_studio_screen;
mod fight_screen;
mod fighter_draw;
mod journey;
mod load_plan;
mod load_queue;
mod menu_screen;
mod mugen_sheet_story;
pub(crate) mod nemesis;
mod netplay_session;
mod results_comic;
mod results_epic;
mod results_screen;
mod stage_select;
mod story_studio_screen;
mod vs_bond;
mod vs_profile;
mod vs_screen;
mod warm_order;
mod win_line;
mod win_pose;
pub(crate) use epilogue_studio_screen::EpiState;
pub(crate) use story_studio_screen::StudioState;
pub(crate) mod arena3d;
mod boot_holo;
mod controls_guide;
mod controls_screen;
mod empty_art;
mod ghost;
mod holo_loading;
mod key_hint;
mod market_holo;
mod menu_bgm;
mod more_fighters;
mod mugen_only;
mod mugen_roster;
mod mugen_roster_nav;
mod mugen_sheet;
mod mugen_sheet_compat;
mod mugen_sheet_moves;
mod mugen_sheet_preview;
mod music_pick;
mod online_lobby;
#[cfg(target_arch = "wasm32")]
mod online_match;
#[cfg(any(target_arch = "wasm32", test))]
mod online_note;
#[cfg(target_arch = "wasm32")]
mod online_pick;
#[cfg(target_arch = "wasm32")]
mod online_wait;
mod player_card_card;
mod player_card_daily;
pub(crate) mod player_card_edit;
mod player_card_fighter;
mod player_card_lists;
mod player_card_progress;
mod player_card_screen;
mod replay_link;
pub(crate) mod replay_seek;
mod replay_transport;
mod team_repeat;
mod title_epic;
mod title_screen;
#[cfg(target_arch = "wasm32")]
mod web_import;
pub(crate) use keyedit::KeyEdit;

/// Fight assets prepared step by step behind the VS screen.
#[derive(Default)]
pub struct Pending {
    defs: [Vec<Arc<CharDef>>; 2],
    stage: Option<Stage>,
    stage_job: Option<crate::registry::StageJob>,
    sess: Option<Session>,
    jobs: Vec<crate::registry::LoadJob>,
    warm: loading::Warm,
    order: load_queue::LoadOrder,
}

/// Everything needed to re-simulate a finished fight: same fighters, stage and mode, plus the recorded inputs per slot.
#[derive(Clone)]
pub struct Replay {
    sel: (usize, usize, usize),
    mode: Mode,
    team: Option<Team>,
    rec: Vec<Vec<u32>>,
    rules: Rules,
    seed: u32,
    life: [f32; 2],
    pal: [i32; 2],
    team_pal: Vec<i32>,
    net: Option<crate::replays::NetplayConfig>,
}

const VIEW_ROWS: usize = 4;

fn clip(s: &str, n: usize) -> &str {
    s.char_indices().nth(n).map_or(s, |(i, _)| &s[..i])
}

pub struct App {
    pub reg: Registry,
    pub market: crate::market::Market,
    pub(crate) market_ui: market::MarketUi,
    pub ui: Ui,
    pub g: Gfx,
    pub c: Controls,
    pub audio: Audio,
    pub screen: Screen,
    pub mode: Mode,
    pub ai_level: i32,
    pub sel: (usize, usize, usize),
    pub session: Option<Session>,
    pub arcade: Option<arcade::ArcadeRun>,
    pub boss_progression: crate::boss::BossProgression,
    pause: pause::PauseState,
    pub debug_boxes: bool,
    pub dummy_plan: crate::session::dummy::DummyPlan,
    pub training_infinite: bool,
    pub training_speed: usize,
    menu_focus: menu_focus::MenuFocus,
    menu_brawl: menu_brawl::MenuBrawl,
    pub quit: bool,
    pub msg: String,
    /// seconds left before the last `msg` disappears on its own (0 = no toast)
    msg_ttl: f32,
    msg_seen: String,
    preview_t: f32,
    pub settings: Settings,
    pub(crate) key_edit: Option<keyedit::KeyEdit>,
    pending: Pending,
    import_jobs: Vec<std::thread::JoinHandle<Result<(String, ume_formats::vfs::Vfs), String>>>,
    import_progress: Option<ume_formats::vfs::ZipProgress>,
    #[cfg(target_arch = "wasm32")]
    wasm_import: Option<web_import::WasmImport>,
    pub team: Option<Team>,
    /// Survival run in progress (round, score, carried life)
    survival: Option<survival::Survival>,
    pub(crate) story: Option<crate::story::StoryRun>,
    tower: Option<crate::tower::TowerRun>,
    tournament: Option<crate::tournament::Bracket>,
    /// Arcade/Survival with a second human on the same side (couch co-op)
    pub coop: bool,
    /// Screenpack loaded from mugen/data or mugen/screenpacks (menu labels, roster order, storyboards, lifebar geometry)
    sp: Option<crate::screenpack::ScreenpackUi>,
    /// Palette chosen per side (1..=PALETTE_COUNT) and per team member in pick order
    pub pal: [i32; 2],
    pub pal_pick: i32,
    pub team_pal: Vec<i32>,
    /// last finished fight (replayable) and the replay being played now
    last_fight: Option<Replay>,
    pub replaying: Option<Replay>,
    pub(super) ghost: Option<Replay>,
    pub(crate) photo: Option<crate::photo::Photo>,
    pub(crate) trials: Option<(String, crate::trials::Tracker)>,
    pub(crate) tutorial: Option<crate::tutorial::Tracker>,
    pub(crate) time_attack_best_ms: Option<u64>,
    pub(crate) time_attack_last_ms: Option<u64>,
    /// web deep link waiting for the imported packs to land in the registry
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    deep: Option<(
        Option<String>,
        Option<String>,
        Option<usize>,
        Mode,
        bool,
        Option<String>,
        f32,
    )>,
    /// fighters per team in the team modes (2..=5)
    pub team_n: usize,
    pub team_pick: Vec<usize>,
    pub arena: arena_limits::ArenaCfg,
    pub boss: boss_squad::BossCfg,
    pub last_reward: Option<crate::player_card::BoutReward>,
    pub(crate) ring_side_view: bool,
    /// select-screen state: filter (0 all · 1 originals · 2 MUGEN), first visible row, cursor dwell timer
    sel_filter: u8,
    pub ending_shown: bool,
    /// colour multiplier for `draw_char` (cutscenes dim the character who is not speaking)
    char_tint: Color,
    journey: journey::Journey,
    pub(crate) nemesis: nemesis::Memoir,
    scene_clip: Vec<Vec2>,
    sel_row: usize,
    sel_last: [usize; 2],
    sel_dwell: f32,
    sel_buf: String,
    names_up: Vec<String>,
    fit: std::collections::HashMap<String, [f32; 4]>,
    sel_cur: [(f32, f32); 2],
    sel_flash: (usize, f32),
    stage_row: usize,
    quality_check: f32,
    window_watch: WindowWatch,
    window_pinned: bool,
    updater: crate::update::Updater,
    pub trans: f32,
    screen_t: f32,
    menu_art: crate::menu_art::MenuArt,
    last_disc: Option<std::mem::Discriminant<Screen>>,
    applied: Option<Settings>,
    settings_back: Option<(usize, bool)>,
    fight_rules: Rules,
    /// replay browser state
    replay_list: Vec<crate::replays::Entry>,
    pub(crate) player: crate::player_card::Record,
    pub(crate) card_edit: Option<player_card_edit::CardEdit>,
    pub(crate) studio: Option<story_studio_screen::StudioState>,
    pub(crate) epi_wrap: Option<(String, Vec<String>)>,
    pub(crate) epi_studio: Option<epilogue_studio_screen::EpiState>,
    replay_problems: Vec<String>,
    replay_rename: Option<String>,
    replay_confirm: bool,
    replay_by_name: bool,
    /// a desync report was already written for the current online match
    desync_reported: bool,
    /// Roster signature of the last sprite warm-up, so a rematch keeps the atlases it already filled.
    warm_key: String,
}

const MENU: [(&str, &str); 18] = [
    ("menu.story", "desc.story"),
    ("menu.arcade", "desc.arcade"),
    ("menu.survival", "desc.survival"),
    ("menu.versus", "desc.versus"),
    ("menu.training", "desc.training"),
    ("menu.mugen", "desc.mugen"),
    ("menu.market", "desc.market"),
    ("menu.settings", "desc.settings"),
    ("menu.replays", "desc.replays"),
    ("menu.player_card", "desc.player_card"),
    ("menu.power_arena", "desc.power_arena"),
    ("menu.tower", "desc.tower"),
    ("menu.tournament", "desc.tournament"),
    ("menu.online", "desc.online"),
    ("menu.sheets", "desc.sheets"),
    ("menu.boss", "desc.boss"),
    ("menu.arena3d", "desc.arena3d"),
    ("menu.quit", menu_screen::QUIT_DESC),
];

impl App {
    /// One splash frame of the boot loading screen.
    async fn boot(ui: &mut Ui, p: f32, label: &str) {
        ui.begin();
        ui.loading_screen(p, label);
        next_frame().await;
    }

    pub async fn new(touch: bool, audio_on: bool) -> Self {
        let mut ui = Ui::new();
        Self::boot(&mut ui, 0.05, "Iniciando…").await;
        let mut settings = Settings::load();
        if touch {
            settings.fx = settings.fx.min(1);
        } // phones: no bloom passes
        ume_native::effects::set_art_res(settings.art_res(Settings::physical_h()));
        Self::boot(&mut ui, 0.15, "Lutadores originais…").await;
        #[cfg(not(target_arch = "wasm32"))]
        let mut reg = {
            let progress = Arc::new(crate::registry::ScanProgress::default());
            let worker = {
                let progress = progress.clone();
                std::thread::Builder::new()
                    .name("registry-scan".into())
                    .spawn(move || {
                        let mut reg = Registry::new();
                        reg.add_bundled_mugen();
                        reg.scan_folders_with(&progress);
                        reg.dedupe();
                        reg.sort_mugen();
                        reg
                    })
            };
            match worker {
                Ok(worker) => {
                    // pump the boot screen while the folder index and the roster are built off-thread:
                    // a M.U.G.E.N collection of a few thousand files used to freeze the window here
                    let started = get_time();
                    while !worker.is_finished() {
                        let (files, chars, stages) = progress.counts();
                        let secs = (get_time() - started) as f32;
                        let p = 0.2 + 0.55 * (1.0 - (-secs * 0.12).exp());
                        Self::boot(
                            &mut ui,
                            p,
                            &crate::i18n::fill(
                                crate::i18n::tr3("Catalogando MUGEN: {f} arquivos · {c} lutadores · {s} cenários · {t}s", "Cataloguing MUGEN: {f} files · {c} fighters · {s} stages · {t}s", "Catalogando MUGEN: {f} archivos · {c} luchadores · {s} escenarios · {t}s"),
                                &[("f", &files.to_string()), ("c", &chars.to_string()), ("s", &stages.to_string()), ("t", &format!("{secs:.1}"))],
                            ),
                        )
                        .await;
                    }
                    worker.join().unwrap_or_else(|_| {
                        let mut reg = Registry::new();
                        reg.add_bundled_mugen();
                        reg
                    })
                }
                Err(_) => {
                    let mut reg = Registry::new();
                    reg.add_bundled_mugen();
                    reg.scan_folders();
                    reg.dedupe();
                    reg.sort_mugen();
                    reg
                }
            }
        };
        #[cfg(target_arch = "wasm32")]
        let mut reg = {
            Self::boot(&mut ui, 0.35, "Pacote Elecbyte (Kung Fu Man)…").await;
            let mut reg = Registry::new();
            reg.add_bundled_mugen();
            reg.dedupe();
            reg.sort_mugen();
            reg
        };
        reg.set_mugen_only(settings.mugen_only);
        reg.add_stress_roster();
        let import_msg = if reg.import_errors.is_empty() {
            String::new()
        } else {
            let first: Vec<&str> = reg
                .import_errors
                .iter()
                .take(3)
                .map(|s| s.as_str())
                .collect();
            format!(
                "{} {}: {}",
                reg.import_errors.len(),
                crate::i18n::tr3(
                    "erro(s) ao ler mugen/",
                    "error(s) reading mugen/",
                    "error(es) al leer mugen/"
                ),
                first.join(" | ")
            )
        };
        Self::boot(&mut ui, 0.9, crate::i18n::tr3("Áudio…", "Audio…", "Audio…")).await;
        let audio = Audio::new(audio_on).await;
        let mut app = App {
            reg,
            market: crate::market::Market::open(),
            market_ui: market::MarketUi::default(),
            ui,
            g: Gfx::new(),
            c: Controls::new(touch),
            audio,
            screen: Screen::Title,
            mode: Mode::Cpu,
            ai_level: settings.difficulty,
            sel: (0, 1, 0),
            session: None,
            arcade: None,
            boss_progression: crate::boss::BossProgression::load(),
            pause: pause::PauseState::new(),
            debug_boxes: settings.show_boxes,
            dummy_plan: Default::default(),
            training_infinite: false,
            training_speed: 0,
            menu_focus: Default::default(),
            menu_brawl: Default::default(),
            quit: false,
            msg: import_msg,
            msg_ttl: 0.0,
            msg_seen: String::new(),
            preview_t: 0.0,
            deep: None,
            settings,
            key_edit: None,
            pending: Pending::default(),
            import_jobs: vec![],
            import_progress: None,
            #[cfg(target_arch = "wasm32")]
            wasm_import: None,
            window_watch: WindowWatch::default(),
            window_pinned: false,
            team: None,
            last_fight: None,
            replaying: None,
            ghost: None,
            photo: None,
            trials: None,
            tutorial: None,
            time_attack_best_ms: None,
            time_attack_last_ms: None,
            team_n: 3,
            team_pick: vec![],
            arena: Default::default(),
            boss: Default::default(),
            last_reward: None,
            ring_side_view: false,
            sel_filter: 0,
            ending_shown: false,
            char_tint: WHITE,
            journey: Default::default(),
            nemesis: nemesis::Memoir::load(),
            scene_clip: vec![],
            sel_row: 0,
            sel_last: [usize::MAX; 2],
            sel_dwell: 0.0,
            sel_buf: String::new(),
            names_up: vec![],
            fit: Default::default(),
            sel_cur: [(-1.0, 0.0); 2],
            sel_flash: (0, 0.0),
            stage_row: 0,
            quality_check: 0.0,
            trans: 0.0,
            screen_t: 0.0,
            menu_art: crate::menu_art::MenuArt::new(),
            last_disc: None,
            applied: None,
            settings_back: None,
            fight_rules: Rules::default(),
            replay_list: vec![],
            player: crate::player_card::Record::load(),
            card_edit: None,
            studio: None,
            epi_wrap: None,
            epi_studio: None,
            replay_problems: vec![],
            replay_rename: None,
            replay_confirm: false,
            replay_by_name: false,
            desync_reported: false,
            warm_key: String::new(),
            survival: None,
            story: None,
            tower: None,
            tournament: None,
            coop: false,
            sp: crate::screenpack::probe(),
            pal: [settings.pal1 as i32, settings.pal2 as i32],
            pal_pick: 1,
            team_pal: vec![],
            updater: crate::update::Updater::start(&std::env::args().collect::<Vec<_>>()),
        };
        #[cfg(not(target_arch = "wasm32"))]
        if crate::registry::BUILTIN
            .first()
            .is_some_and(|(id, _)| !ume_native::sprite_assets_found(id))
        {
            eprintln!("native fighter sprites not found: copy assets/chars/sprites next to the executable (or run from the repository root)");
        }
        app.boot_mosaic().await;
        app
    }

    /// Re-rasterize art when the effective quality changes (resolution switch, fullscreen, setting change).
    fn apply_quality(&mut self) {
        let r = self.settings.art_res(Settings::physical_h());
        if (r - ume_native::effects::art_res()).abs() > 0.01 {
            ume_native::effects::set_art_res(r);
            self.reg.unload_all();
            self.g.trim_next_frame();
        }
    }
    fn remember_window_size(&mut self, dt: f32) {
        if self.window_pinned
            || cfg!(any(
                target_arch = "wasm32",
                target_os = "android",
                target_os = "ios"
            ))
        {
            return;
        }
        let (w, h) = window_size();
        if let Some(size) = self.window_watch.observe(
            (w as u32, h as u32),
            dt,
            self.settings.fullscreen,
            self.settings.window,
        ) {
            self.settings.window = size;
            self.settings.save();
        }
    }
    fn toggle_fullscreen(&mut self) {
        self.settings.fullscreen = !self.settings.fullscreen;
        self.settings.apply_window();
        self.settings.save();
    }

    fn clicked_rect(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        if !is_mouse_button_pressed(MouseButton::Left) {
            return false;
        }
        let p = self.ui.to_virtual(mouse_position().into());
        p.x >= x && p.x <= x + w && p.y >= y && p.y <= y + h
    }
    fn hover_rect(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        let p = self.ui.to_virtual(mouse_position().into());
        p.x >= x && p.x <= x + w && p.y >= y && p.y <= y + h
    }

    pub async fn frame(&mut self) {
        self.g.begin_frame();
        self.ui.begin();
        if self.ai_level != self.settings.difficulty {
            self.settings.difficulty = self.ai_level;
            self.settings.save();
        }
        if self.applied != Some(self.settings) {
            self.settings.apply_runtime();
            self.audio.set_levels(
                self.settings.master_gain(),
                self.settings.music_gain(),
                self.settings.sfx_gain(),
            );
            self.applied = Some(self.settings);
        }
        self.g.post.level = crate::lite::apply(&self.settings);
        self.lite_tick();
        set_keep_aspect(self.settings.keep_aspect);
        set_linear_filter(self.settings.linear);
        self.g.fx_gain = IMPACT[self.settings.impact.min(IMPACT.len() - 1)].0;
        self.c.update();
        self.preview_t += get_frame_time();
        let dt = get_frame_time();
        #[cfg(target_arch = "wasm32")]
        if self.wasm_import.is_some() {
            self.wasm_import_step(dt);
            if self.wasm_import.is_some() {
                self.draw_import_overlay();
                self.apply_update_if_ready();
                return;
            }
        }
        self.updater.poll();
        self.menu_bgm_tick().await;
        self.back_chip_input();
        match &mut self.screen {
            Screen::Title => self.title(),
            Screen::Menu { .. } | Screen::StoryCheckpoint { .. } => self.menu(),
            Screen::Select { .. } => self.select(),
            Screen::Stages { .. } => self.stages(),
            Screen::Vs { .. } => self.vs(dt).await,
            Screen::Settings { .. } => self.settings_screen(),
            Screen::Fight => self.fight(dt).await,
            Screen::Results { .. } => self.results().await,
            Screen::Controls => self.controls_screen(),
            Screen::CharTuning { .. } => self.char_tuning_screen(),
            Screen::StoryStudio { .. } => self.story_studio_screen(),
            Screen::EpilogueStudio { .. } => self.epilogue_studio_screen(),
            Screen::Mugen { .. } => self.mugen_screen(),
            Screen::Market => self.market_screen(),
            Screen::Online { .. } => self.online_screen().await,
            Screen::Story { .. } => self.story_screen(dt).await,
            Screen::Tower { .. } => self.tower_screen(dt),
            Screen::Tournament { .. } => self.tournament_screen(dt),
            Screen::ArenaSetup { .. } => self.arena_setup_screen(),
            Screen::SurvivalOver { .. } => self.survival_over_screen().await,
            Screen::Replays { .. } => self.replays_screen(),
            Screen::PlayerCard { .. } => self.player_card_screen(),
            Screen::Cutscene { .. } => self.cutscene(),
        }
        self.back_chip_draw();
        self.attract_banner();
        self.screen_fade_tick(dt);
        crate::e2e::publish(self);
        if is_key_pressed(KeyCode::F11) {
            self.toggle_fullscreen();
        }
        self.remember_window_size(dt);
        if is_key_pressed(KeyCode::F3) {
            self.settings.fps = !self.settings.fps;
            self.settings.save();
        }
        // auto art quality follows the display (checked outside fights so live sprites are never swapped)
        self.quality_check += dt;
        if self.quality_check > 0.7
            && matches!(
                self.screen,
                Screen::Menu { .. }
                    | Screen::Title
                    | Screen::Settings {
                        from_fight: false,
                        ..
                    }
                    | Screen::Select { .. }
                    | Screen::Stages { .. }
            )
        {
            self.quality_check = 0.0;
            self.apply_quality();
        }
        if let Some(note) = crate::tweaks::poll(dt) {
            self.msg = note;
        }
        if self.msg != self.msg_seen {
            self.msg_seen.clone_from(&self.msg);
            self.msg_ttl = if self.msg.is_empty() { 0.0 } else { 6.0 };
        } else if !self.msg.is_empty() {
            self.msg_ttl -= dt;
            if self.msg_ttl <= 0.0 {
                self.msg.clear();
                self.msg_seen.clear();
            }
        }
        if self.settings.fps {
            let fps = get_fps();
            let col = if fps >= 58 {
                hex("#6dff9e")
            } else if fps >= 30 {
                hex("#ffdd55")
            } else {
                hex("#ff5555")
            };
            let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
            let ft_ms = dt * 1000.0;
            self.ui.text(
                &format!(
                    "{} FPS ({:.1} ms) · {}T · {}×{} · art {:.1}× · touch {}/{}",
                    fps,
                    ft_ms,
                    threads,
                    (screen_width() * dpi_scale()) as i32,
                    Settings::physical_h() as i32,
                    ume_native::effects::art_res(),
                    u8::from(self.c.touch.enabled),
                    touches().len()
                ),
                10.0,
                20.0,
                16.0,
                col,
                Align::Left,
                false,
            );
            let st = stats();
            self.ui.text(
                &format!(
                    "{} v · {} dc · {} up/{} KB · atlas {:.0}%/{:.0}%",
                    st.vertices,
                    st.draw_calls,
                    st.uploads,
                    st.upload_kb,
                    st.rgba_fill * 100.0,
                    st.index_fill * 100.0
                ),
                10.0,
                42.0,
                14.0,
                col,
                Align::Left,
                false,
            );
        }
        // screen transition: diagonal wipe whenever the screen changes (not into/out of the fight itself)
        let disc = std::mem::discriminant(&self.screen);
        if self.last_disc != Some(disc) {
            if self.last_disc.is_some() && !matches!(self.screen, Screen::Fight) {
                self.trans = 1.0;
            }
            self.last_disc = Some(disc);
            self.screen_t = 0.0;
        }
        self.screen_t += dt;
        self.menu_art.tick(dt);
        if self.trans > 0.0 {
            self.ui.wipe(self.trans);
            self.trans = (self.trans - dt * 2.6).max(0.0);
        }
        self.audio.process().await;
        self.market.poll();
        if self.market.has_registry_work()
            && matches!(
                self.screen,
                Screen::Title
                    | Screen::Menu { .. }
                    | Screen::Market
                    | Screen::Settings { .. }
                    | Screen::Controls
                    | Screen::Mugen { .. }
            )
            && self.market.apply_to(&mut self.reg)
        {
            self.after_registry_change();
        }
        crate::import_button::flush();
        #[cfg(not(target_arch = "wasm32"))]
        let incoming = crate::take_imports();
        #[cfg(not(target_arch = "wasm32"))]
        if !incoming.is_empty() {
            ume_shell::watchdog::label("import");
        }
        #[cfg(not(target_arch = "wasm32"))]
        for zip in incoming {
            let prog = ume_formats::vfs::ZipProgress::default();
            self.import_progress = Some(prog.clone());
            if let Ok(h) = std::thread::Builder::new()
                .name("zip-import".into())
                .spawn(move || crate::registry::read_zip_with_progress(&zip, Some(&prog)))
            {
                self.import_jobs.push(h);
                self.msg = crate::i18n::tr3(
                    "Importando recursos MUGEN…",
                    "Importing MUGEN resources…",
                    "Importando recursos MUGEN…",
                )
                .into();
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            if self.wasm_import.is_none()
                && (crate::webimport::busy() || crate::webimport::queued_imports() > 0)
                && !matches!(
                    self.screen,
                    Screen::Fight
                        | Screen::Vs { .. }
                        | Screen::Results { .. }
                        | Screen::Cutscene { .. }
                )
            {
                ume_shell::watchdog::label("import");
                self.wasm_import = Some(web_import::WasmImport::new());
                self.msg = crate::i18n::tr3(
                    "Importando recursos MUGEN…",
                    "Importing MUGEN resources…",
                    "Importando recursos MUGEN…",
                )
                .into();
            }
            self.resolve_deep_link(dt);
            self.resolve_replay_link(dt);
        }
        if self.import_jobs.iter().any(|h| h.is_finished()) {
            ume_shell::watchdog::label("import");
            let (done, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.import_jobs)
                .into_iter()
                .partition(|h| h.is_finished());
            self.import_jobs = rest;
            for h in done {
                let r = h
                    .join()
                    .unwrap_or_else(|_| Err("import thread panicked".into()));
                self.finish_import(r);
            }
            if self.import_jobs.is_empty() {
                self.import_progress = None;
            }
        }
        if self.holo_gate_frame() {
        } else if !self.msg.is_empty() {
            self.ui
                .rect(0.0, VH - 36.0, VW, 36.0, Color::new(0.0, 0.0, 0.0, 0.7));
            self.ui.text(
                &self.msg,
                VW / 2.0,
                VH - 12.0,
                18.0,
                hex("#6dff9e"),
                Align::Center,
                false,
            );
            if is_key_pressed(KeyCode::Escape) || is_mouse_button_pressed(MouseButton::Left) {
                self.msg.clear();
            }
        }
        self.apply_update_if_ready();
    }

    fn after_registry_change(&mut self) {
        boot_holo::request_warm();
        let (nc, ns) = (self.reg.chars.len().max(1), self.reg.stages.len().max(1));
        self.sel = (
            self.sel.0.min(nc - 1),
            self.sel.1.min(nc - 1),
            self.sel.2.min(ns - 1),
        );
        self.arcade = None;
        self.team_pick.clear();
        self.last_fight = None;
        self.replaying = None;
        self.ghost = None;
        self.sel_last = [usize::MAX; 2];
        self.sel_cur = [(-1.0, 0.0); 2];
        self.sel_row = 0;
        self.stage_row = 0;
    }
    fn menu_art_fade(&self) -> f32 {
        self.menu_art.fade_in()
    }

    /// Web deep link: `?p1=<lutador>&p2=<lutador>&cenario=<n>&modo=cpu|versus|treino|watch&luta=1`
    /// opens the stage pick or the fight itself (shareable links, QA and performance runs). Names are resolved once
    /// the imported packs reach the registry, so the link keeps working while the pack is still loading.
    #[cfg(target_arch = "wasm32")]
    pub fn apply_deep_link(&mut self) {
        let q = crate::query_params();
        let get = |k: &str| q.iter().find(|(a, _)| a == k).map(|(_, b)| b.clone());
        let (p1, p2) = (get("p1"), get("p2"));
        let screen = get("tela");
        if p1.is_none() && p2.is_none() && screen.is_none() {
            return;
        }
        let mode = match get("modo").as_deref() {
            Some("versus") => Mode::Versus,
            Some("arena") => Mode::PowerArena,
            Some("boss") => Mode::Boss,
            Some("arena3d") => Mode::Arena3d,
            Some("treino") => Mode::Training,
            Some("watch") => Mode::Watch,
            _ => Mode::Cpu,
        };
        let stage = get("cenario").and_then(|v| v.parse::<usize>().ok());
        self.arena_link_params(
            get("inimigos").and_then(|v| v.parse().ok()),
            get("time").and_then(|v| v.parse().ok()),
            get("juntos").and_then(|v| v.parse().ok()),
        );
        self.deep = Some((
            p1,
            p2,
            stage,
            mode,
            get("luta").is_some_and(|v| v != "0"),
            screen,
            0.0,
        ));
    }

    #[cfg(target_arch = "wasm32")]
    fn resolve_deep_link(&mut self, dt: f32) {
        let Some(deep) = self.deep.as_mut() else {
            return;
        };
        deep.6 += dt;
        let (p1, p2, stage, mode, fight, screen, waited) = (
            deep.0.clone(),
            deep.1.clone(),
            deep.2,
            deep.3,
            deep.4,
            deep.5.clone(),
            deep.6,
        );
        let find = |needle: &str| {
            let n = needle.to_lowercase();
            self.reg.chars.iter().position(|c| {
                c.id.to_lowercase().contains(&n)
                    || c.key.to_lowercase().contains(&n)
                    || c.name.to_lowercase().contains(&n)
            })
        };
        let first = p1
            .as_deref()
            .and_then(find)
            .or_else(|| p2.as_deref().and_then(find));
        let screen_only = p1.is_none() && p2.is_none();
        if first.is_none() && !screen_only && waited < 20.0 {
            return;
        }
        let p1 = p1.as_deref().and_then(find).or(first);
        let p2 = p2.as_deref().and_then(find).or(first);
        if let Some(i) = p1 {
            self.sel.0 = i;
        }
        if let Some(i) = p2 {
            self.sel.1 = i;
        }
        if let Some(s) = stage.filter(|&s| s < self.reg.stages.len()) {
            self.sel.2 = s;
        }
        self.mode = mode;
        self.team = None;
        self.arcade = None;
        match screen.as_deref() {
            Some("select") => {
                self.sel_filter = 2;
                self.screen = Screen::Select {
                    cur: [self.sel.0, self.sel.1],
                    picking: 0,
                    picked: [None, None],
                };
            }
            Some("stages") => self.open_stages(self.sel.2 + 1),
            Some("arena3d") => self.open_arena3d(),
            _ if fight => {
                self.arena_link_team();
                self.screen = Screen::Vs { t: 0.0, step: 0 }
            }
            _ => self.open_stages(self.sel.2 + 1),
        }
        self.deep = None;
    }

    fn go(&mut self, s: Screen) {
        self.audio.sfx("confirm");
        self.screen = s;
    }

    /// Registry indices visible under the current filter (never empty).
    fn char_view(&self) -> Vec<usize> {
        self.cached_char_view()
    }

    fn menu_text(&self, key: &'static str) -> String {
        if let Some(label) = crate::tweaks::label(key) {
            return label;
        }
        let mugen = match key {
            "menu.arcade" => "arcade",
            "menu.survival" => "survival",
            "menu.team_seq" => "teamarcade",
            "menu.team_simul" => "teamversus",
            "menu.team_tag" => "teamcoop",
            "menu.training" => "training",
            "menu.watch" => "watch",
            "menu.quit" => "exit",
            _ => "",
        };
        match self
            .sp
            .as_ref()
            .filter(|_| !mugen.is_empty())
            .and_then(|s| s.menu_label(mugen))
        {
            Some(label) => label.to_string(),
            None => crate::i18n::t(key).to_string(),
        }
    }

    fn select(&mut self) {
        let Screen::Select {
            mut cur,
            mut picking,
            mut picked,
        } = self.screen
        else {
            return;
        };
        if self.search_page() || self.compare_page() || self.commands_page() || self.rules_page() {
            return;
        }
        let dt = get_frame_time();
        let mut view = self.char_view();
        if self.sel_filter != 0 && view.len() == self.playable().len() {
            self.sel_filter = 0;
        }
        let m = view.len();
        let pos_of = |view: &[usize], i: usize| view.iter().position(|&v| v == i).unwrap_or(0);
        let cols = self.grid_cols(m);
        let total_rows = m.div_ceil(cols);
        let two = self.mode == Mode::Versus;
        let coop_mode = self.coop && matches!(self.mode, Mode::Arcade | Mode::Survival);
        let mut confirm = false;
        let p = picking;
        let mut pos = if m == 0 { 0 } else { pos_of(&view, cur[p]) };
        let old = if m > 0 && view.contains(&cur[p]) {
            pos
        } else {
            usize::MAX
        };
        if m > 0 {
            if self.c.pressed(nav::RIGHT) {
                pos = (pos + 1) % m;
            }
            if self.c.pressed(nav::LEFT) {
                pos = (pos + m - 1) % m;
            }
            if self.c.pressed(nav::DOWN) {
                let (row, col) = (pos / cols, pos % cols);
                pos = if row + 1 < total_rows {
                    ((row + 1) * cols + col).min(m - 1)
                } else {
                    col
                };
            }
            if self.c.pressed(nav::UP) {
                let (row, col) = (pos / cols, pos % cols);
                pos = if row > 0 {
                    pos - cols
                } else {
                    ((total_rows - 1) * cols + col).min(m - 1)
                };
            }
            if is_key_pressed(KeyCode::PageDown) {
                pos = (pos + cols * self.grid_rows()).min(m - 1);
            }
            if is_key_pressed(KeyCode::PageUp) {
                pos = pos.saturating_sub(cols * self.grid_rows());
            }
        }
        if self.handle_select_keys() {
            return;
        }
        if m > 0 {
            if is_key_pressed(KeyCode::Home) {
                pos = 0;
            }
            if is_key_pressed(KeyCode::End) {
                pos = m - 1;
            }
            let wheel = mouse_wheel().1;
            if wheel > 0.0 {
                pos = pos.saturating_sub(cols);
            } else if wheel < 0.0 {
                pos = (pos + cols).min(m - 1);
            }
            if is_key_pressed(KeyCode::R) {
                pos = (get_time() * 1000.0) as usize % m;
            }
        }
        if is_key_pressed(KeyCode::Tab) {
            self.next_filter();
            view = self.char_view();
            self.sel_row = 0;
            self.audio.sfx("select");
            if view.is_empty() {
                self.screen = Screen::Select {
                    cur,
                    picking,
                    picked,
                };
                return;
            }
            pos = pos_of(&view, cur[p]).min(view.len() - 1);
            // re-enter with the new view next frame (geometry depends on it)
            cur[p] = view[pos];
            self.screen = Screen::Select {
                cur,
                picking,
                picked,
            };
            return;
        }
        if m > 0 && pos != old {
            cur[p] = view[pos];
            self.audio.sfx("select");
        }
        if matches!(self.mode, Mode::Arcade | Mode::Survival) && is_key_pressed(KeyCode::V) {
            self.coop = !self.coop;
            self.audio.sfx("select");
        }
        if m > 0 && self.c.pressed(nav::OK | nav::START) {
            confirm = true;
        }
        let back = self.c.pressed(nav::BACK);
        // keep the cursor row on screen
        let crow = pos / cols;
        if crow < self.sel_row {
            self.sel_row = crow;
        }
        if crow >= self.sel_row + self.grid_rows() {
            self.sel_row = crow + 1 - self.grid_rows();
        }
        self.sel_row = self
            .sel_row
            .min(total_rows.saturating_sub(self.grid_rows()));

        self.select_backdrop(cur[picking.min(1)]);
        if self.mode.is_team() {
            if is_key_pressed(KeyCode::E) {
                self.adjust_team_n(1);
            }
            if is_key_pressed(KeyCode::Q) {
                self.adjust_team_n(-1);
            }
        }
        if self.names_up.len() != self.reg.chars.len() {
            self.names_up = self
                .reg
                .chars
                .iter()
                .map(|c| c.name.to_uppercase())
                .collect();
        }
        let accents = [hex("#3fa9ff"), hex("#ff4d6d")];
        let active = [picking == 0 || picked[0].is_some(), picking == 1];
        let s_ui = self.ui.s;
        for side in 0..2 {
            let Some(i) = picked[side].or(if side == picking {
                Some(cur[side])
            } else {
                None
            }) else {
                continue;
            };
            let c = rgb(self.reg.chars[i].color);
            glow(
                self.ui.x(if side == 0 { 190.0 } else { VW - 190.0 }),
                self.ui.y(430.0),
                420.0 * s_ui,
                Color::new(c.r, c.g, c.b, 0.5),
            );
        }

        crate::menu_art::glass(&self.ui, 0.0, 0.0, VW, 84.0, 1.0);
        self.ui
            .rect(0.0, 82.0, VW, 2.0, alpha(accents[picking.min(1)], 0.85));
        let team_mode = self.mode.is_team();
        let pal_dir = if is_key_pressed(KeyCode::Period) {
            1
        } else if is_key_pressed(KeyCode::Comma) {
            -1
        } else {
            0
        };
        if pal_dir != 0 {
            if team_mode {
                self.pal_pick = cycle_palette(self.pal_pick, pal_dir);
            } else {
                self.pal[picking.min(1)] = cycle_palette(self.pal[picking.min(1)], pal_dir);
            }
            self.audio.sfx("select");
        }
        if is_key_pressed(KeyCode::P) {
            let p = 1
                + ((get_time() * 7919.0) as i32).rem_euclid(crate::settings::PALETTE_COUNT as i32);
            if team_mode {
                self.pal_pick = p;
            } else {
                self.pal[picking.min(1)] = p;
            }
            self.audio.sfx("select");
        }
        if pal_dir != 0 || is_key_pressed(KeyCode::P) {
            self.settings.pal1 = self.side_pal(0) as usize;
            self.settings.pal2 = self.side_pal(1) as usize;
            self.settings.save();
        }
        let pal_side0 = if team_mode {
            self.pal_pick
                .clamp(1, crate::settings::PALETTE_COUNT as i32)
        } else {
            self.pal_for_side(0, picked)
        };
        let pal_side1 = self.pal_for_side(1, picked);
        self.sel_buf.clear();
        if team_mode {
            let _ = write!(
                self.sel_buf,
                "{} {}v{}",
                self.mode.label(),
                self.team_n,
                self.arena_opponents()
            );
        } else {
            self.sel_buf.push_str(self.mode.label());
        }
        self.ui.text(
            &self.sel_buf,
            40.0,
            56.0,
            30.0,
            hex("#ffcc33"),
            Align::Left,
            true,
        );
        let hint = if team_mode {
            ""
        } else if picking == 0 {
            crate::i18n::t("select.p1")
        } else if two {
            crate::i18n::t("select.p2")
        } else if coop_mode {
            crate::i18n::t("select.partner")
        } else {
            crate::i18n::t("select.opponent")
        };
        self.ui.text(
            hint,
            VW - 40.0,
            56.0,
            20.0,
            hex("#d8d0f0"),
            Align::Right,
            false,
        );
        if self.select_chips() || self.select_team_chips() || (m > 0 && self.offer_more_fighters())
        {
            return;
        }

        let focus = cur[picking];
        if self.sel_last[picking] != focus {
            self.sel_last[picking] = focus;
            self.sel_dwell = 0.0;
        } else {
            self.sel_dwell += dt;
        }
        let mut want: Vec<(usize, i32)> =
            vec![(focus, if picking == 0 { pal_side0 } else { pal_side1 })];
        for side in 0..2 {
            if let Some(i) = picked[side] {
                want.push((i, if side == 0 { pal_side0 } else { pal_side1 }));
            }
        }
        ume_shell::watchdog::label("select:preview");
        self.reg.reap_streams();
        let mut loaded_one = false;
        for (i, pal) in want {
            if i == usize::MAX {
                continue;
            }
            let e = &self.reg.chars[i];
            #[cfg(target_arch = "wasm32")]
            if self.sel_dwell >= 0.25 {
                let _ = crate::web_sprites::ready(e);
            }
            if e.preview_in_use(pal) || e.broken.get() || !e.tile_art_ready() {
                continue;
            }
            if self.sel_dwell
                < if cfg!(target_arch = "wasm32") {
                    0.18
                } else {
                    0.03
                }
            {
                continue;
            }
            e.stream_preview(pal);
            if e.errs_has(pal) {
                self.msg = format!(
                    "{} {}",
                    crate::i18n::tr3("Falha ao carregar", "Failed to load", "Error al cargar"),
                    e.name
                );
            }
            loaded_one = true;
        }

        let gap = 6.0;
        let (cw, ch) = self.grid_tile_size();
        let (gw, gx) = if m == 0 {
            let gw = 620.0;
            (gw, (VW - gw) / 2.0)
        } else {
            let gw = cols as f32 * cw + (cols as f32 - 1.0) * gap;
            (gw, (VW - gw) / 2.0)
        };
        let gy = select_grid::GRID_Y;
        let gh = if m == 0 {
            self.grid_rows() as f32 * (ch + gap) - gap
        } else {
            m.div_ceil(cols)
                .saturating_sub(self.sel_row)
                .clamp(1, self.grid_rows()) as f32
                * (ch + gap)
                - gap
        };
        self.draw_roster_panel(gx, gy, gw, gh, picking);
        if m == 0 {
            self.draw_empty_search(gx, gy, gw, gh);
        }
        self.select_fx_frame();
        let fx_cursor = [0, 1].map(|sd| {
            let kp = pos_of(&view, cur[sd]);
            self.select_fx_note_cursor(sd, kp);
            ((kp / cols).wrapping_sub(self.sel_row), kp % cols)
        });
        let mut click = None;
        let first = self.sel_row * cols;
        let last = ((self.sel_row + self.grid_rows()) * cols).min(m);
        let is_focus = |k: usize| (0..2).any(|sd| active[sd] && view[k] == cur[sd]);
        let mut thumbs = select_thumb::ThumbBudget::new(loaded_one);
        for k in (first..last)
            .filter(|&k| !is_focus(k))
            .chain((first..last).filter(|&k| is_focus(k)))
        {
            let i = view[k];
            let (cx, cy) = (
                gx + (k % cols) as f32 * (cw + gap),
                gy + ((k / cols) - self.sel_row) as f32 * (ch + gap),
            );
            if self.clicked_rect(cx, cy, cw, ch) {
                click = Some(i);
            }
            let (cx, cy, cw, ch) = self.select_pop(
                (0..2).find(|&sd| is_focus(k) && cur[sd] == i && active[sd]),
                (cx, cy, cw, ch),
            );
            let (ecol, emugen, broken) = {
                let e = &self.reg.chars[i];
                (e.color, e.mugen, e.broken.get())
            };
            let col = rgb(ecol);
            self.draw_roster_tile(cx, cy, cw, ch, col);
            self.draw_tile_force(cx, cy, cw, ch, i);
            let thumb = self.roster_thumb(i, &mut thumbs);
            let got = if thumb.is_none() {
                self.reg.chars[i].peek(1)
            } else {
                None
            };
            if thumb.is_some() || got.is_some() {
                let por = thumb.and_then(|p| p.image.clone().map(|im| (im, p.width, p.height)));
                let slot = Rect::new(cx + 4.0, cy + 4.0, cw - 8.0, ch - 26.0);
                let por = por.filter(|(im, ..)| !self.draw_bust(im, slot, 1.0));
                if let Some((im, pw, ph)) = por {
                    let kk = ((cw - 8.0) / pw).min((ch - 26.0) / ph);
                    let (tex, _) = self.portrait_texture(&im, kk);
                    draw_texture_ex(
                        &tex,
                        self.ui.x(cx + (cw - pw * kk) / 2.0),
                        self.ui.y(cy + 4.0),
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(pw * kk * self.ui.s, ph * kk * self.ui.s)),
                            ..Default::default()
                        },
                    );
                } else if let Some(d) = got {
                    self.ui_clip(cx, cy, cw, ch - 18.0, |app| {
                        app.draw_char_fit(
                            &d,
                            0,
                            0.0,
                            cx + cw / 2.0,
                            cy + ch - 20.0,
                            cw - 8.0,
                            ch - 30.0,
                            false,
                        )
                    });
                }
            } else {
                let init = self.names_up[i]
                    .chars()
                    .next()
                    .map(|c| c.len_utf8())
                    .unwrap_or(0);
                self.ui.text(
                    if broken {
                        "X"
                    } else {
                        &self.names_up[i][..init]
                    },
                    cx + cw / 2.0,
                    cy + ch * 0.58,
                    cw * 0.55,
                    Color::new(1.0, 1.0, 1.0, if broken { 0.5 } else { 0.28 }),
                    Align::Center,
                    true,
                );
            }
            self.ui
                .rect(cx, cy + ch - 18.0, cw, 18.0, Color::new(0.0, 0.0, 0.0, 0.7));
            self.draw_tile_flag(i, cx, cy, cw, cy + ch - 18.0);
            let up = self.names_up[i].as_str();
            let (nm, name_size) = self.tile_name(up, cw);
            self.ui.text(
                &nm,
                cx + cw / 2.0,
                cy + ch - 4.0,
                name_size,
                WHITE,
                Align::Center,
                true,
            );
            if self.is_favorite(i) {
                self.draw_favorite_mark(cx, cy);
            }
            if emugen {
                self.draw_mugen_mark(cx + cw, cy + ch - 18.0);
            }
            let cursored = (cur[0] == i && active[0]) || (cur[1] == i && active[1]);
            if !cursored {
                self.ui
                    .rect(cx, cy, cw, ch, Color::new(0.0, 0.0, 0.08, 0.25));
            }
            let focus = (0..2)
                .find(|&sd| cur[sd] == i && active[sd])
                .map(|sd| (sd, accents[sd]));
            self.select_fx_tile(
                k / cols - self.sel_row,
                k % cols,
                (cx, cy, cw, ch),
                focus,
                fx_cursor,
                active,
            );
            for side in 0..2 {
                if picked[side] == Some(i) {
                    let tx = if side == 0 { cx } else { cx + cw - 24.0 };
                    self.ui.rect(tx, cy, 24.0, 14.0, accents[side]);
                    self.ui.text(
                        if side == 0 { "P1" } else { "P2" },
                        tx + 12.0,
                        cy + 12.0,
                        11.0,
                        BLACK,
                        Align::Center,
                        true,
                    );
                }
            }
            if let Some(n) = self.team_pick.iter().position(|&t| t == i) {
                self.ui.rect(cx, cy, 20.0, 18.0, hex("#ffcc33"));
                self.ui.text(
                    select_squad::slot_label(n),
                    cx + 10.0,
                    cy + 14.0,
                    14.0,
                    BLACK,
                    Align::Center,
                    true,
                );
            }
        }
        self.roster_scroll_thumb(gx, gy, gw, gh, total_rows);
        let pulse = 0.5 + 0.5 * (self.ui.t * 7.0).sin();
        for side in 0..2 {
            if !active[side] {
                continue;
            }
            let kpos = pos_of(&view, cur[side]);
            if kpos < first || kpos >= last {
                continue;
            }
            let target = (
                gx + (kpos % cols) as f32 * (cw + gap),
                gy + ((kpos / cols) - self.sel_row) as f32 * (ch + gap),
            );
            let c = &mut self.sel_cur[side];
            if c.0 < 0.0 {
                *c = target;
            } else {
                let f = 1.0 - (-dt * 24.0).exp();
                c.0 += (target.0 - c.0) * f;
                c.1 += (target.1 - c.1) * f;
            }
            let (rx, ry) = (self.sel_cur[side].0, self.sel_cur[side].1);
            let a = accents[side];
            self.select_fx_trail(side, (rx, ry), (cw, ch), a);
            let (rx, ry, cw, ch) = self.select_pop(Some(side), (rx, ry, cw, ch));
            self.draw_select_cursor(rx, ry, cw, ch, a, pulse, side);
            self.lock_in_draw(side, rx, ry, cw, ch, a);
            if picked[side].is_none() {
                let tag_w = if side == 0 {
                    26.0
                } else if two {
                    26.0
                } else {
                    32.0
                };
                let (tag_x, tag_y) = if side == 0 {
                    (rx, ry)
                } else {
                    (rx, ry + ch - 33.0)
                };
                self.ui.rect(tag_x, tag_y, tag_w, 15.0, a);
                self.ui.text(
                    if side == 0 {
                        "P1"
                    } else if two {
                        "P2"
                    } else {
                        "CPU"
                    },
                    tag_x + tag_w / 2.0,
                    tag_y + 12.0,
                    12.0,
                    BLACK,
                    Align::Center,
                    true,
                );
            }
        }
        if let Some(i) = click {
            if cur[picking] == i {
                confirm = true;
            } else {
                cur[picking] = i;
                self.audio.sfx("select");
            }
        }

        for side in 0..2 {
            let idx = picked[side].or(if side == picking {
                Some(cur[side])
            } else {
                None
            });
            let label = if side == 0 {
                "P1"
            } else if two {
                "P2"
            } else {
                "CPU"
            };
            let pal = if side == 0 { pal_side0 } else { pal_side1 };
            self.select_hero_side(
                side,
                idx,
                picked[side].is_some(),
                side == picking,
                pal,
                label,
            );
            if idx.is_some() && side == picking {
                self.select_palette_strip(side, pal, team_mode);
                self.select_level_strip(idx);
            }
        }
        self.sel_flash.1 = (self.sel_flash.1 - dt * 3.0).max(0.0);

        if team_mode {
            self.select_squad_strip(pulse);
        }

        crate::menu_art::glass(&self.ui, 0.0, 652.0, VW, 68.0, 1.0);
        if matches!(self.mode, Mode::Arcade | Mode::Survival) {
            let (bx, by, bw, bh) = (990.0, 664.0, 250.0, 42.0);
            let on = self.coop;
            if self.clicked_rect(bx, by, bw, bh) {
                self.coop = !self.coop;
                self.audio.sfx("select");
            }
            self.ui.rect(
                bx,
                by,
                bw,
                bh,
                if on {
                    alpha(hex("#3fa9ff"), 0.65)
                } else {
                    Color::new(1.0, 1.0, 1.0, 0.08)
                },
            );
            self.ui.text(
                if on {
                    crate::i18n::t("select.coop_on")
                } else {
                    crate::i18n::t("select.coop_off")
                },
                bx + bw / 2.0,
                by + 27.0,
                15.0,
                WHITE,
                Align::Center,
                true,
            );
        }
        self.ui
            .rect(0.0, 652.0, VW, 1.5, alpha(accents[picking.min(1)], 0.7));
        self.draw_select_profile(cur[picking], accents[picking.min(1)]);
        let flabel = self.category_label();
        self.sel_buf.clear();
        let shown_pos = if m == 0 { 0 } else { pos + 1 };
        let _ = write!(
            self.sel_buf,
            "{}{flabel} · {}/{m} · {}{} · {}{} · {}{} · {}",
            self.key_tag("Tab"),
            shown_pos,
            self.key_tag("R"),
            crate::i18n::t("select.random").to_lowercase(),
            self.key_tag("G"),
            self.grid_label(),
            self.key_tag("O"),
            self.sort_label(),
            self.select_tail()
        );
        self.ui.text(
            &self.sel_buf,
            VW / 2.0,
            712.0,
            14.0,
            Color::new(0.78, 0.76, 0.88, 0.9),
            Align::Center,
            false,
        );
        self.select_slam_draw();
        // bound memory with hundreds of fighters
        let mut keep: Vec<usize> = cur.to_vec();
        keep.extend(picked.iter().flatten());
        self.reg.trim_cache(&keep);
        if confirm && m > 0 {
            if self.reg.chars[cur[picking]].broken.get() {
                self.msg = crate::i18n::tr3(
                    "Este personagem não pôde ser carregado.",
                    "This character could not be loaded.",
                    "No se pudo cargar este personaje.",
                )
                .into();
                self.screen = Screen::Select {
                    cur,
                    picking,
                    picked,
                };
                return;
            }
            self.audio.sfx("confirm");
            self.sel_flash = (picking, 1.0);
            if matches!(self.mode, Mode::PowerArena | Mode::Boss) {
                self.arena_take_pick(cur);
                return;
            }
            if self.mode.is_team() {
                let me = cur[0];
                if self.already_on_team(me) {
                    self.msg = crate::i18n::tr3(
                        "Este lutador já está na equipe.",
                        "This fighter is already on the team.",
                        "Este luchador ya está en el equipo.",
                    )
                    .into();
                    self.screen = Screen::Select {
                        cur,
                        picking: 0,
                        picked: [None, None],
                    };
                    return;
                }
                self.team_pick.push(me);
                self.note_recent(me);
                self.team_pal.push(
                    self.pal_pick
                        .clamp(1, crate::settings::PALETTE_COUNT as i32),
                );
                let n = self.team_n;
                if self.team_pick.len() < n {
                    self.screen = Screen::Select {
                        cur,
                        picking: 0,
                        picked: [None, None],
                    };
                    return;
                }
                // opponents: random distinct fighters (originals first), then straight to the stage
                let mut pool: Vec<usize> = (0..self.reg.chars.len())
                    .filter(|i| {
                        !self.team_pick.contains(i)
                            && !self.reg.chars[*i].broken.get()
                            && !self.reg.chars[*i].boss
                    })
                    .collect();
                let seed = (get_time() * 1000.0) as usize;
                if !pool.is_empty() {
                    let l = pool.len();
                    pool.rotate_left(seed % l);
                }
                pool.sort_by_key(|&i| self.reg.chars[i].mugen as u8);
                let mut foes: Vec<usize> = pool.into_iter().take(n).collect();
                while foes.len() < n {
                    foes.push(self.team_pick[foes.len() % self.team_pick.len()]);
                }
                let t = if self.mode == Mode::TeamTag {
                    Team::tagged(self.team_pick.clone(), foes)
                } else {
                    Team::new(self.team_pick.clone(), foes, self.mode == Mode::TeamSimul)
                };
                self.sel = (t.members[0][0], t.members[1][0], self.sel.2);
                self.team = Some(t);
                self.open_stages(1);
                return;
            }
            picked[picking] = Some(cur[picking]);
            self.note_recent(cur[picking]);
            self.lock_in(picking, cur[picking]);
            let coop = self.coop && matches!(self.mode, Mode::Arcade | Mode::Survival);
            if picking == 0 && coop {
                picking = 1;
            } else if picking == 0 && self.mode == Mode::Arcade {
                self.arcade_start(cur[0], None);
                return;
            } else if picking == 0 && self.mode == Mode::Story {
                self.story_begin(cur[0]);
                return;
            } else if picking == 0 && self.mode == Mode::Tower {
                self.tower_begin(cur[0]);
                return;
            } else if picking == 0 && self.mode == Mode::Tournament {
                self.tournament_begin(cur[0]);
                return;
            } else if picking == 0 && self.mode == Mode::Survival {
                self.survival_begin(cur[0], None);
                return;
            } else if picking == 1 && coop {
                let Some(me) = picked[0] else {
                    self.screen = Screen::Select {
                        cur,
                        picking: 0,
                        picked: [None, None],
                    };
                    return;
                };
                if cur[1] == me {
                    self.msg = "O parceiro precisa ser outro lutador.".into();
                    self.screen = Screen::Select {
                        cur,
                        picking: 1,
                        picked: [Some(me), None],
                    };
                    return;
                }
                if self.mode == Mode::Arcade {
                    self.arcade_start(me, Some(cur[1]));
                } else {
                    self.survival_begin(me, Some(cur[1]));
                }
                return;
            } else if picking == 0 {
                picking = 1;
            } else {
                self.sel = (picked[0].unwrap(), picked[1].unwrap(), self.sel.2);
                if matches!(self.mode, Mode::PowerArena | Mode::Arena3d) {
                    self.screen = Screen::Vs { t: 0.0, step: 0 };
                } else {
                    self.open_stages(self.sel.2 + 1);
                }

                return;
            }
        }
        if back {
            if self.mode.is_team() && !self.team_pick.is_empty() {
                self.team_pick.pop();
                self.team_pal.pop();
                self.screen = Screen::Select {
                    cur,
                    picking: 0,
                    picked: [None, None],
                };
                return;
            }
            if picking == 1 {
                picking = 0;
                picked = [None, None];
            } else {
                self.screen = Screen::Menu {
                    cur: menu_return::slot(),
                };
                return;
            }
        }
        self.screen = Screen::Select {
            cur,
            picking,
            picked,
        };
        self.draw_boss_toast(dt);
    }

    fn portrait_fit(&mut self, i: usize, x: f32, y: f32, w: f32, h: f32) {
        let e = &self.reg.chars[i];
        let por = if e.mugen {
            e.portrait()
        } else {
            e.tile_portrait(1)
                .or_else(|| e.peek(1).and_then(|d| d.sprites.get(&(9000, 1)).cloned()))
        };
        let Some((im, pw, ph)) =
            por.and_then(|p| p.image.clone().map(|im| (im, p.width, p.height)))
        else {
            return;
        };
        if self.draw_bust(&im, Rect::new(x, y, w, h), 1.0) {
            return;
        }
        let kk = (w / pw).min(h / ph);
        let (tex, _) = self.portrait_texture(&im, kk);
        draw_texture_ex(
            &tex,
            self.ui.x(x + (w - pw * kk) / 2.0),
            self.ui.y(y + (h - ph * kk) / 2.0),
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(pw * kk * self.ui.s, ph * kk * self.ui.s)),
                ..Default::default()
            },
        );
    }

    fn ui_clip(&mut self, x: f32, y: f32, w: f32, h: f32, f: impl FnOnce(&mut App)) {
        let (sx, sy, sw, sh) = (self.ui.x(x), self.ui.y(y), w * self.ui.s, h * self.ui.s);
        set_scissor(Some((sx as i32, sy as i32, sw as i32, sh as i32)));
        f(self);
        set_scissor(None);
    }

    async fn load_step(&mut self, step: u8, wait: bool) -> Result<bool, String> {
        let clock = ume_shell::Clock::now();
        let out = self.load_step_inner(step, wait).await;
        if crate::perf_enabled() {
            let msg = format!(
                "[perf] step {step} ({}): {:.1} ms",
                self.load_label(step),
                clock.elapsed().as_secs_f64() * 1000.0
            );
            #[cfg(target_arch = "wasm32")]
            crate::web_log(&msg);
            #[cfg(not(target_arch = "wasm32"))]
            eprintln!("{msg}");
        }
        out
    }

    async fn load_step_inner(&mut self, step: u8, wait: bool) -> Result<bool, String> {
        let plan = self.load_plan();
        let s = self.sel.2;
        let n = plan.len();
        let st = step as usize;
        if st < n {
            #[cfg(target_arch = "wasm32")]
            for p in &plan {
                let _ = crate::web_sprites::ready(&self.reg.chars[p.2]);
            }
            #[cfg(target_arch = "wasm32")]
            if !crate::web_sprites::ready(&self.reg.chars[plan[st].2])? {
                return Ok(false);
            }
            ume_shell::watchdog::label("load:character");
            if st == 0 {
                self.queue_load(&plan);
            }
            self.advance_stage();
            if !wait
                && self
                    .pending
                    .jobs
                    .get(st)
                    .is_some_and(|j| j.as_ref().is_some_and(|h| !h.is_finished()))
            {
                return Ok(false);
            }
            let job = self.pending.jobs.get_mut(st).and_then(|j| j.take());
            let d = self.finish_fighter(&plan, st, job)?;
            self.pending.defs[plan[st].0].push(d);
        } else if st == n {
            ume_shell::watchdog::label("load:stage");
            if !self.arena3d_ready()? {
                return Ok(false);
            }
            self.pending.jobs.clear();
            let next = match self.pending.stage_job.take() {
                Some(job) => job,
                None => self.fight_stage_job(),
            };
            let job = self.pending.stage_job.insert(next);
            if !job.ready_now() {
                return Ok(false);
            }
            let built = job.take()?;
            self.pending.stage_job = None;
            self.reg.adopt_stage_preview(s, built.preview);
            self.pending.stage = Some(built.stage);
        } else if st == n + 1 {
            ume_shell::watchdog::label("load:session");
            let stage = self.pending.stage.take().ok_or("stage")?;
            let teams = std::mem::take(&mut self.pending.defs);
            let boss_phase = self.arcade_boss_phase();
            let lvl = if let Some(story_lvl) = self.story_level() {
                story_lvl
            } else if let Some(tower_lvl) = self.tower_level() {
                tower_lvl
            } else if let Some(cup_lvl) = self.tournament_level() {
                cup_lvl
            } else if self.mode == Mode::Survival {
                self.survival
                    .map(|s| s.ai_level(self.ai_level))
                    .unwrap_or(self.ai_level)
            } else if boss_phase >= 2 {
                8
            } else {
                match &self.arcade {
                    Some(run) if self.mode == Mode::Arcade => {
                        (2 + run.index as i32 + self.ai_level / 3).min(8)
                    }
                    _ => self.ai_level,
                }
            };
            let leader = |side: usize| -> Pilot {
                match (self.mode, side) {
                    (Mode::Watch, 0) => Pilot::Cpu(Ai::new(lvl, 11)),
                    (Mode::Watch, _) => Pilot::Cpu(Ai::new(lvl, 77)),
                    (Mode::Versus, 0) => Pilot::Human(0),
                    (Mode::Versus, _) => Pilot::Human(1),
                    (Mode::Training, 0) => Pilot::Human(0),
                    (Mode::Training, _) => Pilot::Dummy(self.dummy_plan),
                    (_, 0) => Pilot::Human(0),
                    _ => Pilot::Cpu(Ai::new(lvl, 99)),
                }
            };
            let mut pilots = vec![];
            let replay = self.replaying.clone();
            let ghost = self.ghost.clone();
            let coop = self.coop && matches!(self.mode, Mode::Arcade | Mode::Survival);
            for k in 0..teams[0].len().max(teams[1].len()) {
                for side in 0..2 {
                    if teams[side].get(k).is_some() {
                        pilots.push(if k == 0 {
                            leader(side)
                        } else {
                            Pilot::Cpu(Ai::new(
                                self.partner_level(side, lvl),
                                31 + (side * 7 + k) as u32,
                            ))
                        });
                    }
                }
            }
            if coop && teams[0].len() > 1 && pilots.len() > 2 {
                pilots[2] = Pilot::Human(1);
            }
            if let Some(r) = &ghost {
                if let Some(p) = pilots.get_mut(1) {
                    *p = Pilot::Replay(ghost::tape_for(&r.rec, 1), 0);
                }
            }
            if let Some(r) = &replay {
                for (slot, p) in pilots.iter_mut().enumerate() {
                    *p = Pilot::Replay(
                        r.rec
                            .iter()
                            .map(|b| b.get(slot).copied().unwrap_or(0))
                            .collect(),
                        0,
                    );
                }
            }
            let (simul, tag, seq) = (
                self.holds_audience() || self.team.as_ref().is_some_and(|t| t.simul),
                self.team.as_ref().is_some_and(|t| t.tag),
                self.team.as_ref().is_some_and(|t| !t.whole_squad()),
            );
            let source = replay.as_ref().or(ghost.as_ref());
            let life = if let Some(r) = source {
                r.life
            } else if matches!(self.mode, Mode::Survival | Mode::Story) {
                self.run_life()
            } else {
                self.team
                    .as_ref()
                    .filter(|t| !t.whole_squad())
                    .map(|t| t.life)
                    .unwrap_or([1.0, 1.0])
            };
            let info = self.team.as_ref().map(|t| crate::session::TeamInfo {
                names: [0, 1].map(|sd| {
                    t.members[sd]
                        .iter()
                        .map(|&r| {
                            (
                                self.reg.chars[r]
                                    .name
                                    .split_whitespace()
                                    .next()
                                    .unwrap_or("")
                                    .to_uppercase(),
                                self.reg.chars[r].color,
                            )
                        })
                        .collect()
                }),
                idx: t.idx,
                ko: t.ko.clone(),
                simul: t.whole_squad(),
            });
            self.c.clear_macros();
            let mut sess = Session::new(
                teams,
                stage,
                pilots,
                self.mode == Mode::Training,
                self.mode == Mode::Versus || coop,
                simul,
                tag,
                seq,
                life,
            );
            sess.hud.show_inputs = self.settings.input_history;
            sess.hud.bars = self.sp.as_ref().map(|sp| {
                [
                    sp.bar_span(0, false, sp.localcoord),
                    sp.bar_span(1, false, sp.localcoord),
                ]
            });
            if let Some(t) = &info {
                sess.m.team_lead =
                    [0, 1].map(|sd| t.names[sd].first().map(|n| n.0.clone()).unwrap_or_default());
            }
            if let Some(t) = &info {
                sess.m.team_turns = seq;
                sess.m.team_size = [t.names[0].len(), t.names[1].len()];
                sess.m.team_member = t.idx;
            }
            sess.team = info;
            sess.is_replay = replay.is_some();
            sess.auto_skip_intro = self.settings.skip_intros;
            sess.set_training_infinite(self.mode == Mode::Training && self.training_infinite);
            let seed = source.map_or_else(crate::app::fight_seed::fresh_seed, |r| r.seed);
            sess.m.rng = seed;
            sess.seed = seed;
            self.fight_rules = source
                .map(|r| r.rules)
                .unwrap_or_else(|| self.arcade_rules(self.settings.rules()));
            sess.apply_rules(self.fight_rules);
            self.arena_session(&mut sess);
            if self.mode.arena_props() {
                crate::stages::interactive::populate(&mut sess.m, &sess.stage);
            } else {
                sess.r.fx.keep_floor_clean();
            }
            self.story_tune(&mut sess);
            self.tower_tune(&mut sess);
            self.finale_tune(&mut sess, boss_phase);
            if seq {
                if let Some(t) = &self.team {
                    for side in 0..2 {
                        if let Some(f) = sess
                            .m
                            .fighters
                            .iter_mut()
                            .find(|f| !f.is_helper && f.side == side)
                        {
                            f.power = t.power[side].min(f.power_max);
                        }
                    }
                }
            }
            sess.r.debug = self.debug_boxes;
            crate::hud::debug_panel::set(self.debug_boxes);
            if seq && self.team.as_ref().is_some_and(|t| t.idx != [0, 0]) {
                sess.vfx.banner(
                    crate::i18n::tr3("PRÓXIMO LUTADOR", "NEXT FIGHTER", "SIGUIENTE LUCHADOR"),
                    &format!(
                        "{} vs {}",
                        self.reg.chars[self.sel.0].name, self.reg.chars[self.sel.1].name
                    ),
                    [0.4, 0.9, 1.0],
                );
            }
            self.pending.sess = Some(sess);
        } else if st == n + 2 {
            ume_shell::watchdog::label("load:audio");
            let music = self
                .pending
                .sess
                .as_ref()
                .map(|s| music_pick::resolve(s.stage.music))
                .unwrap_or(0);
            let mut sfx_ready = true;
            if let Some(sess) = &self.pending.sess {
                let mut chars: Vec<crate::audio::CharSounds> = vec![];
                for f in &sess.m.fighters {
                    if !chars.iter().any(|(id, _)| *id == f.def.id) {
                        chars.push((&f.def.id, &f.def.sounds));
                    }
                }
                sfx_ready = self.audio.preload_match(&chars);
            }
            let music_ready = self.audio.music_ready(music);
            if !sfx_ready || !music_ready {
                if wait {
                    std::thread::sleep(std::time::Duration::from_millis(2));
                    return Box::pin(self.load_step(step, wait)).await;
                }
                return Ok(false);
            }
            self.audio.warm_fight_sfx();
            self.audio.prepare_music(music).await;
        } else if !self.warm_step() {
            if wait {
                std::thread::sleep(std::time::Duration::from_millis(2));
                return Box::pin(self.load_step(step, wait)).await;
            }
            return Ok(false);
        }
        Ok(true)
    }

    fn finish_import(&mut self, read: Result<(String, ume_formats::vfs::Vfs), String>) {
        match read.map(|(pack, vfs)| self.reg.finish_import(pack, vfs)) {
            Ok(r) if r.duplicate_pack || (r.chars + r.stages == 0 && r.errors == 0) => {
                self.msg = crate::i18n::tr3(
                    "Pacote já importado",
                    "Pack already imported",
                    "Paquete ya importado",
                )
                .into()
            }
            Ok(r) => {
                boot_holo::request_warm();
                self.reg.sort_mugen();
                self.sel = (
                    self.sel.0.min(self.reg.chars.len() - 1),
                    self.sel.1.min(self.reg.chars.len() - 1),
                    self.sel.2.min(self.reg.stages.len() - 1),
                );
                self.msg = crate::i18n::fill(
                    crate::i18n::tr3(
                        "Importado: {c} personagem(ns), {s} cenário(s){e}",
                        "Imported: {c} character(s), {s} stage(s){e}",
                        "Importado: {c} personaje(s), {s} escenario(s){e}",
                    ),
                    &[
                        ("c", &r.chars.to_string()),
                        ("s", &r.stages.to_string()),
                        (
                            "e",
                            &if r.errors == 0 {
                                String::new()
                            } else {
                                format!(
                                    " · {} {}",
                                    r.errors,
                                    crate::i18n::tr3("erro(s)", "error(s)", "error(es)")
                                )
                            },
                        ),
                    ],
                );
            }
            Err(e) => {
                self.msg = format!(
                    "{}: {e}",
                    crate::i18n::tr3("Zip inválido", "Invalid zip", "Zip no válido")
                )
            }
        }
    }

    fn abort_load(&mut self, e: String) {
        self.msg = e;
        self.pending = Pending::default();
        self.screen = Screen::Menu {
            cur: menu_return::slot(),
        };
    }

    fn mugen_screen(&mut self) {
        self.mugen_screen_step();
    }

    // used by the screenshot tour
    pub fn draw_session_only(&mut self) {
        if let Some(s) = self.session.as_mut() {
            s.draw(&mut self.g, &self.ui);
        }
    }
    pub fn preview_opts<'a>() -> DrawOpts<'a> {
        DrawOpts::default()
    }
    pub fn renderer_new(st: &crate::stages::Stage) -> MatchRenderer {
        MatchRenderer::new(st)
    }
}

/// Pause state for this frame and whether the pause menu may act on `nav::BACK`/`nav::OK`.
///
/// Esc is the pause key and `nav::BACK`; Enter is the pause key and `nav::OK` (Continue).
/// The opening frame consumes both edges, or the menu closes as soon as it shows.
fn pause_step(was_paused: bool, toggle: bool) -> (bool, bool) {
    (was_paused ^ toggle, was_paused)
}

/// Cycle a palette number (1..=PALETTE_COUNT) wrapping on both ends.
pub(crate) fn cycle_palette(cur: i32, dir: i32) -> i32 {
    let n = crate::settings::PALETTE_COUNT as i32;
    let cur = cur.clamp(1, n);
    ((cur - 1 + dir).rem_euclid(n)) + 1
}

/// Numpad notation (2 = down, 6 = forward, 236 = quarter-circle forward).

#[cfg(test)]
mod tests;

#[cfg(target_arch = "wasm32")]
#[path = "e2e_arcade.rs"]
mod arcade;
#[cfg(target_arch = "wasm32")]
#[path = "e2e_fate.rs"]
mod fate;
#[cfg(target_arch = "wasm32")]
#[path = "e2e_survival.rs"]
mod survival;
#[cfg(target_arch = "wasm32")]
mod web {
    use crate::app::{App, Mode, Screen};
    use js_sys::Reflect;
    use wasm_bindgen::JsValue;

    thread_local!(static RESULTS_PREVIEWED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

    fn screen_name(screen: &Screen) -> &'static str {
        match screen {
            Screen::Title => "title",
            Screen::Menu { .. } => "menu",
            Screen::Select { .. } => "select",
            Screen::Stages { .. } => "stages",
            Screen::Vs { .. } => "vs",
            Screen::Fight => "fight",
            Screen::Results { .. } => "results",
            Screen::Story { .. } => "story",
            Screen::StoryCheckpoint { .. } => "story_checkpoint",
            Screen::Tower { .. } => "tower",
            Screen::Tournament { .. } => "tournament",
            Screen::ArenaSetup { .. } => "arena_setup",
            Screen::SurvivalOver { .. } => "survival_over",
            Screen::Controls => "controls",
            Screen::CharTuning { .. } => "char_tuning",
            Screen::StoryStudio { .. } => "story_studio",
            Screen::EpilogueStudio { .. } => "epilogue_studio",
            Screen::Mugen { .. } => "mugen",
            Screen::Market => "market",
            Screen::Online { .. } => "online",
            Screen::Replays { .. } => "replays",
            Screen::PlayerCard { .. } => "player_card",
            Screen::Settings { .. } => "settings",
            Screen::Cutscene { .. } => "cutscene",
        }
    }

    fn enabled() -> bool {
        crate::query_params()
            .iter()
            .any(|(k, v)| k == "e2e" && v != "0")
    }

    fn god_requested() -> bool {
        if crate::query_params()
            .iter()
            .any(|(k, v)| k == "e2e" && v == "god")
        {
            return true;
        }
        Reflect::get(&js_sys::global(), &"__ume_god".into())
            .map(|v| v.is_truthy())
            .unwrap_or(false)
    }

    fn fighter_json(f: &ume_engine::fighter::Fighter) -> String {
        format!(
            "{{\"char\":{:?},\"side\":{},\"x\":{:.1},\"y\":{:.1},\"ground\":{:.1},\"lane\":{:.1},\"facing\":{},\"life\":{:.1},\"max\":{:.1},\"state\":{},\"alive\":{},\"anim\":{},\"anim_elem\":{},\"form\":{},\"forms\":{},\"bars\":{},\"fury\":{},\"possessed\":{}}}",
            f.def.id, f.side, f.pos.x, f.pos.y, f.ground_level, f.lane, f.facing, f.life, f.life_max, f.state_no, f.alive, f.anim_real, f.elem, f.form, f.form_count(), f.life_bars, f.fury, f.possessed
        )
    }

    pub fn publish(app: &mut App) {
        thread_local!(static ON: bool = enabled());
        if !ON.with(|on| *on) {
            return;
        }
        let route_storyboard = crate::query_params()
            .iter()
            .any(|(k, _)| k == "e2e_arcade_storyboard");
        if crate::query_params()
            .iter()
            .any(|(k, _)| k == "e2e_arcade_route" || k == "e2e_arcade_storyboard")
            && matches!(&app.screen, Screen::Menu { .. })
            && app.arcade.is_none()
        {
            let storyboard = if route_storyboard {
                "[[step]]\nstoryboard = \"chars/kfm/intro.def\"\n"
            } else {
                ""
            };
            crate::storage::write(
                "route_kaito.toml",
                &format!("[route]\nid = \"e2e-stage-route\"\n{storyboard}[[step]]\nfight = {{ p2 = [\"bruno\"], stage = \"native:brazil\" }}\n"),
            );
            if let Some(hero) = app
                .reg
                .chars
                .iter()
                .position(|fighter| fighter.id == "umf:kaito")
            {
                app.mode = Mode::Arcade;
                app.sel.0 = hero;
                app.arcade_start(hero, None);
            }
        }
        if crate::query_params()
            .iter()
            .any(|(k, _)| k == "e2e_results")
            && matches!(&app.screen, Screen::Menu { .. })
            && !RESULTS_PREVIEWED.with(|previewed| previewed.get())
        {
            RESULTS_PREVIEWED.with(|previewed| previewed.set(true));
            app.mode = Mode::Cpu;
            app.sel = (0, 1, 0);
            app.screen = Screen::Results { winner: 0, cur: 0 };
        }
        let jump = crate::query_params()
            .iter()
            .find(|(k, _)| k == "e2e_stage")
            .and_then(|(_, v)| v.parse::<usize>().ok());
        if let (Some(stage), Screen::Story { .. }, Some((0, 0, _, 0, _))) =
            (jump, &app.screen, app.story_snapshot())
        {
            app.story_jump_to_stage(stage);
        }
        let cleared = crate::query_params().iter().any(|(k, _)| k == "e2e_clear");
        if let (true, Screen::Story { .. }, Some((0, 0, _, 0, _))) =
            (cleared, &app.screen, app.story_snapshot())
        {
            app.story_clear_preview();
        }
        let helper = crate::query_params().iter().any(|(k, _)| k == "e2e_helper");
        if let (true, Screen::Story { .. }, Some((0, 0, _, 0, _))) =
            (helper, &app.screen, app.story_snapshot())
        {
            app.story_helper_preview();
        }
        let prefight = crate::query_params()
            .iter()
            .any(|(k, _)| k == "e2e_prefight");
        if let (true, Screen::Story { .. }, Some((0, 0, _, 0, _))) =
            (prefight, &app.screen, app.story_snapshot())
        {
            app.story_prefight_preview();
        }
        if crate::query_params().iter().any(|(k, _)| k == "e2e_studio") {
            app.studio_e2e_open();
        }
        let defeat = crate::query_params().iter().any(|(k, _)| k == "e2e_defeat");
        if let (true, Screen::Story { .. }, Some((0, 0, _, 0, _))) =
            (defeat, &app.screen, app.story_snapshot())
        {
            app.story_defeat_preview();
        }
        let checkpoint = crate::query_params()
            .iter()
            .any(|(k, _)| k == "e2e_story_checkpoint");
        if let (true, Screen::Story { .. }, Some((0, 0, _, 0, _))) =
            (checkpoint, &app.screen, app.story_snapshot())
        {
            app.story_jump_to_boss();
            app.story_win();
        }
        let ending = crate::query_params()
            .iter()
            .any(|(k, _)| k == "e2e_epilogue");
        if let (true, Screen::Story { .. }, Some((0, 0, _, 0, _))) =
            (ending, &app.screen, app.story_snapshot())
        {
            app.story_epilogue_begin(app.sel.0, 0);
            if crate::query_params().iter().any(|(k, _)| k == "e2e_ally") {
                app.story_ally_preview();
            }
        }
        super::fate::jump(app);
        super::fate::drop_hero(app);
        super::arcade::jump(app);
        super::arcade::skip_first_round(app);
        super::arcade::break_boss_bars(app);
        super::arcade::drop_rivals(app);
        super::survival::force(app);
        let god = god_requested();
        let mut fighters = String::new();
        let mut over = -1i64;
        let mut paused = false;
        let mut clock = String::from("null");
        let mut objects = String::from("null");
        if let Some(session) = app.session.as_mut() {
            if crate::query_params().iter().any(|(k, _)| k == "e2e_super")
                && session.m.round_state == 2
            {
                let ready = session
                    .m
                    .fighters
                    .first()
                    .is_some_and(|f| f.ctrl && f.state_no != 3000 && f.state_time > 24);
                if ready {
                    let def = session.m.fighters[0].def.clone();
                    if def
                        .movelist
                        .iter()
                        .any(|mv| mv.state == 3000 && mv.cost >= 500.0)
                    {
                        session.m.fighters[0].power = 3000.0;
                        session.m.change_state(0, 3000, def);
                    }
                }
            }
            over = session.over.map(|w| w as i64).unwrap_or(-1);
            paused = session.paused;
            let m = &session.m;
            clock = format!(
                "{{\"tick\":{},\"round\":{},\"round_state\":{},\"round_time\":{},\"timer\":{},\"zoom\":{:.3},\"winner\":{},\"arena\":{},\"arena_half\":{:.0},\"kills\":{},\"foes_total\":{},\"elixir_y\":{},\"elixir_taken\":{},\"wins\":[{},{}],\"rounds_to_win\":{},\"boss\":{},\"boss_bars\":{}}}",
                m.game_time, m.round_no, m.round_state, m.round_time, m.timer, m.zoom, m.winner_side, m.power_arena, m.arena_half, m.swarm.as_ref().map_or(0, |s| s.kills), m.swarm.as_ref().map_or(0, |s| s.total), m.elixir.as_ref().map_or(0.0, |e| e.y), m.elixir.as_ref().is_some_and(|e| e.taken()), m.wins[0], m.wins[1], m.rounds_to_win, m.boss_index().map_or(-1, |i| i as i64), m.boss.map_or(0, |b| b.bars)
            );
            let o = &m.objects;
            objects = format!(
                "{{\"breakables\":{},\"intact\":{},\"pickups\":{},\"goal_ticks\":{}}}",
                o.breakables.len(),
                o.intact_count(),
                o.pickups.len(),
                o.goal_ticks_left().unwrap_or(-1)
            );
            for f in session.m.fighters.iter_mut().filter(|f| !f.is_helper) {
                if god && f.side == 0 && f.alive {
                    f.life = f.life_max;
                }
                if !fighters.is_empty() {
                    fighters.push(',');
                }
                fighters.push_str(&fighter_json(f));
            }
        }
        let story = app.story_snapshot().map_or_else(|| "null".into(), |(stage, wave, credits, score, phase)| {
            let (mercy, helper_pending, helper_cursor, helper_chosen) = app.story_decision_snapshot().unwrap_or((None, false, 0, false));
            let mercy = match mercy { Some(true) => "true", Some(false) => "false", None => "null" };
            let mercy_pending = app.story_mercy_pending();
            let pact_pending = app.story_pact_pending();
            format!("{{\"stage\":{stage},\"wave\":{wave},\"credits\":{credits},\"score\":{score},\"phase\":\"{phase}\",\"pact_pending\":{pact_pending},\"mercy\":{mercy},\"mercy_pending\":{mercy_pending},\"helper_pending\":{helper_pending},\"helper_cursor\":{helper_cursor},\"helper_chosen\":{helper_chosen},\"street\":{}}}", app.session.as_ref().and_then(|s| s.events.as_ref().map(|e| e.report(&s.m))).unwrap_or_else(|| "null".into()))
        });
        let epilogue = app
            .story_epilogue_page()
            .map_or("null".to_string(), |page| page.to_string());
        let (arcade, fate) = (super::arcade::state(app), super::fate::state(app));
        let survival = super::survival::state(app);
        let roster = format!(
            "{{\"chars\":{},\"stages\":{},\"errors\":{},\"sheet_frames\":{},\"tail\":[{}]}}",
            app.reg.chars.len(),
            app.reg.stages.len(),
            app.reg.import_errors.len(),
            App::sheet_preview_frames(),
            app.reg
                .chars
                .iter()
                .rev()
                .take(3)
                .map(|c| format!("\"{}\"", c.id.replace('"', "")))
                .collect::<Vec<_>>()
                .join(",")
        );
        let import = format!(
            "{{\"busy\":{},\"queued\":{}}}",
            crate::webimport::busy(),
            crate::webimport::queued_imports()
        );
        let (query, filtered, unfiltered) = app.market_search_snapshot();
        let market = format!(
            "{{\"query\":{},\"filtered\":{filtered},\"unfiltered\":{unfiltered}}}",
            serde_json::to_string(query).unwrap_or_else(|_| "\"\"".into())
        );
        let select = app.select_state_json();
        let ghost = app.ghost_state_json();
        let net = app.session.as_ref().and_then(|s| s.net.as_ref().map(|n| (n, s.rec.len()))).map_or_else(|| "null".into(), |(n, ticks)| format!("{{\"side\":{},\"ticks\":{ticks},\"rollbacks\":{},\"desyncs\":{},\"lost\":{}}}", n.local, n.rollbacks, n.desyncs, n.lost.is_some()));
        let wasm_mb = core::arch::wasm32::memory_size(0) * 65536 / (1024 * 1024);
        let st = ume_shell::quad::stats();
        let gpu = format!("{{\"v\":{},\"dc\":{},\"up\":{},\"kb\":{},\"rf\":{:.3},\"if\":{:.3},\"resets\":{},\"tresets\":{}}}", st.vertices, st.draw_calls, st.uploads, st.upload_kb, st.rgba_fill, st.index_fill, st.rgba_resets, st.transient_resets);
        let json = format!(
            "{{\"gpu\":{gpu},\"loop_frames\":{},\"menu_cur\":{},\"screen\":\"{}\",\"survival\":{survival},\"ghost\":{ghost},\"epilogue\":{epilogue},\"arcade\":{arcade},\"fate\":{fate},\"story_mode\":{},\"over\":{},\"paused\":{},\"clock\":{},\"roster\":{roster},\"arena3d\":{},\"net\":{net},\"import\":{import},\"market\":{market},\"select\":{select},\"wasm_mb\":{wasm_mb},\"story\":{},\"objects\":{},\"fighters\":[{}]}}",
            app.session.as_ref().map_or(0, |s| s.stage.loop_frames()), match &app.screen { Screen::Menu { cur } => *cur as i64, _ => -1 },
            screen_name(&app.screen),
            app.mode == Mode::Story,
            over,
            paused,
            clock,
            app.arena3d_report(),
            story,
            objects,
            fighters
        );
        let _ = Reflect::set(
            &js_sys::global(),
            &"__ume_state".into(),
            &JsValue::from_str(&json),
        );
    }
}

pub fn publish(app: &mut crate::app::App) {
    #[cfg(target_arch = "wasm32")]
    {
        crate::panic_report::frame_trigger();
        web::publish(app);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = app;
}

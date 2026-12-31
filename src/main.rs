mod app;

mod cinematic;
mod easter;

mod credit_line;
mod flag;

mod fight;
mod gfx;
use fight::{fx_cache, hud, match_stats, passive_fx, photo, postfx, vfx, voice};
mod i18n;

mod clipboard;
mod market;
mod open_link;

mod loading_tips;
mod model3d;
#[cfg(not(target_arch = "wasm32"))]
mod native_import;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod netlink;
mod panic_report;
#[cfg(target_arch = "wasm32")]
mod web_online;

mod render;
mod ring3d;

mod lite;
mod screenpack;
mod session;

mod stage;
use stage::{
    bloom, boss_arena, caldera, court, ghost_deck, mirage, moonless, ordeal_stage, power_arena,
    power_arena_elixir, skyfall, stage_data, stagefx, stagelook, stageprops, stages, storm_eye,
    texgen, toll, void_arena, whiteout,
};

mod modes;
use modes::{
    arena_rules, boss, nemesis, route, story, tournament, tower, trials, tutorial, usurper,
};
mod cli_help;
#[cfg(not(target_arch = "wasm32"))]
mod scan_report;
mod screen_art;
mod toolkit;
mod update;
#[cfg(test)]
mod vfx_camera_tests;
#[cfg(target_arch = "wasm32")]
mod web_sprites;
use toolkit::{
    comic, glow, holo, hud_card, menu_art, poly, spring, title_crt, type_size, ui, ui_adapted,
    ui_adapted_panels, ui_back, ui_progress, ui_tokens, wide_art,
};
mod input;
use input::{controls, gamepad, import_button, keybinds};
mod sound;
use sound::{audio, sound_mix};
mod data;
use data::{
    char_tuning, player_card, profile, profile_tags, registry, replay_link, replays, settings,
    settings_labels, storage, tweaks,
};
mod qa;
use crate::gfx::*;
use qa::{e2e, moves_tour, mugen_tour, perf_tour, pixel_tour, shots, smoke, stage_tour};
type WindowConf = ume_shell::Config;
fn conf() -> WindowConf {
    // window size: saved setting, overridable with `--res 3840x2160`, `--4k`, `--fullscreen`
    let args: Vec<String> = std::env::args().collect();
    // headless probes (no window): used by the release pipeline to verify the stamped version and the published manifest
    if cli_help::requested(&args) {
        print!("{}", cli_help::USAGE);
        std::process::exit(0);
    }
    if args.iter().any(|a| a == "--version") {
        println!("ultimate-mugen {}", update::VERSION);
        std::process::exit(0);
    }
    #[cfg(not(target_arch = "wasm32"))]
    if args.iter().any(|a| a == "--scan-report") {
        crate::scan_report::run();
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    if args.iter().any(|a| a == "--check-update") {
        match update::fetch_latest(update::VERSION) {
            Ok(Some(u)) => println!(
                "update available: {} -> {} ({})",
                update::VERSION,
                u.version,
                update::RELEASES_URL
            ),
            Ok(None) => println!("up to date: {}", update::VERSION),
            Err(e) => {
                eprintln!("update check failed: {e}");
                std::process::exit(1);
            }
        }
        std::process::exit(0);
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    if args.iter().any(|a| a == "--update") {
        std::process::exit(update::update_now());
    }
    let st = settings::Settings::load();
    let (mut w, mut h) = st.window_size();
    let mut exact_size = false;
    if let Some(r) = args
        .iter()
        .position(|a| a == "--res")
        .and_then(|i| args.get(i + 1))
    {
        match settings::parse_res_arg(r) {
            Some(size) => ((w, h), exact_size) = (size, true),
            None => eprintln!("ignoring --res {r}: expected WxH between 320x180 and 16384x16384"),
        }
    }
    if args.iter().any(|a| a == "--4k") {
        ((w, h), exact_size) = ((3840, 2160), true);
    }
    // a browser only grants fullscreen from a user gesture: never auto-request it there, the request would be
    // rejected and the window would end up believing it is fullscreen
    let fullscreen = !cfg!(target_arch = "wasm32")
        && (st.fullscreen || args.iter().any(|a| a == "--fullscreen"));
    ume_shell::Config {
        title: "Ultimate MUGEN".into(),
        width: w,
        height: h,
        fullscreen,
        exact_size,
        max_frames: std::env::var("UME_FRAMES")
            .ok()
            .and_then(|v| v.parse().ok()),
    }
}

#[cfg(target_arch = "wasm32")]
pub mod web_input;
#[cfg(target_arch = "wasm32")]
pub mod webimport;
#[cfg(not(target_arch = "wasm32"))]
pub fn take_imports() -> Vec<Vec<u8>> {
    native_import::take()
}

/// Query string of the page (`?p1=...)`, percent-decoded, for the web deep link.
#[cfg(target_arch = "wasm32")]
pub fn query_params() -> Vec<(String, String)> {
    let Ok(location) = js_sys::Reflect::get(&js_sys::global(), &"location".into()) else {
        return vec![];
    };
    let Ok(search) = js_sys::Reflect::get(&location, &"search".into()) else {
        return vec![];
    };
    let raw = search.as_string().unwrap_or_default();
    raw.trim_start_matches('?')
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|pair| {
            let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
            (percent_decode(k), percent_decode(v))
        })
        .collect()
}

/// Console log from Rust, used by the browser diagnostics (`?perf=1`).
#[cfg(target_arch = "wasm32")]
pub fn web_log(msg: &str) {
    let Ok(console) = js_sys::Reflect::get(&js_sys::global(), &"console".into()) else {
        return;
    };
    let Ok(log) = js_sys::Reflect::get(&console, &"log".into()) else {
        return;
    };
    if let Some(f) = wasm_bindgen::JsCast::dyn_ref::<js_sys::Function>(&log) {
        let _ = f.call1(&console, &js_sys::JsString::from(msg));
    }
}

fn perf_clock() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::Date::now()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs_f64() * 1000.0)
            .unwrap_or(0.0)
    }
}

pub fn init_perf() {
    ume_formats::perf::set_clock(perf_clock);
    #[cfg(target_arch = "wasm32")]
    ume_formats::perf::set_sink(web_log);
    #[cfg(not(target_arch = "wasm32"))]
    ume_formats::perf::set_sink(perf_log);
    ume_formats::perf::enable(perf_enabled());
}

#[cfg(not(target_arch = "wasm32"))]
fn perf_log(msg: &str) {
    eprintln!("{msg}");
}

#[allow(dead_code)]
pub fn perf_enabled() -> bool {
    #[cfg(target_arch = "wasm32")]
    if query_params().iter().any(|(k, v)| k == "perf" && v != "0") {
        return true;
    }
    #[cfg(not(target_arch = "wasm32"))]
    std::env::var("UME_TRACE").is_ok_and(|v| v != "0")
}

#[cfg(target_arch = "wasm32")]
fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' if i + 2 < b.len() => match u8::from_str_radix(&s[i + 1..i + 3], 16) {
                Ok(v) => {
                    out.push(v);
                    i += 3;
                }
                Err(_) => {
                    out.push(b'%');
                    i += 1;
                }
            },
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[allow(dead_code)]
fn main() {
    if let Err(e) = run_async(conf(), game()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

async fn game() {
    let args: Vec<String> = std::env::args().collect();
    let has = |f: &str| args.iter().any(|a| a == f);
    init_perf();
    crate::panic_report::install();
    crate::panic_report::debug_trigger();
    let shots = args
        .iter()
        .position(|a| a == "--shots")
        .and_then(|i| args.get(i + 1))
        .cloned();
    #[cfg(target_arch = "wasm32")]
    let touch_dev = web_input::is_touch();
    #[cfg(not(target_arch = "wasm32"))]
    let touch_dev = cfg!(any(target_os = "android", target_os = "ios"));
    let mut app = app::App::new(
        has("--touch") || touch_dev,
        (shots.is_none() || has("--shots-audio")) && !has("--mute") && !smoke::requested(),
    )
    .await;
    #[cfg(target_arch = "wasm32")]
    app.apply_deep_link();
    #[cfg(target_arch = "wasm32")]
    app.apply_replay_link();
    #[cfg(target_arch = "wasm32")]
    app.apply_room_link();
    #[cfg(target_arch = "wasm32")]
    crate::web_sprites::prefetch_menu(
        app.reg
            .chars
            .iter()
            .filter(|entry| !entry.mugen)
            .map(crate::web_sprites::pack_name)
            .collect(),
    );
    if let Some(dir) = shots {
        shots::run(&mut app, &dir).await;
        return;
    }
    if smoke::requested() {
        smoke::run_and_exit(&mut app).await;
        return;
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    match netlink::NetArgs::parse(&args) {
        Ok(Some(n)) => app.start_netplay(&n).await,
        Ok(None) => {}
        Err(e) => app.msg = e,
    }
    loop {
        app.frame().await;
        #[cfg(target_arch = "wasm32")]
        web_input::vpad_fight(app.pad_kind());
        if app.quit {
            break;
        }
        next_frame().await;
    }
}

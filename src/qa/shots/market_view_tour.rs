use super::screen;
use crate::app::{App, Screen};
use crate::market::ask::Ask;
use std::sync::Arc;
use ume_market::catalog::{detect, Tree, TreeEntry};
use ume_market::persist::{catalog_key, MemPersist, Persist, STATE_KEY};
use ume_market::view::Format;
use ume_market::{Installed, MarketError, MarketState, RepoRef};

const MUGEN: [&str; 12] = [
    "Aquaman",
    "Batman_Rebirth",
    "BlackPanther",
    "BlackWidow",
    "CaptainAmerica",
    "Cell_Perfect_Form",
    "Goku_SS4",
    "Deadpool",
    "Ironman",
    "Spiderman",
    "Thanos",
    "Storm",
];
const UMF: [&str; 2] = ["BlackWidow_UMF", "Goku_SSJ4_UMF"];
const SQUAD: [&str; 3] = ["Ryu", "Ken", "Chun_Li"];
const STAGES: [&str; 2] = ["Academia_Ninja", "Campo3"];

fn tree() -> Tree {
    let mut entries = Vec::new();
    let mut add = |path: String, size: u64| {
        let sha = format!(
            "{:040x}",
            path.bytes()
                .fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64)
                    .wrapping_mul(0x100000001b3))
        );
        entries.push(TreeEntry { path, size, sha });
    };
    for n in MUGEN {
        add(format!("chars/{n}.zip"), 6_000_000);
        add(format!("previews/chars/{n}.png"), 40_000);
    }
    add("chars/StreetPack.zip".into(), 30_000_000);
    for n in UMF {
        add(format!("umf/{n}.zip"), 9_000_000);
        add(format!("previews/umf/{n}.png"), 40_000);
    }
    for n in STAGES {
        add(format!("stages/{n}.zip"), 12_000_000);
        add(format!("previews/stages/{n}.png"), 60_000);
    }
    Tree {
        entries,
        truncated: false,
    }
}

fn seed(app: &mut App) -> String {
    let repo = RepoRef::parse("example/fighters").unwrap();
    let catalog = detect(&tree(), "", &repo.name);
    let persist = Arc::new(MemPersist::new());
    let mut state = MarketState::default();
    state.add_repo(repo.clone());
    state.repo_mut(&repo.key()).unwrap().item_count = catalog.items.len();
    state.repo_mut(&repo.key()).unwrap().listed_at = ume_market::now_secs();
    for (name, version, active) in [
        ("Aquaman", None, true),
        ("Goku_SS4", Some("stale"), true),
        ("BlackWidow_UMF", None, true),
        ("Storm", Some("stale"), false),
    ] {
        let it = catalog.items.iter().find(|i| i.name == name).unwrap();
        persist
            .write(
                &ume_market::persist::item_key(&repo.key(), &it.id),
                &ume_market::bundle::encode(&[(it.files[0].path.clone(), vec![0u8])]),
            )
            .unwrap();
        state.upsert_installed(Installed {
            repo_key: repo.key(),
            item_id: it.id.clone(),
            kind: it.kind,
            name: it.name.clone(),
            bytes: it.bytes,
            files: 1,
            active,
            installed_at: 1,
            version: version.map_or(it.version.clone(), str::to_string),
        });
    }
    state.grid_view = true;
    let info = |fighters: &[&str]| ume_market::packinfo::PackInfo {
        fighters: fighters.iter().map(|n| n.to_string()).collect(),
        stages: vec![],
    };
    for it in catalog.items.iter().filter(|i| {
        i.kind == ume_market::Kind::Pack
            && i.id.ends_with(".zip")
            && !i.id.starts_with("pack:stages/")
    }) {
        let fighters = if it.name == "StreetPack" {
            SQUAD.to_vec()
        } else {
            vec![it.name.as_str()]
        };
        persist
            .write(
                &format!("zipinfo/{}/{}", repo.key(), it.version),
                &serde_json::to_vec(&info(&fighters)).unwrap(),
            )
            .unwrap();
    }
    if let Ok(dir) = std::env::var("UME_MARKET_PREVIEWS") {
        for e in catalog
            .support
            .iter()
            .filter(|e| e.path.starts_with("previews/"))
        {
            if let Ok(bytes) =
                std::fs::read(format!("{dir}/{}", e.path.trim_start_matches("previews/")))
            {
                persist
                    .write(&format!("portrait/{}/{}", repo.key(), e.sha), &bytes)
                    .unwrap();
            }
        }
    }
    persist
        .write(
            &catalog_key(&repo.key()),
            &serde_json::to_vec(&catalog).unwrap(),
        )
        .unwrap();
    persist.write(STATE_KEY, &state.to_json()).unwrap();
    app.market = crate::market::Market::with_persist(persist);
    app.market.finish_hydration();
    app.market.poll();
    repo.key()
}

async fn private_repository(app: &mut App, dir: &str, key: &str) {
    let sample = "github_pat_0123456789abcdef";
    app.market_ui_ask(Some(Ask::Repo));
    app.market_ui_type(key);
    screen(app, dir, "market-private-1-add", 10).await;
    app.market_ui_ask(Some(Ask::RepoToken(key.into())));
    screen(app, dir, "market-private-2-ask", 10).await;
    app.market_ui_type(sample);
    screen(app, dir, "market-private-3-typed", 10).await;
    app.market_ui_ask(None);
    app.market.preview_private(key, sample);
    screen(app, dir, "market-private-4-saved", 20).await;
    app.market_ui_ask(Some(Ask::RepoToken(key.into())));
    screen(app, dir, "market-private-5-change", 10).await;
    app.market_ui_ask(Some(Ask::GeneralToken));
    screen(app, dir, "market-private-6-general", 10).await;
    app.market_ui_ask(None);
    for (name, error, has_token) in [
        ("7-refused", MarketError::BadToken, true),
        ("8-no-permission", MarketError::Forbidden, true),
        ("9-not-found", MarketError::NotFound, false),
    ] {
        app.market.preview_refusal(key, &error, has_token);
        screen(app, dir, &format!("market-private-{name}"), 10).await;
    }
}

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    let key = seed(app);
    app.screen = Screen::Market;
    screen(app, dir, "market-grid", 90).await;
    app.market_ui_filter(Some(Format::Umf), false);
    screen(app, dir, "market-grid-umf", 20).await;
    app.market_ui_filter(None, true);
    screen(app, dir, "market-grid-outdated", 20).await;
    app.market_ui_filter(None, false);
    app.market_ui_mark(&key, "pack:chars/StreetPack.zip");
    screen(app, dir, "market-grid-marked", 20).await;
    app.market_ui_filter(None, false);
    app.market.state.grid_view = false;
    screen(app, dir, "market-list", 20).await;
    app.market_ui_filter(Some(Format::Mugen), false);
    screen(app, dir, "market-list-mugen", 20).await;
    app.market_ui_filter(None, false);
    app.market_ui_mark(&key, "pack:umf/Goku_SSJ4_UMF.zip");
    app.market.state.grid_view = true;
    app.market_ui_view_installed();
    screen(app, dir, "market-grid-installed", 30).await;
    private_repository(app, dir, &key).await;
}

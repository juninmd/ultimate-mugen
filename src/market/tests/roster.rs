use super::*;
use ume_market::persist::DIGESTS_KEY;

fn install(m: &mut Market, repo_key: &str, persist: &Arc<MemPersist>, id: &str) -> Item {
    let files = elecbyte_files();
    let item = Item {
        id: id.into(),
        ..character_item(&files)
    };
    finish_install(
        &m.events,
        &(persist.clone() as Arc<dyn Persist>),
        repo_key.to_string(),
        item.clone(),
        Ok(files),
    );
    m.poll();
    item
}

fn restart(persist: &Arc<MemPersist>) -> (Market, Registry) {
    let mut m = Market::with_persist(persist.clone());
    m.finish_hydration();
    let mut reg = Registry::new();
    let start = Instant::now();
    while m.loading_installed() && start.elapsed() < Duration::from_secs(10) {
        m.poll();
        m.apply_to(&mut reg);
        std::thread::sleep(Duration::from_millis(5));
    }
    m.poll();
    (m, reg)
}

fn market_keys(reg: &Registry) -> Vec<String> {
    reg.chars
        .iter()
        .filter(|c| c.id.contains("market:"))
        .map(|c| c.key.clone())
        .collect()
}

#[test]
fn a_big_collection_enters_the_roster_over_several_frames() {
    let (mut m, repo_key, persist) = market_with_repo();
    let mut reg = Registry::new();
    for id in ["one", "two", "three"] {
        install(&mut m, &repo_key, &persist, id);
    }
    for left in [2, 1, 0] {
        assert_eq!(m.installed_progress(), (2 - left, 3));
        m.apply_for(&mut reg, Duration::ZERO);
        assert_eq!(
            m.loading_installed(),
            left > 0,
            "the loading screen waits for the packs still in line"
        );
    }
    assert_eq!(m.installed_progress(), (3, 3));
}

#[test]
fn a_pack_turned_off_while_waiting_never_enters_the_roster() {
    let (mut m, repo_key, persist) = market_with_repo();
    let mut reg = Registry::new();
    let before = reg.chars.len();
    let item = install(&mut m, &repo_key, &persist, "waiting");
    m.set_active([(repo_key.as_str(), item.id.as_str())], false);
    while m.has_registry_work() {
        m.apply_to(&mut reg);
    }
    assert_eq!(reg.chars.len(), before);
}

#[test]
fn the_identity_of_an_installed_fighter_is_computed_once_and_renewed_by_an_update() {
    let (mut m, repo_key, persist) = market_with_repo();
    let mut reg = Registry::new();
    install(&mut m, &repo_key, &persist, "kfm");
    m.apply_to(&mut reg);
    m.poll();
    let computed = market_keys(&reg);
    assert_eq!(
        market_keys(&restart(&persist).1),
        computed,
        "favorites and records are saved under this key"
    );

    let saved = String::from_utf8(persist.read(DIGESTS_KEY).unwrap()).unwrap();
    let digest = saved
        .split("sff\":")
        .nth(1)
        .unwrap()
        .split(['}', ','])
        .next()
        .unwrap()
        .to_string();
    persist
        .write(DIGESTS_KEY, saved.replace(&digest, "7").as_bytes())
        .unwrap();
    let (mut m, mut reg) = restart(&persist);
    assert_ne!(
        market_keys(&reg),
        computed,
        "a restart must read the stored digest instead of the whole sprite file"
    );

    install(&mut m, &repo_key, &persist, "kfm");
    m.apply_to(&mut reg);
    assert_eq!(market_keys(&reg), computed);
}

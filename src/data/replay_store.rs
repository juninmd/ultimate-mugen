use crate::replays::{self, Entry, StoredReplay};
use std::path::{Path, PathBuf};

pub fn dir() -> PathBuf {
    replays::dir()
}

pub fn list(dir: &Path) -> Vec<Entry> {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = dir;
        wasm::list()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        replays::list(dir)
    }
}

pub fn problems(dir: &Path) -> Vec<(PathBuf, String)> {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = dir;
        wasm::problems()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        replays::problems(dir)
    }
}

pub fn save(dir: &Path, replay: &StoredReplay) -> Result<PathBuf, String> {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = dir;
        wasm::save(replay)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        replays::save(dir, replay)
    }
}

pub fn rename(path: &Path, label: &str) -> Result<PathBuf, String> {
    #[cfg(target_arch = "wasm32")]
    {
        wasm::rename(path, label)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        replays::rename(path, label)
    }
}

pub fn delete(path: &Path) -> Result<(), String> {
    #[cfg(target_arch = "wasm32")]
    {
        wasm::delete(path)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        replays::delete(path)
    }
}

pub fn prune(dir: &Path, keep: usize) {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = dir;
        wasm::prune(keep);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        replays::prune(dir, keep);
    }
}

#[cfg(target_arch = "wasm32")]
mod wasm {
    use super::*;
    use crate::storage;

    const KEY: &str = "ultimate-mugen.replays";

    fn read_all() -> Vec<StoredReplay> {
        let Some(text) = storage::read(KEY) else {
            return vec![];
        };
        let Ok(list) = serde_json::from_str::<Vec<String>>(&text) else {
            return vec![];
        };
        list.iter()
            .filter_map(|s| StoredReplay::from_json(s).ok())
            .collect()
    }

    fn write_all(list: &[StoredReplay]) {
        let encoded: Vec<String> = list.iter().map(StoredReplay::to_json).collect();
        if let Ok(text) = serde_json::to_string(&encoded) {
            storage::write(KEY, &text);
        }
    }

    fn path_of(r: &StoredReplay) -> PathBuf {
        PathBuf::from(format!("ume-replay:{}:{}", r.saved_at, r.label))
    }

    fn key_of(path: &Path) -> Option<(u64, String)> {
        let s = path.to_str()?.strip_prefix("ume-replay:")?;
        let (at, label) = s.split_once(':')?;
        Some((at.parse().ok()?, label.to_string()))
    }

    fn sorted(mut list: Vec<StoredReplay>) -> Vec<StoredReplay> {
        list.sort_by(|a, b| {
            b.saved_at
                .cmp(&a.saved_at)
                .then_with(|| a.label.cmp(&b.label))
        });
        list
    }

    pub(super) fn save(replay: &StoredReplay) -> Result<PathBuf, String> {
        let mut list = read_all();
        list.retain(|r| r.saved_at != replay.saved_at || r.label != replay.label);
        list.push(replay.clone());
        let mut list = sorted(list);
        list.truncate(64);
        write_all(&list);
        Ok(path_of(replay))
    }

    pub(super) fn list() -> Vec<Entry> {
        sorted(read_all())
            .into_iter()
            .map(|replay| Entry {
                path: path_of(&replay),
                replay,
            })
            .collect()
    }

    pub(super) fn problems() -> Vec<(PathBuf, String)> {
        let Some(text) = storage::read(KEY) else {
            return vec![];
        };
        match serde_json::from_str::<Vec<String>>(&text) {
            Ok(list) => list
                .iter()
                .enumerate()
                .filter_map(|(i, s)| {
                    StoredReplay::from_json(s)
                        .err()
                        .map(|e| (PathBuf::from(format!("replay {i}")), e))
                })
                .collect(),
            Err(e) => vec![(PathBuf::from(KEY), format!("Replay inválido: {e}"))],
        }
    }

    pub(super) fn rename(path: &Path, label: &str) -> Result<PathBuf, String> {
        let key = key_of(path).ok_or("Replay inválido: caminho desconhecido")?;
        let mut list = read_all();
        let Some(r) = list
            .iter_mut()
            .find(|r| r.saved_at == key.0 && r.label == key.1)
        else {
            return Err("Replay não encontrado".into());
        };
        r.label = label.trim().to_string();
        if r.label.is_empty() {
            r.label = "Replay".into();
        }
        let out = path_of(r);
        write_all(&list);
        Ok(out)
    }

    pub(super) fn delete(path: &Path) -> Result<(), String> {
        let key = key_of(path).ok_or("Replay inválido: caminho desconhecido")?;
        let mut list = read_all();
        let before = list.len();
        list.retain(|r| r.saved_at != key.0 || r.label != key.1);
        if list.len() == before {
            return Err("Replay não encontrado".into());
        }
        write_all(&list);
        Ok(())
    }

    pub(super) fn prune(keep: usize) {
        let list = read_all();
        if list.len() > keep {
            let mut list = sorted(list);
            list.truncate(keep);
            write_all(&list);
        }
    }
}

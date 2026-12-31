use super::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ume_formats::vfs::FileHandle;
use ume_market::persist::DIGESTS_KEY;

#[derive(Default, Serialize, Deserialize)]
struct Pack {
    installed_at: u64,
    files: BTreeMap<String, u64>,
}

#[derive(Default)]
pub(super) struct Digests {
    packs: BTreeMap<String, Pack>,
    unsaved: bool,
}

pub(super) fn sprite_banks(vfs: &Vfs) -> Vec<(String, FileHandle)> {
    vfs.keys()
        .filter(|key| key.ends_with(".sff"))
        .filter_map(|key| Some((key.clone(), vfs.handle(key)?)))
        .collect()
}

impl Digests {
    pub(super) fn load(persist: &dyn Persist) -> Digests {
        let packs = persist
            .read(DIGESTS_KEY)
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Digests {
            packs,
            unsaved: false,
        }
    }

    pub(super) fn trust(&self, tag: &str, installed_at: u64, banks: &[(String, FileHandle)]) {
        let Some(pack) = self
            .packs
            .get(tag)
            .filter(|pack| pack.installed_at == installed_at)
        else {
            return;
        };
        for (key, bank) in banks {
            if let Some(digest) = pack.files.get(key) {
                bank.trust_digest(*digest);
            }
        }
    }

    pub(super) fn learn(&mut self, tag: &str, installed_at: u64, banks: &[(String, FileHandle)]) {
        let files: BTreeMap<String, u64> = banks
            .iter()
            .filter_map(|(key, bank)| Some((key.clone(), bank.digest()?)))
            .collect();
        let known = self
            .packs
            .get(tag)
            .is_some_and(|pack| pack.installed_at == installed_at && pack.files == files);
        if !known && !files.is_empty() {
            self.packs.insert(
                tag.to_string(),
                Pack {
                    installed_at,
                    files,
                },
            );
            self.unsaved = true;
        }
    }

    pub(super) fn forget(&mut self, tag: &str) {
        self.unsaved |= self.packs.remove(tag).is_some();
    }

    pub(super) fn save(&mut self, persist: &dyn Persist) {
        if std::mem::take(&mut self.unsaved) {
            let _ = serde_json::to_vec(&self.packs).map(|bytes| persist.write(DIGESTS_KEY, &bytes));
        }
    }
}

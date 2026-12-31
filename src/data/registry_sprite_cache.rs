use super::{CharEntry, Src};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;
use ume_engine::chardef::CharDef;
use ume_engine::chardef::Sprite;
use ume_native::{select_portrait, sprite_pack_revision, MenuStats};

thread_local! {
    static TILE_PORTRAITS: RefCell<HashMap<(String, i32), (u64, Option<Sprite>)>> = RefCell::new(HashMap::new());
}

impl CharEntry {
    pub(super) fn pack_revision(&self) -> u64 {
        match &self.src {
            Src::Native(character) if ume_native::has_links(character) => {
                sprite_pack_revision(&character.id) ^ ume_native::links_revision(character)
            }
            Src::Native(character) => sprite_pack_revision(&character.id),
            Src::Mugen { .. } => 0,
        }
    }
    pub(super) fn refresh_sprite_pack(&self) {
        let revision = self.pack_revision();
        if revision != self.sprite_revision.replace(revision) {
            self.unload();
        }
    }
    pub(super) fn sprite_pack_changed_since(&self, revision: u64) -> bool {
        self.pack_revision() != revision
    }
    pub fn cached_tile_portrait(&self, pal: i32) -> Option<Option<Sprite>> {
        let Src::Native(character) = &self.src else {
            return Some(self.portrait());
        };
        if let Some(own) = crate::model3d::portrait(&character.id) {
            return Some(Some(own));
        }
        let revision = sprite_pack_revision(&character.id);
        let key = (character.id.clone(), pal);
        TILE_PORTRAITS.with(|cache| {
            cache
                .borrow()
                .get(&key)
                .filter(|(cached, _)| *cached == revision)
                .map(|(_, sprite)| sprite.clone())
        })
    }
    pub fn tile_portrait(&self, pal: i32) -> Option<Sprite> {
        if let Some(cached) = self.cached_tile_portrait(pal) {
            return cached;
        }
        let Src::Native(character) = &self.src else {
            return None;
        };
        let sprite = ume_formats::perf::time(&format!("portrait:{}", character.id), || {
            select_portrait(character, pal)
        });
        TILE_PORTRAITS.with(|cache| {
            cache.borrow_mut().insert(
                (character.id.clone(), pal),
                (sprite_pack_revision(&character.id), sprite.clone()),
            )
        });
        sprite
    }
    pub fn tile_art_ready(&self) -> bool {
        match &self.src {
            Src::Native(character) => {
                !cfg!(target_arch = "wasm32")
                    || crate::model3d::is_3d(&character.id)
                    || ume_native::has_sprite_pack(&character.id)
            }
            Src::Mugen { .. } => true,
        }
    }
    pub fn stats(&self) -> MenuStats {
        let written = match &self.src {
            Src::Native(nc) => nc.menu_stats(),
            Src::Mugen { vfs, def } => {
                let (attack, life, walk) =
                    ume_engine::loader::load_mugen_stats(vfs, def).unwrap_or((100.0, 1000.0, 2.4));
                MenuStats::without_moves(attack, life, walk)
            }
        };
        crate::char_tuning::get(&self.key).shown(written)
    }
    pub fn peek(&self, pal: i32) -> Option<Arc<CharDef>> {
        self.refresh_sprite_pack();
        if let Some(d) = self.cache.borrow().get(&pal) {
            return Some(d.clone());
        }
        self.preview
            .borrow()
            .get(&pal)
            .map(|(preview, _)| preview.clone())
    }
}

use super::{drop_off_thread, CharEntry, Registry};
use std::sync::Arc;
use ume_engine::chardef::CharDef;

const FULL_MUGEN: usize = 6;
const FULL_NATIVE: usize = if cfg!(target_arch = "wasm32") { 2 } else { 4 };
const PREVIEW_BYTES: usize = if cfg!(target_arch = "wasm32") {
    32 << 20
} else {
    128 << 20
};

pub(super) fn art_bytes(d: &CharDef) -> usize {
    let indexed: usize = d
        .indexed
        .values()
        .map(|sheet| sheet.pixels.held_bytes())
        .sum();
    let painted: usize = d
        .sprites
        .values()
        .filter_map(|sprite| sprite.image.as_ref())
        .map(|image| image.w as usize * image.h as usize * 4)
        .sum();
    indexed + painted
}

fn excess(mut held: Vec<(u64, usize, usize)>, total: usize, cap: usize) -> Vec<usize> {
    held.sort_unstable();
    let mut over = total.saturating_sub(cap);
    let mut dropped = vec![];
    for (_, weight, index) in held {
        if over == 0 {
            break;
        }
        over = over.saturating_sub(weight);
        dropped.push(index);
    }
    dropped
}

impl CharEntry {
    pub fn preview_in_use(&self, pal: i32) -> bool {
        let ready = self.peek(pal).is_some();
        if ready {
            self.touch();
        }
        ready
    }

    pub(super) fn drop_full(&self) {
        let full: Vec<Arc<CharDef>> = self.cache.borrow_mut().drain().map(|(_, d)| d).collect();
        if !full.is_empty() {
            drop_off_thread(full);
        }
    }

    pub(super) fn drop_previews(&self) {
        let previews: Vec<_> = self.preview.borrow_mut().drain().collect();
        if !previews.is_empty() {
            drop_off_thread(previews);
        }
    }

    fn preview_bytes(&self) -> usize {
        self.preview.borrow().values().map(|(_, bytes)| bytes).sum()
    }
}

impl Registry {
    pub fn trim_cache(&self, keep: &[usize]) {
        self.trim_full(keep);
        self.trim_previews(keep, PREVIEW_BYTES);
        self.stop_unpacking(keep);
    }

    pub fn trim_for_fight(&self, keep: &[usize]) {
        self.trim_full(keep);
        self.trim_previews(keep, 0);
        self.stop_unpacking(&[]);
    }

    fn stop_unpacking(&self, keep: &[usize]) {
        let others = self
            .chars
            .iter()
            .enumerate()
            .filter(|(i, _)| !keep.contains(i));
        others.for_each(|(_, entry)| entry.drop_art());
    }

    fn trim_full(&self, keep: &[usize]) {
        for (mugen, cap) in [(true, FULL_MUGEN), (false, FULL_NATIVE)] {
            let held = |c: &CharEntry| c.mugen == mugen && !c.cache.borrow().is_empty();
            self.trim(keep, cap, |c| held(c) as usize, CharEntry::drop_full);
        }
    }

    fn trim_previews(&self, keep: &[usize], cap: usize) {
        self.trim(
            keep,
            cap,
            CharEntry::preview_bytes,
            CharEntry::drop_previews,
        );
    }

    fn trim(
        &self,
        keep: &[usize],
        cap: usize,
        weigh: impl Fn(&CharEntry) -> usize,
        drop: impl Fn(&CharEntry),
    ) {
        let total: usize = self.chars.iter().map(&weigh).sum();
        if total <= cap {
            return;
        }
        let held = self
            .chars
            .iter()
            .enumerate()
            .map(|(i, c)| (c.last_use.get(), weigh(c), i))
            .filter(|(_, weight, i)| *weight > 0 && !keep.contains(i))
            .collect();
        for i in excess(held, total, cap) {
            drop(&self.chars[i]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn going_back_to_a_fighter_finds_its_preview_while_the_art_fits() {
        assert!(excess(vec![(1, 10, 0), (2, 10, 1)], 20, 20).is_empty());
        assert_eq!(
            excess(vec![(3, 10, 0), (1, 10, 1), (2, 10, 2)], 30, 15),
            [1, 2],
            "oldest first"
        );
    }

    #[test]
    fn a_fight_frees_the_previews_of_everybody_else() {
        let mut reg = Registry::new();
        reg.import_zip(include_bytes!("../../../assets/mugen/elecbyte.zip"))
            .unwrap();
        let [a, b] = [0, 1].map(|nth| {
            reg.chars
                .iter()
                .enumerate()
                .filter(|(_, c)| c.mugen)
                .nth(nth)
                .unwrap()
                .0
        });
        for i in [a, b] {
            reg.chars[i].load_preview(1).unwrap();
        }
        reg.trim_cache(&[a]);
        assert!(reg.chars[b].preview_in_use(1), "both fit");
        reg.trim_for_fight(&[a]);
        assert!(reg.chars[a].preview_in_use(1) && !reg.chars[b].preview_in_use(1));
    }
}

use super::{build, CharEntry, Src, MAX_STREAMS};
use std::sync::Arc;
use std::thread::{Builder, JoinHandle};
use ume_engine::chardef::CharDef;
use ume_engine::loader::{load_mugen_menu, mugen_sprite_key};
use ume_native::{compile_native_preview, MENU_ANIMS};

const UNPACK_SLICE_SECS: f64 = 0.006;

fn build_preview(src: &Src, pal: i32, name: &str) -> Result<CharDef, String> {
    match src {
        Src::Native(character) => Ok(compile_native_preview(character, pal)),
        Src::Mugen { vfs, def } => {
            load_mugen_menu(vfs, def, pal, &MENU_ANIMS).map(|mut preview| {
                preview.display_name = name.to_string();
                preview
            })
        }
    }
}

impl CharEntry {
    pub fn load_preview(&self, pal: i32) -> Result<Arc<CharDef>, String> {
        if let Some(ready) = self.peek(pal) {
            self.touch();
            return Ok(ready);
        }
        if let Some(error) = self.errs.borrow().get(&pal) {
            return Err(error.clone());
        }
        let label = format!("preview:{}", self.id);
        let built = ume_formats::perf::time(&label, || build_preview(&self.src, pal, &self.name));
        self.keep_preview(pal, built)
    }

    pub fn stream_preview(&self, pal: i32) {
        if cfg!(target_arch = "wasm32") {
            if self.art_unpacked() {
                let _ = self.load_preview(pal);
                self.drop_art();
            }
        } else if self.peek(pal).is_none() && self.may_start(pal) {
            let (src, name, revision) = (self.src.clone(), self.name.clone(), self.pack_revision());
            let thread = Builder::new().name("char-preview".into());
            if let Ok(job) = thread.spawn(move || build_preview(&src, pal, &name)) {
                self.jobs.borrow_mut().preview.insert(pal, (revision, job));
            }
        }
    }

    fn art_unpacked(&self) -> bool {
        let Src::Mugen { vfs, def } = &self.src else {
            return true;
        };
        let mut jobs = self.jobs.borrow_mut();
        if jobs.art.is_none() {
            jobs.art = mugen_sprite_key(vfs, def).and_then(|key| vfs.unpack_in_slices(&key));
        }
        let clock = ume_shell::Clock::now();
        let in_time = || clock.elapsed().as_secs_f64() < UNPACK_SLICE_SECS;
        jobs.art.as_mut().is_none_or(|art| art.step(in_time))
    }

    pub(super) fn drop_art(&self) {
        self.jobs.borrow_mut().art = None;
    }

    pub fn stream_full(&self, pal: i32) -> Option<Arc<CharDef>> {
        if let Some(ready) = self.cache.borrow().get(&pal) {
            return Some(ready.clone());
        }
        if cfg!(target_arch = "wasm32") {
            return self.load(pal).ok();
        }
        if self.may_start(pal) {
            let (src, name) = (self.src.clone(), self.name.clone());
            let thread = Builder::new().name("char-preview".into());
            if let Ok(job) = thread.spawn(move || build(&src, pal, &name)) {
                self.jobs.borrow_mut().load.insert(pal, job);
            }
        }
        None
    }

    fn may_start(&self, pal: i32) -> bool {
        if self.errs.borrow().contains_key(&pal) {
            return false;
        }
        let (started, running) = {
            let jobs = self.jobs.borrow();
            (
                jobs.load.contains_key(&pal) || jobs.preview.contains_key(&pal),
                jobs.load.len() + jobs.preview.len(),
            )
        };
        if started {
            self.reap();
        }
        !started && running < MAX_STREAMS
    }

    fn keep_preview(
        &self,
        pal: i32,
        built: Result<CharDef, String>,
    ) -> Result<Arc<CharDef>, String> {
        let preview = match &self.src {
            Src::Native(_) => built,
            Src::Mugen { .. } => self.tuned(built),
        };
        let preview = Arc::new(preview.inspect_err(|error| self.fail(pal, error))?);
        self.adopt_portrait(&preview);
        let bytes = super::trim::art_bytes(&preview);
        self.preview
            .borrow_mut()
            .insert(pal, (preview.clone(), bytes));
        self.touch();
        Ok(preview)
    }

    pub(super) fn reap_previews(&self) {
        let done: Vec<(i32, (u64, JoinHandle<Result<CharDef, String>>))> = {
            let mut jobs = self.jobs.borrow_mut();
            let ready: Vec<i32> = jobs
                .preview
                .iter()
                .filter(|(_, (_, job))| job.is_finished())
                .map(|(pal, _)| *pal)
                .collect();
            ready
                .into_iter()
                .filter_map(|pal| jobs.preview.remove(&pal).map(|job| (pal, job)))
                .collect()
        };
        for (pal, (revision, job)) in done {
            let built = job
                .join()
                .unwrap_or_else(|_| Err("loader thread panicked".into()));
            if !self.sprite_pack_changed_since(revision) && self.peek(pal).is_none() {
                let _ = self.keep_preview(pal, built);
            }
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "preview_stream_tests.rs"]
mod tests;

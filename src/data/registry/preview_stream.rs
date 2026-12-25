use super::{build, CharEntry, Src, MAX_STREAMS};
use std::sync::Arc;
use ume_engine::chardef::CharDef;

impl CharEntry {
    pub fn stream_preview(&self, pal: i32) {
        if cfg!(target_arch = "wasm32") {
            let _ = self.load_preview(pal);
            return;
        }
        if self.peek(pal).is_some() || self.errs.borrow().contains_key(&pal) {
            return;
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
        } else if running < MAX_STREAMS {
            self.spawn_preview(pal);
        }
    }

    fn spawn_preview(&self, pal: i32) {
        let thread = std::thread::Builder::new().name("char-preview".into());
        match self.src.clone() {
            Src::Native(character) => {
                let revision = ume_native::sprite_pack_revision(&character.id);
                if let Ok(job) =
                    thread.spawn(move || ume_native::compile_native_preview(&character, pal))
                {
                    self.jobs.borrow_mut().preview.insert(pal, (revision, job));
                }
            }
            src @ Src::Mugen { .. } => {
                let name = self.name.clone();
                if let Ok(job) = thread.spawn(move || build(&src, pal, &name)) {
                    self.jobs.borrow_mut().load.insert(pal, job);
                }
            }
        }
    }

    pub(super) fn reap_previews(&self) {
        let done: Vec<(i32, (u64, std::thread::JoinHandle<CharDef>))> = {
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
            match job.join() {
                Ok(_) if self.sprite_pack_changed_since(revision) || self.peek(pal).is_some() => {}
                Ok(preview) => {
                    self.preview.borrow_mut().insert(pal, Arc::new(preview));
                    self.touch();
                }
                Err(_) => {
                    self.errs
                        .borrow_mut()
                        .insert(pal, "loader thread panicked".into());
                }
            }
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "preview_stream_tests.rs"]
mod tests;

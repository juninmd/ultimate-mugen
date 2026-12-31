use super::*;
use std::time::Duration;

const SLICE: Duration = Duration::from_millis(12);

impl Market {
    pub(super) fn register(&mut self, tag: &str, kind: Kind, files: Contents) {
        if kind == Kind::Music {
            if let Some(bytes) = first_audio(&files) {
                self.tracks
                    .insert(tag.to_string(), Arc::new((bytes, MusicLoop::default())));
            }
        } else {
            self.to_register.push_back((tag.to_string(), kind, files));
        }
        self.registered.insert(tag.to_string());
    }

    pub(super) fn unregister(&mut self, tag: String) {
        self.to_register.retain(|(waiting, ..)| *waiting != tag);
        self.to_remove.push(tag);
    }

    pub fn has_registry_work(&self) -> bool {
        !self.to_register.is_empty() || !self.to_remove.is_empty()
    }

    pub fn installed_progress(&self) -> (usize, usize) {
        let total = self
            .state
            .installed
            .iter()
            .filter(|item| item.active)
            .count();
        (
            total.saturating_sub(self.requested.len() + self.to_register.len()),
            total,
        )
    }

    pub fn apply_to(&mut self, reg: &mut Registry) -> bool {
        self.apply_for(reg, SLICE)
    }

    pub fn apply_for(&mut self, reg: &mut Registry, slice: Duration) -> bool {
        let clock = ume_shell::Clock::now();
        let mut changed = false;
        for tag in self.to_remove.drain(..) {
            let (c, s) = reg.remove_tag(&tag);
            changed |= c + s > 0;
        }
        while let Some((tag, kind, files)) = self.to_register.pop_front() {
            let installed_at = self
                .state
                .installed
                .iter()
                .find(|item| item.tag() == tag)
                .map_or(0, |item| item.installed_at);
            let vfs = vfs_of(kind, files);
            let banks = digests::sprite_banks(&vfs);
            self.digests.trust(&tag, installed_at, &banks);
            let (c, s, _) = reg.add_vfs_lazy(vfs, &tag);
            self.digests.learn(&tag, installed_at, &banks);
            changed |= !c.is_empty() || !s.is_empty();
            if clock.elapsed() >= slice {
                break;
            }
        }
        if changed {
            reg.sort_mugen();
        }
        changed
    }
}

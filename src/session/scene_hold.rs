use super::Session;
use crate::audio::Audio;
use crate::controls::{nav, Controls};

impl Session {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn online(&self) -> bool {
        self.net.is_some()
    }

    #[cfg(any(target_os = "android", target_os = "ios"))]
    fn online(&self) -> bool {
        false
    }

    pub(super) fn scenes_allowed(&self) -> bool {
        crate::tweaks::current().technique_scenes && !self.online()
    }

    pub(super) fn held_by_scene(&mut self, c: &Controls, audio: &mut Audio) -> bool {
        if !self.vfx.scenes.playing() {
            return false;
        }
        for key in std::mem::take(&mut self.vfx.sfx) {
            audio.sfx(key);
        }
        if c.pressed(nav::OK | nav::BACK) {
            self.vfx.scenes.skip();
        }
        self.vfx.scenes.playing()
    }
}

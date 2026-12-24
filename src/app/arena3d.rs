#[cfg(feature = "model3d")]
mod assets;
#[cfg(feature = "model3d")]
mod calls;
#[cfg(feature = "model3d")]
mod fight;
#[cfg(feature = "model3d")]
mod hud;
#[cfg(feature = "model3d")]
mod keys;
#[cfg(feature = "model3d")]
mod overlay;
#[cfg(feature = "model3d")]
mod setup;
#[cfg(feature = "model3d")]
mod state;

#[cfg(feature = "model3d")]
pub use state::Arena3d;

#[cfg(not(feature = "model3d"))]
mod missing;
#[cfg(not(feature = "model3d"))]
pub use missing::Arena3d;

pub(crate) const SLOT: usize = 16;

impl super::App {
    pub(crate) fn arena3d_live(&self) -> bool {
        matches!(self.screen, super::Screen::Arena3d) && self.arena3d.fighting()
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn pad_kind(&self) -> i32 {
        match self.screen {
            super::Screen::Fight => 1,
            super::Screen::Arena3d if self.arena3d.fighting() => 2,
            _ => 0,
        }
    }
}

#[cfg(feature = "model3d")]
mod actor;
#[cfg(feature = "model3d")]
mod assets;
#[cfg(feature = "model3d")]
mod stage;
#[cfg(feature = "model3d")]
mod view;

#[cfg(feature = "model3d")]
pub use {
    assets::{load, Load},
    stage::{Shown, Stage},
    view::View,
};

#[cfg(not(feature = "model3d"))]
mod missing;
#[cfg(not(feature = "model3d"))]
pub use missing::{load, Load, Stage, View};

//! Original procedural stages + MUGEN stage adapter.
//!
//! Every built-in stage is a stack of parallax layers rasterized once with tiny-skia plus procedural noise passes (`texgen`):
//! sky/cloud noise, brick, wood grain, stone, sand, water... Layers flagged `dynamic` are empty placeholders that only carry a
//! parallax transform: the animated parts (flags, foliage, crowd, lava, neon flicker...) are drawn per frame by `stagefx`.
use crate::audio::MusicLoop;
use crate::texgen::{blobs, grain, hash, haze, n1, shade_v};
use std::sync::Arc;
use ume_engine::chardef::ImageData;
use ume_engine::matchs::StageInfo;
use ume_engine::raster::*;
use ume_formats::stage::MugenStage;

pub mod ambience;
pub mod interactive;
mod story_strip;
#[cfg(target_arch = "wasm32")]
mod web_decode;
#[cfg(target_arch = "wasm32")]
mod web_loop;
#[cfg(target_arch = "wasm32")]
mod web_preview;
pub use story_strip::*;
#[cfg(feature = "model3d")]
mod airport;
mod bamboo;
mod catalog;
mod dojo;
pub mod finale;
pub(crate) mod floor_scroll;
pub mod frontiers;
mod illustrations;
#[cfg(test)]
mod inventory_tests;
mod layer;
pub(crate) mod looping;
pub mod meta;
mod mugen;
mod neon;
mod paint;
mod plains;
mod preview;
mod props;
pub(crate) mod scenery;
mod spirit;
pub(crate) mod story_loop;
pub mod streets;
mod types;
mod volcano;
mod wonders;
use bamboo::bamboo;
pub use catalog::*;
use dojo::dojo;
pub use illustrations::*;
use layer::*;
pub use mugen::*;
use neon::neon;
use paint::*;
use plains::plains;
pub use preview::*;
pub use props::*;
use spirit::spirit;
pub use types::*;
use volcano::volcano;

#[cfg(test)]
mod illustration_tests;
#[cfg(test)]
mod tests;

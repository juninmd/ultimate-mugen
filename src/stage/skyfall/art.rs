#[cfg(not(target_arch = "wasm32"))]
use crate::boss_arena::art::decode;
use crate::gfx::Texture2D;

#[derive(Clone, Copy)]
pub(crate) enum Piece {
    Sky,
    Ruins,
    Debris,
    Pylon,
    Stump,
    Lance,
    Floor,
    FloorEdge,
}

const PIECES: [Piece; 8] = [
    Piece::Sky,
    Piece::Ruins,
    Piece::Debris,
    Piece::Pylon,
    Piece::Stump,
    Piece::Lance,
    Piece::Floor,
    Piece::FloorEdge,
];

pub(crate) fn prefetch() {
    for piece in PIECES {
        get(piece);
    }
}

#[cfg(not(target_arch = "wasm32"))]
thread_local! {
    static ART: [Option<Texture2D>; 8] = {
        use ume_content::art;
        [art::SKYFALL_SKY, art::SKYFALL_RUINS, art::SKYFALL_DEBRIS, art::SKYFALL_PYLON, art::SKYFALL_STUMP, art::SKYFALL_LANCE, art::SKYFALL_FLOOR, art::SKYFALL_FLOOR_EDGE].map(decode)
    };
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    ART.with(|art| art[piece as usize].clone())
}

#[cfg(target_arch = "wasm32")]
const FILES: [&str; 8] = [
    "skyfall/sky.png",
    "skyfall/ruins.png",
    "skyfall/debris.png",
    "skyfall/pylon.png",
    "skyfall/stump.png",
    "skyfall/lance.png",
    "skyfall/floor.png",
    "skyfall/floor_edge.png",
];

#[cfg(target_arch = "wasm32")]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    crate::screen_art::fetch::get(
        "assets/stages/",
        FILES[piece as usize],
        crate::boss_arena::art::decode,
    )
}

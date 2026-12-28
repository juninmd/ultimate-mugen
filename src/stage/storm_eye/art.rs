#[cfg(not(target_arch = "wasm32"))]
use crate::boss_arena::art::decode;
use crate::gfx::Texture2D;

#[derive(Clone, Copy)]
pub(crate) enum Piece {
    Sky,
    Gates,
    Wreck,
    Rod,
    Floor,
    FloorEdge,
}

const PIECES: [Piece; 6] = [
    Piece::Sky,
    Piece::Gates,
    Piece::Wreck,
    Piece::Rod,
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
    static ART: [Option<Texture2D>; 6] = {
        use ume_content::art;
        [art::STORM_SKY, art::STORM_GATES, art::STORM_WRECK, art::STORM_ROD, art::STORM_FLOOR, art::STORM_FLOOR_EDGE].map(decode)
    };
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    ART.with(|art| art[piece as usize].clone())
}

#[cfg(target_arch = "wasm32")]
const FILES: [&str; 6] = [
    "storm/sky.png",
    "storm/gates.png",
    "storm/wreck.png",
    "storm/rod.png",
    "storm/floor.png",
    "storm/floor_edge.png",
];

#[cfg(target_arch = "wasm32")]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    crate::screen_art::fetch::get(
        "assets/stages/",
        FILES[piece as usize],
        crate::boss_arena::art::decode,
    )
}

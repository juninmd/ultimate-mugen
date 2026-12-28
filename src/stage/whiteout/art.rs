#[cfg(not(target_arch = "wasm32"))]
use crate::boss_arena::art::decode;
use crate::gfx::Texture2D;

#[derive(Clone, Copy)]
pub(crate) enum Piece {
    Sky,
    Rampart,
    Brazier,
    BrazierIced,
    Icicle,
    Floor,
    FloorEdge,
}

const PIECES: [Piece; 7] = [
    Piece::Sky,
    Piece::Rampart,
    Piece::Brazier,
    Piece::BrazierIced,
    Piece::Icicle,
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
    static ART: [Option<Texture2D>; 7] = {
        use ume_content::art;
        [art::WHITEOUT_SKY, art::WHITEOUT_RAMPART, art::WHITEOUT_BRAZIER, art::WHITEOUT_BRAZIER_ICED, art::WHITEOUT_ICICLE, art::WHITEOUT_FLOOR, art::WHITEOUT_FLOOR_EDGE].map(decode)
    };
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    ART.with(|art| art[piece as usize].clone())
}

#[cfg(target_arch = "wasm32")]
const FILES: [&str; 7] = [
    "whiteout/sky.png",
    "whiteout/rampart.png",
    "whiteout/brazier.png",
    "whiteout/brazier_iced.png",
    "whiteout/icicle.png",
    "whiteout/floor.png",
    "whiteout/floor_edge.png",
];

#[cfg(target_arch = "wasm32")]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    crate::screen_art::fetch::get(
        "assets/stages/",
        FILES[piece as usize],
        crate::boss_arena::art::decode,
    )
}

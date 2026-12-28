#[cfg(not(target_arch = "wasm32"))]
use crate::boss_arena::art::decode;
use crate::gfx::Texture2D;

#[derive(Clone, Copy)]
pub(crate) enum Piece {
    Sky,
    Garden,
    Lantern,
    LanternOut,
    Floor,
    FloorEdge,
}

const PIECES: [Piece; 6] = [
    Piece::Sky,
    Piece::Garden,
    Piece::Lantern,
    Piece::LanternOut,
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
        [art::MIRAGE_SKY, art::MIRAGE_GARDEN, art::MIRAGE_LANTERN, art::MIRAGE_LANTERN_OUT, art::MIRAGE_FLOOR, art::MIRAGE_FLOOR_EDGE].map(decode)
    };
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    ART.with(|art| art[piece as usize].clone())
}

#[cfg(target_arch = "wasm32")]
const FILES: [&str; 6] = [
    "mirage/sky.png",
    "mirage/garden.png",
    "mirage/lantern.png",
    "mirage/lantern_out.png",
    "mirage/floor.png",
    "mirage/floor_edge.png",
];

#[cfg(target_arch = "wasm32")]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    crate::screen_art::fetch::get(
        "assets/stages/",
        FILES[piece as usize],
        crate::boss_arena::art::decode,
    )
}

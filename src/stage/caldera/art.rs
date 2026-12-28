#[cfg(not(target_arch = "wasm32"))]
use crate::boss_arena::art::decode;
use crate::gfx::Texture2D;

#[derive(Clone, Copy)]
pub(crate) enum Piece {
    Sky,
    Spires,
    Shackles,
    Vent,
    Floor,
    FloorEdge,
}

const PIECES: [Piece; 6] = [
    Piece::Sky,
    Piece::Spires,
    Piece::Shackles,
    Piece::Vent,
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
        [art::CALDERA_SKY, art::CALDERA_SPIRES, art::CALDERA_SHACKLES, art::CALDERA_VENT, art::CALDERA_FLOOR, art::CALDERA_FLOOR_EDGE].map(decode)
    };
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    ART.with(|art| art[piece as usize].clone())
}

#[cfg(target_arch = "wasm32")]
const FILES: [&str; 6] = [
    "caldera/sky.png",
    "caldera/spires.png",
    "caldera/shackles.png",
    "caldera/vent.png",
    "caldera/floor.png",
    "caldera/floor_edge.png",
];

#[cfg(target_arch = "wasm32")]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    crate::screen_art::fetch::get(
        "assets/stages/",
        FILES[piece as usize],
        crate::boss_arena::art::decode,
    )
}

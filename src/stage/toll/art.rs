#[cfg(not(target_arch = "wasm32"))]
use crate::boss_arena::art::decode;
use crate::gfx::Texture2D;

#[derive(Clone, Copy)]
pub(crate) enum Piece {
    Sky,
    Field,
    Bell,
    Floor,
    FloorEdge,
}

const PIECES: [Piece; 5] = [
    Piece::Sky,
    Piece::Field,
    Piece::Bell,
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
    static ART: [Option<Texture2D>; 5] = {
        use ume_content::art;
        [art::TOLL_SKY, art::TOLL_FIELD, art::TOLL_BELL, art::TOLL_FLOOR, art::TOLL_FLOOR_EDGE].map(decode)
    };
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    ART.with(|art| art[piece as usize].clone())
}

#[cfg(target_arch = "wasm32")]
const FILES: [&str; 5] = [
    "toll/sky.png",
    "toll/field.png",
    "toll/bell.png",
    "toll/floor.png",
    "toll/floor_edge.png",
];

#[cfg(target_arch = "wasm32")]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    crate::screen_art::fetch::get(
        "assets/stages/",
        FILES[piece as usize],
        crate::boss_arena::art::decode,
    )
}

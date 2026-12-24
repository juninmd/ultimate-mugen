#[cfg(not(target_arch = "wasm32"))]
use crate::boss_arena::art::decode;
use crate::gfx::Texture2D;

#[derive(Clone, Copy)]
pub(crate) enum Piece {
    Sky,
    Orbs,
    Stands,
    Pillar,
    Rubble,
    Floor,
    FloorEdge,
    Slab,
    Rocks,
}

const PIECES: [Piece; 9] = [
    Piece::Sky,
    Piece::Orbs,
    Piece::Stands,
    Piece::Pillar,
    Piece::Rubble,
    Piece::Floor,
    Piece::FloorEdge,
    Piece::Slab,
    Piece::Rocks,
];

pub(crate) fn prefetch() {
    for piece in PIECES {
        get(piece);
    }
}

#[cfg(not(target_arch = "wasm32"))]
thread_local! {
    static ART: [Option<Texture2D>; 9] = {
        use ume_content::art;
        [art::VOID_SKY, art::VOID_ORBS, art::VOID_STANDS, art::VOID_PILLAR, art::VOID_RUBBLE, art::VOID_FLOOR, art::VOID_FLOOR_EDGE, art::VOID_SLAB, art::VOID_ROCKS].map(decode)
    };
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    ART.with(|art| art[piece as usize].clone())
}

#[cfg(target_arch = "wasm32")]
const FILES: [&str; 9] = [
    "void/sky.png",
    "void/orbs.png",
    "void/stands.png",
    "void/pillar.png",
    "void/rubble.png",
    "void/floor.png",
    "void/floor_edge.png",
    "void/slab.png",
    "void/rocks.png",
];

#[cfg(target_arch = "wasm32")]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    crate::screen_art::fetch::get(
        "assets/stages/",
        FILES[piece as usize],
        crate::boss_arena::art::decode,
    )
}

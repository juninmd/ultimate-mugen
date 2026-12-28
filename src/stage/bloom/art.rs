#[cfg(not(target_arch = "wasm32"))]
use crate::boss_arena::art::decode;
use crate::gfx::Texture2D;

#[derive(Clone, Copy)]
pub(crate) enum Piece {
    Sky,
    Grove,
    Tree,
    TreeBare,
    Floor,
    FloorEdge,
}

const PIECES: [Piece; 6] = [
    Piece::Sky,
    Piece::Grove,
    Piece::Tree,
    Piece::TreeBare,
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
        [art::BLOOM_SKY, art::BLOOM_GROVE, art::BLOOM_TREE, art::BLOOM_TREE_BARE, art::BLOOM_FLOOR, art::BLOOM_FLOOR_EDGE].map(decode)
    };
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    ART.with(|art| art[piece as usize].clone())
}

#[cfg(target_arch = "wasm32")]
const FILES: [&str; 6] = [
    "bloom/sky.png",
    "bloom/grove.png",
    "bloom/tree.png",
    "bloom/tree_bare.png",
    "bloom/floor.png",
    "bloom/floor_edge.png",
];

#[cfg(target_arch = "wasm32")]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    crate::screen_art::fetch::get(
        "assets/stages/",
        FILES[piece as usize],
        crate::boss_arena::art::decode,
    )
}

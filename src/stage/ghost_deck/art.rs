#[cfg(not(target_arch = "wasm32"))]
use crate::boss_arena::art::decode;
use crate::gfx::Texture2D;

#[derive(Clone, Copy)]
pub(crate) enum Piece {
    Sky,
    Arms,
    Rigging,
    Cannon,
    Tentacle,
    Boom,
    Floor,
    FloorEdge,
}

const PIECES: [Piece; 8] = [
    Piece::Sky,
    Piece::Arms,
    Piece::Rigging,
    Piece::Cannon,
    Piece::Tentacle,
    Piece::Boom,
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
        [art::GHOST_DECK_SKY, art::GHOST_DECK_ARMS, art::GHOST_DECK_RIGGING, art::GHOST_DECK_CANNON, art::GHOST_DECK_TENTACLE, art::GHOST_DECK_BOOM, art::GHOST_DECK_FLOOR, art::GHOST_DECK_FLOOR_EDGE].map(decode)
    };
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    ART.with(|art| art[piece as usize].clone())
}

#[cfg(target_arch = "wasm32")]
const FILES: [&str; 8] = [
    "ghost_deck/sky.png",
    "ghost_deck/arms.png",
    "ghost_deck/rigging.png",
    "ghost_deck/cannon.png",
    "ghost_deck/tentacle.png",
    "ghost_deck/boom.png",
    "ghost_deck/floor.png",
    "ghost_deck/floor_edge.png",
];

#[cfg(target_arch = "wasm32")]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    crate::screen_art::fetch::get(
        "assets/stages/",
        FILES[piece as usize],
        crate::boss_arena::art::decode,
    )
}

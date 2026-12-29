#[cfg(not(target_arch = "wasm32"))]
use crate::boss_arena::art::decode;
use crate::gfx::Texture2D;

#[derive(Clone, Copy)]
pub(crate) enum Piece {
    Sky,
    Arcade,
    Chandelier,
    Wreck,
    Winch,
    Floor,
    FloorEdge,
}

const PIECES: [Piece; 7] = [
    Piece::Sky,
    Piece::Arcade,
    Piece::Chandelier,
    Piece::Wreck,
    Piece::Winch,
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
        [art::COURT_SKY, art::COURT_ARCADE, art::COURT_CHANDELIER, art::COURT_WRECK, art::COURT_WINCH, art::COURT_FLOOR, art::COURT_FLOOR_EDGE].map(decode)
    };
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    ART.with(|art| art[piece as usize].clone())
}

#[cfg(target_arch = "wasm32")]
const FILES: [&str; 7] = [
    "court/sky.png",
    "court/arcade.png",
    "court/chandelier.png",
    "court/wreck.png",
    "court/winch.png",
    "court/floor.png",
    "court/floor_edge.png",
];

#[cfg(target_arch = "wasm32")]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    crate::screen_art::fetch::get(
        "assets/stages/",
        FILES[piece as usize],
        crate::boss_arena::art::decode,
    )
}

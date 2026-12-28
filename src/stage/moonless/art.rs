#[cfg(not(target_arch = "wasm32"))]
use crate::boss_arena::art::decode;
use crate::gfx::Texture2D;

#[derive(Clone, Copy)]
pub(crate) enum Piece {
    Sky,
    Grove,
    Mirror,
    MirrorDull,
    Floor,
    FloorEdge,
}

const PIECES: [Piece; 6] = [
    Piece::Sky,
    Piece::Grove,
    Piece::Mirror,
    Piece::MirrorDull,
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
        [art::MOONLESS_SKY, art::MOONLESS_GROVE, art::MOONLESS_MIRROR, art::MOONLESS_MIRROR_DULL, art::MOONLESS_FLOOR, art::MOONLESS_FLOOR_EDGE].map(decode)
    };
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    ART.with(|art| art[piece as usize].clone())
}

#[cfg(target_arch = "wasm32")]
const FILES: [&str; 6] = [
    "moonless/sky.png",
    "moonless/grove.png",
    "moonless/mirror.png",
    "moonless/mirror_dull.png",
    "moonless/floor.png",
    "moonless/floor_edge.png",
];

#[cfg(target_arch = "wasm32")]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    crate::screen_art::fetch::get(
        "assets/stages/",
        FILES[piece as usize],
        crate::boss_arena::art::decode,
    )
}

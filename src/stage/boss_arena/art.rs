use crate::gfx::{FilterMode, Texture2D};

#[derive(Clone, Copy)]
pub(crate) enum Piece {
    Sky,
    Colossi,
    Ruins,
    Floor,
    FloorEdge,
    Slab,
    Chain,
}

const PIECES: [Piece; 7] = [
    Piece::Sky,
    Piece::Colossi,
    Piece::Ruins,
    Piece::Floor,
    Piece::FloorEdge,
    Piece::Slab,
    Piece::Chain,
];

pub(crate) fn prefetch() {
    for piece in PIECES {
        get(piece);
    }
}

pub(crate) fn decode(data: &[u8]) -> Option<Texture2D> {
    let image = ume_formats::png::decode_png(data).ok()?;
    let rgba = image.rgba?;
    let texture = Texture2D::from_rgba_shared(
        image.width as u16,
        image.height as u16,
        std::sync::Arc::new(rgba),
    );
    texture.set_filter(FilterMode::Linear);
    Some(texture)
}

#[cfg(not(target_arch = "wasm32"))]
thread_local! {
    static ART: [Option<Texture2D>; 7] = {
        use ume_content::art;
        [art::ECLIPSE_SKY, art::ECLIPSE_COLOSSI, art::ECLIPSE_RUINS, art::ECLIPSE_FLOOR, art::ECLIPSE_FLOOR_EDGE, art::ECLIPSE_SLAB, art::ECLIPSE_CHAIN].map(decode)
    };
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    ART.with(|art| art[piece as usize].clone())
}

#[cfg(target_arch = "wasm32")]
const FILES: [&str; 7] = [
    "eclipse/sky.png",
    "eclipse/colossi.png",
    "eclipse/ruins.png",
    "eclipse/floor.png",
    "eclipse/floor_edge.png",
    "eclipse/slab.png",
    "eclipse/chain.png",
];

#[cfg(target_arch = "wasm32")]
pub(crate) fn get(piece: Piece) -> Option<Texture2D> {
    crate::screen_art::fetch::get("assets/stages/", FILES[piece as usize], decode)
}

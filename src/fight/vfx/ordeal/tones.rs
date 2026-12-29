use ume_engine::matchs::{PerilKind, Rite};

pub(super) const WIND: [f32; 3] = [0.56, 1.0, 0.92];
const RAY: [f32; 3] = [1.0, 0.86, 0.36];
const BOLT: [f32; 3] = [0.74, 0.80, 1.0];
const LAVA: [f32; 3] = [1.0, 0.46, 0.12];
const TIDE: [f32; 3] = [1.0, 0.30, 0.10];
pub(super) const EMBER: [f32; 3] = [1.0, 0.72, 0.28];
const GHOST: [f32; 3] = [0.30, 1.0, 0.76];
const SURF: [f32; 3] = [0.34, 0.86, 0.90];
const TIMBER: [f32; 3] = [1.0, 0.80, 0.46];
const SKIN: [f32; 3] = [0.86, 0.36, 0.72];
pub(super) const STONE: [f32; 3] = [0.8, 0.66, 0.62];
pub(super) const CROWN: [f32; 3] = [1.0, 0.74, 0.28];
pub(super) const STAR: [f32; 3] = [1.0, 0.22, 0.34];
const STEEL: [f32; 3] = [0.80, 0.84, 1.0];
pub(super) const ICE: [f32; 3] = [0.50, 0.88, 1.0];
pub(super) const FROST: [f32; 3] = [0.90, 0.98, 1.0];
const GLACIER: [f32; 3] = [0.24, 0.50, 1.0];
pub(super) const MOON: [f32; 3] = [0.84, 0.88, 1.0];
pub(super) const VIOLET: [f32; 3] = [0.56, 0.34, 1.0];
pub(super) const BLOOD: [f32; 3] = [1.0, 0.20, 0.30];
pub(super) const ROSE: [f32; 3] = [1.0, 0.42, 0.62];
pub(super) const BLUSH: [f32; 3] = [1.0, 0.84, 0.88];
pub(super) const AQUA: [f32; 3] = [0.42, 0.94, 0.96];
pub(super) const LAMP: [f32; 3] = [1.0, 0.68, 0.34];
pub(super) const GOLD: [f32; 3] = [1.0, 0.80, 0.40];
pub(super) const RUST: [f32; 3] = [1.0, 0.42, 0.18];
pub(super) const SAKURA: [f32; 3] = [1.0, 0.56, 0.78];
pub(super) const PEARL: [f32; 3] = [1.0, 0.90, 0.95];
pub(super) const INDIGO: [f32; 3] = [0.46, 0.52, 1.0];

pub(super) fn color(rite: Rite, kind: PerilKind) -> [f32; 3] {
    match (rite, kind) {
        (Rite::Tempest, PerilKind::Ray) => RAY,
        (Rite::Tempest, PerilKind::Blade) => WIND,
        (Rite::Tempest, PerilKind::Bolt) => BOLT,
        (Rite::Caldera, PerilKind::Ray) => TIDE,
        (Rite::Caldera, PerilKind::Blade) => EMBER,
        (Rite::Caldera, PerilKind::Bolt) => LAVA,
        (Rite::Deck, PerilKind::Ray) => SURF,
        (Rite::Deck, PerilKind::Blade) => TIMBER,
        (Rite::Deck, PerilKind::Bolt) => SKIN,
        (Rite::Throne, PerilKind::Ray) => CROWN,
        (Rite::Throne, PerilKind::Blade) => STEEL,
        (Rite::Throne, PerilKind::Bolt) => STAR,
        (Rite::Whiteout, PerilKind::Ray) => ICE,
        (Rite::Whiteout, PerilKind::Blade) => FROST,
        (Rite::Whiteout, PerilKind::Bolt) => GLACIER,
        (Rite::Moonless, PerilKind::Ray) => VIOLET,
        (Rite::Moonless, PerilKind::Blade) => BLOOD,
        (Rite::Moonless, PerilKind::Bolt) => VIOLET,
        (Rite::Mirage, PerilKind::Ray) => AQUA,
        (Rite::Mirage, PerilKind::Blade) => BLUSH,
        (Rite::Mirage, PerilKind::Bolt) => ROSE,
        (Rite::Toll, PerilKind::Ray) => RUST,
        (Rite::Toll, PerilKind::Blade) => GOLD,
        (Rite::Toll, PerilKind::Bolt) => FROST,
        (Rite::Court, _) => BLOOD,
        (Rite::Bloom, PerilKind::Ray) => INDIGO,
        (Rite::Bloom, PerilKind::Blade) => SAKURA,
        (Rite::Bloom, PerilKind::Bolt) => PEARL,
    }
}

pub(super) fn aura(rite: Rite) -> [f32; 3] {
    match rite {
        Rite::Tempest => WIND,
        Rite::Caldera => LAVA,
        Rite::Deck => GHOST,
        Rite::Throne => STAR,
        Rite::Whiteout => GLACIER,
        Rite::Moonless => VIOLET,
        Rite::Mirage => ROSE,
        Rite::Toll => GOLD,
        Rite::Bloom => SAKURA,
        Rite::Court => BLOOD,
    }
}

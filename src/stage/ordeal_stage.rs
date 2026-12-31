use crate::render::Gfx;
use crate::session::Session;
use crate::{
    bloom, caldera, court, ghost_deck, mirage, moonless, skyfall, storm_eye, toll, whiteout,
};
use ume_engine::matchs::{Match, Rite};

pub(crate) fn prefetch(rite: Rite) {
    match rite {
        Rite::Tempest => storm_eye::art::prefetch(),
        Rite::Caldera => caldera::art::prefetch(),
        Rite::Deck => ghost_deck::art::prefetch(),
        Rite::Throne => skyfall::art::prefetch(),
        Rite::Whiteout => whiteout::art::prefetch(),
        Rite::Moonless => moonless::art::prefetch(),
        Rite::Mirage => mirage::art::prefetch(),
        Rite::Toll => toll::art::prefetch(),
        Rite::Bloom => bloom::art::prefetch(),
        Rite::Court => court::art::prefetch(),
    }
}

pub(crate) fn take_over(sess: &mut Session, rite: Rite) {
    match rite {
        Rite::Tempest => storm_eye::take_over(sess),
        Rite::Caldera => caldera::take_over(sess),
        Rite::Deck => ghost_deck::take_over(sess),
        Rite::Throne => skyfall::take_over(sess),
        Rite::Whiteout => whiteout::take_over(sess),
        Rite::Moonless => moonless::take_over(sess),
        Rite::Mirage => mirage::take_over(sess),
        Rite::Toll => toll::take_over(sess),
        Rite::Bloom => bloom::take_over(sess),
        Rite::Court => court::take_over(sess),
    }
    sess.m.objects = Default::default();
}

pub(crate) fn draw(g: &mut Gfx, m: &Match, rite: Rite, shx: f32, shy: f32) {
    match rite {
        Rite::Tempest => storm_eye::draw(g, m, shx, shy),
        Rite::Caldera => caldera::draw(g, m, shx, shy),
        Rite::Deck => ghost_deck::draw(g, m, shx, shy),
        Rite::Throne => skyfall::draw(g, m, shx, shy),
        Rite::Whiteout => whiteout::draw(g, m, shx, shy),
        Rite::Moonless => moonless::draw(g, m, shx, shy),
        Rite::Mirage => mirage::draw(g, m, shx, shy),
        Rite::Toll => toll::draw(g, m, shx, shy),
        Rite::Bloom => bloom::draw(g, m, shx, shy),
        Rite::Court => court::draw(g, m, shx, shy),
    }
}

pub(crate) fn front(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    match m.ordeal.as_ref().map(|ordeal| ordeal.rite) {
        Some(Rite::Tempest) => storm_eye::front(g, m, shx, shy),
        Some(Rite::Caldera) => caldera::front(g, m, shx, shy),
        Some(Rite::Deck) => ghost_deck::front(g, m, shx, shy),
        Some(Rite::Throne) => skyfall::front(g, m, shx, shy),
        Some(Rite::Whiteout) => whiteout::front(g, m, shx, shy),
        Some(Rite::Moonless) => moonless::front(g, m, shx, shy),
        Some(Rite::Mirage) => mirage::front(g, m, shx, shy),
        Some(Rite::Toll) => toll::front(g, m, shx, shy),
        Some(Rite::Bloom) => bloom::front(g, m, shx, shy),
        Some(Rite::Court) => court::front(g, m, shx, shy),
        None => {}
    }
}

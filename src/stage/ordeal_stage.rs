use crate::render::Gfx;
use crate::session::Session;
use crate::{caldera, storm_eye};
use ume_engine::matchs::{Match, Rite};

pub(crate) fn prefetch(rite: Rite) {
    match rite {
        Rite::Tempest => storm_eye::art::prefetch(),
        Rite::Caldera => caldera::art::prefetch(),
    }
}

pub(crate) fn take_over(sess: &mut Session, rite: Rite) {
    match rite {
        Rite::Tempest => storm_eye::take_over(sess),
        Rite::Caldera => caldera::take_over(sess),
    }
    sess.m.objects = Default::default();
}

pub(crate) fn draw(g: &Gfx, m: &Match, rite: Rite, shx: f32, shy: f32) {
    match rite {
        Rite::Tempest => storm_eye::draw(g, m, shx, shy),
        Rite::Caldera => caldera::draw(g, m, shx, shy),
    }
}

pub(crate) fn front(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    match m.ordeal.as_ref().map(|ordeal| ordeal.rite) {
        Some(Rite::Tempest) => storm_eye::front(g, m, shx, shy),
        Some(Rite::Caldera) => caldera::front(g, m, shx, shy),
        None => {}
    }
}

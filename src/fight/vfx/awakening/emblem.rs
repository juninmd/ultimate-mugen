use super::pen::Pen;
use super::Scene;
use ume_engine::awakening::Emblem;

mod beast;
mod celestial;
mod sigil;
mod steel;

pub(super) fn draw(pen: &mut Pen, sc: &Scene, emblem: Emblem) {
    match emblem {
        Emblem::Star => celestial::star(pen, sc),
        Emblem::Eclipse => celestial::eclipse(pen, sc),
        Emblem::Moon => celestial::moon(pen, sc),
        Emblem::Snowflake => celestial::snowflake(pen, sc),
        Emblem::Cyclone => celestial::cyclone(pen, sc),
        Emblem::Wolf => beast::wolf(pen, sc),
        Emblem::Oni => beast::oni(pen, sc),
        Emblem::Dragon => beast::dragon(pen, sc),
        Emblem::Ape => beast::ape(pen, sc),
        Emblem::KiBlaze => beast::ki_blaze(pen, sc),
        Emblem::ThousandBlades => steel::thousand_blades(pen, sc),
        Emblem::IceBlades => steel::ice_blades(pen, sc),
        Emblem::Crescents => steel::crescents(pen, sc),
        Emblem::Pinwheel => steel::pinwheel(pen, sc),
        Emblem::Crown => steel::crown(pen, sc),
        Emblem::Ropes => sigil::ropes(pen, sc),
        Emblem::Seal => sigil::seal(pen, sc),
        Emblem::Helm => sigil::helm(pen, sc),
        Emblem::Lotus => sigil::lotus(pen, sc),
        Emblem::Reactor => sigil::reactor(pen, sc),
        Emblem::Hourglass => sigil::hourglass(pen, sc),
    }
}

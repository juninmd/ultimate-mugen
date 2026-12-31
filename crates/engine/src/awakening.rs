use crate::fighter::Fighter;
use serde::{Deserialize, Serialize};

mod gift;

pub use gift::Gift;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Aura {
    Fire,
    Ice,
    Lightning,
    Water,
    Earth,
    Wind,
    Shadow,
    Light,
}

impl Aura {
    pub const ALL: [Aura; 8] = [
        Aura::Fire,
        Aura::Ice,
        Aura::Lightning,
        Aura::Water,
        Aura::Earth,
        Aura::Wind,
        Aura::Shadow,
        Aura::Light,
    ];
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Emblem {
    Star,
    Ropes,
    ThousandBlades,
    Wolf,
    Oni,
    Seal,
    Crescents,
    Pinwheel,
    Cyclone,
    IceBlades,
    Dragon,
    Helm,
    Eclipse,
    Moon,
    Lotus,
    Snowflake,
    Crown,
    Reactor,
    Hourglass,
    Ape,
    KiBlaze,
}

impl Emblem {
    pub const ALL: [Emblem; 21] = [
        Emblem::Star,
        Emblem::Ropes,
        Emblem::ThousandBlades,
        Emblem::Wolf,
        Emblem::Oni,
        Emblem::Seal,
        Emblem::Crescents,
        Emblem::Pinwheel,
        Emblem::Cyclone,
        Emblem::IceBlades,
        Emblem::Dragon,
        Emblem::Helm,
        Emblem::Eclipse,
        Emblem::Moon,
        Emblem::Lotus,
        Emblem::Snowflake,
        Emblem::Crown,
        Emblem::Reactor,
        Emblem::Hourglass,
        Emblem::Ape,
        Emblem::KiBlaze,
    ];
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AwakeningLook {
    pub aura: Aura,
    pub emblem: Option<Emblem>,
    pub color: [u8; 3],
    pub accent: [u8; 3],
}

impl Fighter {
    pub fn awakening_look(&self) -> Option<AwakeningLook> {
        self.awakening_look_as(self.form)
    }

    pub fn awakening_look_as(&self, form: u8) -> Option<AwakeningLook> {
        let own = self.base_def.awakening;
        let entered = (form as usize).checked_sub(1);
        entered
            .and_then(|index| self.base_def.forms.get(index))
            .and_then(|form| form.look)
            .or(own)
    }

    pub fn awakening_gift(&self) -> Gift {
        match self.awakening_look() {
            Some(look) if self.form > 0 && self.alive => Gift::of(look.aura, self.form),
            _ => Gift::NONE,
        }
    }

    pub(crate) fn tick_awakening_gift(&mut self) {
        let gift = self.awakening_gift();
        if gift.power > 0.0 {
            self.power = (self.power + gift.power).min(self.power_max);
        }
        if gift.life > 0.0 && self.move_type != 'H' {
            self.life = (self.life + gift.life).min(self.life_max.max(self.life));
        }
    }

    pub(crate) fn drain_with_gift(&mut self, damage: f32) {
        let drained = damage * self.awakening_gift().drain;
        if drained > 0.0 {
            self.life = (self.life + drained).min(self.life_max.max(self.life));
        }
    }
}

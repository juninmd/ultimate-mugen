use super::Aura;

const MAX_LEVEL: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gift {
    pub attack: f32,
    pub defence: f32,
    pub speed: f32,
    pub exposure: f32,
    pub power: f32,
    pub life: f32,
    pub drain: f32,
}

impl Gift {
    pub const NONE: Gift = Gift {
        attack: 1.0,
        defence: 1.0,
        speed: 1.0,
        exposure: 1.0,
        power: 0.0,
        life: 0.0,
        drain: 0.0,
    };

    pub fn of(aura: Aura, form: u8) -> Gift {
        let level = f32::from(form.min(MAX_LEVEL));
        match aura {
            Aura::Fire => Gift {
                attack: 1.0 + 0.05 * level,
                ..Self::NONE
            },
            Aura::Ice => Gift {
                defence: 1.0 + 0.06 * level,
                ..Self::NONE
            },
            Aura::Lightning => Gift {
                power: 0.5 * level,
                ..Self::NONE
            },
            Aura::Water => Gift {
                life: 0.05 * level,
                ..Self::NONE
            },
            Aura::Earth => Gift {
                exposure: 0.5,
                ..Self::NONE
            },
            Aura::Wind => Gift {
                speed: 1.0 + 0.05 * level,
                ..Self::NONE
            },
            Aura::Shadow => Gift {
                drain: 0.04 * level,
                ..Self::NONE
            },
            Aura::Light => Gift {
                attack: 1.0 + 0.03 * level,
                defence: 1.0 + 0.03 * level,
                ..Self::NONE
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_element_gives_a_different_gift() {
        let gifts: Vec<Gift> = Aura::ALL.iter().map(|aura| Gift::of(*aura, 1)).collect();
        for (i, gift) in gifts.iter().enumerate() {
            assert_ne!(*gift, Gift::NONE, "{:?} gives nothing", Aura::ALL[i]);
            assert!(
                gifts[..i].iter().all(|other| other != gift),
                "{:?} repeats another element",
                Aura::ALL[i]
            );
        }
    }

    #[test]
    fn a_gift_stops_growing_at_the_third_form() {
        for aura in Aura::ALL {
            assert_eq!(Gift::of(aura, 3), Gift::of(aura, 200));
        }
    }
}

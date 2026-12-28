use super::super::deck::Dice;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Trouble {
    Vendor,
    Bikers,
    Chase,
    Dog,
    Cat,
    Monkey,
    Birds,
    Cattle,
    Boar,
    Rats,
    Drone,
    Rain,
    Heat,
    Wind,
    Quake,
}

pub const TROUBLES: [Trouble; 15] = [
    Trouble::Vendor,
    Trouble::Bikers,
    Trouble::Chase,
    Trouble::Dog,
    Trouble::Cat,
    Trouble::Monkey,
    Trouble::Birds,
    Trouble::Cattle,
    Trouble::Boar,
    Trouble::Rats,
    Trouble::Drone,
    Trouble::Rain,
    Trouble::Heat,
    Trouble::Wind,
    Trouble::Quake,
];

impl Trouble {
    pub fn key(self) -> &'static str {
        match self {
            Trouble::Vendor => "vendor",
            Trouble::Bikers => "bikers",
            Trouble::Chase => "chase",
            Trouble::Dog => "dog",
            Trouble::Cat => "cat",
            Trouble::Monkey => "monkey",
            Trouble::Birds => "birds",
            Trouble::Cattle => "cattle",
            Trouble::Boar => "boar",
            Trouble::Rats => "rats",
            Trouble::Drone => "drone",
            Trouble::Rain => "rain",
            Trouble::Heat => "heat",
            Trouble::Wind => "wind",
            Trouble::Quake => "quake",
        }
    }

    pub fn from_key(key: &str) -> Option<Trouble> {
        TROUBLES.into_iter().find(|trouble| trouble.key() == key)
    }

    pub fn is_weather(self) -> bool {
        matches!(self, Trouble::Rain | Trouble::Heat | Trouble::Wind)
    }

    pub fn crosses_the_road(self) -> bool {
        matches!(
            self,
            Trouble::Bikers | Trouble::Chase | Trouble::Cattle | Trouble::Boar
        )
    }

    pub fn suits_a_boss(self) -> bool {
        self.is_weather() || self == Trouble::Quake
    }
}

pub fn hand(seed: u32, stage: usize, wave: usize, pool: &[String]) -> Vec<Trouble> {
    let mut deck: Vec<Trouble> = pool
        .iter()
        .filter_map(|key| Trouble::from_key(key))
        .collect();
    Dice::new(seed.wrapping_add(31 + stage as u32 * 613)).shuffle(&mut deck);
    let turn = wave * 2 % deck.len().max(1);
    deck.rotate_left(turn);
    deck
}

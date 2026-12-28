#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Traffic,
    Barrage,
    Ambush,
    Blackout,
    Bomb,
    Reinforce,
    Drums,
    Captive,
    Rival,
}

pub const ALWAYS: [Kind; 7] = [
    Kind::Traffic,
    Kind::Ambush,
    Kind::Bomb,
    Kind::Blackout,
    Kind::Barrage,
    Kind::Drums,
    Kind::Reinforce,
];

pub const ALL: [Kind; 9] = [
    Kind::Traffic,
    Kind::Barrage,
    Kind::Ambush,
    Kind::Blackout,
    Kind::Bomb,
    Kind::Reinforce,
    Kind::Drums,
    Kind::Captive,
    Kind::Rival,
];

impl Kind {
    pub fn key(self) -> &'static str {
        match self {
            Kind::Traffic => "traffic",
            Kind::Barrage => "barrage",
            Kind::Ambush => "ambush",
            Kind::Blackout => "blackout",
            Kind::Bomb => "bomb",
            Kind::Reinforce => "reinforce",
            Kind::Drums => "drums",
            Kind::Captive => "captive",
            Kind::Rival => "rival",
        }
    }

    pub fn from_key(key: &str) -> Option<Kind> {
        ALL.into_iter().find(|kind| kind.key() == key)
    }

    pub fn needs_guest(self) -> bool {
        matches!(self, Kind::Captive | Kind::Rival)
    }
}

pub struct Dice(u32);

impl Dice {
    pub fn new(seed: u32) -> Dice {
        Dice(seed.wrapping_mul(0x9E37_79B9) ^ 0x5BD1_E995)
    }

    pub fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9);
        let mut z = self.0;
        z = (z ^ (z >> 16)).wrapping_mul(0x85EB_CA6B);
        z = (z ^ (z >> 13)).wrapping_mul(0xC2B2_AE35);
        z ^ (z >> 16)
    }

    pub fn unit(&mut self) -> f32 {
        (self.next() >> 8) as f32 / (1u32 << 24) as f32
    }

    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }

    pub(super) fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            items.swap(i, self.next() as usize % (i + 1));
        }
    }
}

pub fn deal(seed: u32, stage: usize, guest: bool) -> Vec<Kind> {
    let mut openings = ALWAYS;
    Dice::new(seed).shuffle(&mut openings);
    let opening = openings[stage % openings.len()];
    let mut deck: Vec<Kind> = ALWAYS.into_iter().filter(|&k| k != opening).collect();
    if guest {
        let friendly = (seed as usize).wrapping_add(stage) % 2 == 0;
        deck.push(if friendly { Kind::Captive } else { Kind::Rival });
    }
    Dice::new(seed.wrapping_add(1 + stage as u32 * 977)).shuffle(&mut deck);
    if let Some(at) = deck
        .iter()
        .position(|k| k.needs_guest())
        .filter(|&at| at >= 6)
    {
        deck.swap(at, at - 1 - seed as usize % 6);
    }
    deck.insert(0, opening);
    deck
}

pub fn fork(deck: &[Kind], wave: usize) -> [Option<Kind>; 2] {
    match wave {
        0 => [deck.first().copied(), None],
        _ => [deck.get(wave * 2 - 1).copied(), deck.get(wave * 2).copied()],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_happening_repeats_inside_a_stage_and_every_gate_offers_two_roads() {
        for seed in 0..400 {
            for stage in 0..5 {
                for guest in [false, true] {
                    let deck = deal(seed, stage, guest);
                    let mut seen: Vec<Kind> = Vec::new();
                    for wave in 0..4 {
                        let roads: Vec<Kind> = fork(&deck, wave).into_iter().flatten().collect();
                        assert_eq!(
                            roads.len(),
                            if wave == 0 { 1 } else { 2 },
                            "{seed} {stage} {wave}"
                        );
                        assert!(roads.iter().all(|k| !seen.contains(k)), "{deck:?}");
                        seen.extend(roads);
                    }
                    assert_eq!(seen.iter().any(|k| k.needs_guest()), guest, "{deck:?}");
                }
            }
        }
    }

    #[test]
    fn every_stage_of_a_campaign_opens_differently() {
        for seed in 0..400 {
            let mut openings: Vec<Kind> = (0..5).map(|stage| deal(seed, stage, true)[0]).collect();
            openings.dedup();
            assert_eq!(openings.len(), 5);
            openings.sort_by_key(|k| k.key());
            openings.dedup();
            assert_eq!(openings.len(), 5);
        }
    }

    #[test]
    fn two_campaigns_rarely_look_alike_and_the_same_seed_is_the_same_campaign() {
        let campaign = |seed| {
            (0..5)
                .map(|stage| deal(seed, stage, true))
                .collect::<Vec<_>>()
        };
        assert_eq!(campaign(7), campaign(7));
        let alike = (1..500)
            .filter(|&seed| campaign(seed)[0] == campaign(seed + 500)[0])
            .count();
        assert!(alike < 5, "{alike}");
    }

    #[test]
    fn keys_name_every_happening_once() {
        assert!(ALL.iter().all(|&k| Kind::from_key(k.key()) == Some(k)));
        assert_eq!(Kind::from_key("nothing"), None);
    }
}

mod acts;
mod neighbour;
pub(crate) mod scene;
mod sky;
mod speech;
#[cfg(all(test, fighters))]
mod tests;
mod trouble;
mod turns;
mod witness;
pub mod words;

pub use sky::{wets, Sky, Weather};
pub use speech::Say;
pub use trouble::{hand, Trouble};

use super::deck::Dice;
use speech::Speech;
use ume_engine::matchs::Match;
use ume_engine::stage_objects::PickupSpec;

const FIRST_TICKS: i32 = 200;
const FORCED_TICKS: i32 = 40;
const NEXT_TICKS: i32 = 480;
const RETRY_TICKS: i32 = 90;
const FORECAST_TICKS: i32 = 150;

pub struct Tale {
    pub title: &'static str,
    pub text: &'static str,
}

pub struct StreetLife {
    arena: &'static str,
    boss: bool,
    hosts: bool,
    deck: Vec<Trouble>,
    coming: Option<Trouble>,
    pub now: Option<Trouble>,
    pub sky: Sky,
    pub speech: Speech,
    dice: Dice,
    clock: i32,
    next: i32,
    since: i32,
    acted: bool,
    shared: bool,
    pocket: Option<PickupSpec>,
}

impl StreetLife {
    pub fn new(seed: u32, stage: usize, wave: usize, arena: &'static str, boss: bool) -> Self {
        let home = super::catalog().arena(arena);
        let pool = home.map(|a| a.life.as_slice()).unwrap_or_default();
        let mut deck = hand(seed, stage, wave, pool);
        if boss {
            deck.retain(|trouble| trouble.suits_a_boss());
        }
        let forced = forced();
        if let Some(trouble) = forced {
            deck = vec![trouble];
        }
        deck.reverse();
        StreetLife {
            arena,
            boss,
            hosts: home.is_some_and(|a| a.neighbour) && wave % 2 == 0 && !boss,
            deck,
            coming: None,
            now: None,
            sky: Sky::default(),
            speech: Speech::default(),
            dice: Dice::new(seed ^ 0x51F3 ^ ((stage as u32) << 9) ^ ((wave as u32) << 3)),
            clock: 0,
            next: if forced.is_some() {
                FORCED_TICKS
            } else {
                FIRST_TICKS
            },
            since: 0,
            acted: false,
            shared: false,
            pocket: None,
        }
    }

    pub fn only(mut self, trouble: Trouble) -> Self {
        (self.deck, self.next) = (vec![trouble], FORCED_TICKS);
        self
    }

    fn draw(&mut self, road_is_busy: bool) -> Option<Trouble> {
        let fits = |t: &Trouble| {
            !(road_is_busy && t.crosses_the_road()) && (self.sky.is_clear() || !t.is_weather())
        };
        let at = self.deck.iter().rposition(fits)?;
        Some(self.deck.remove(at))
    }

    pub fn step(
        &mut self,
        m: &mut Match,
        sounds: &mut Vec<&'static str>,
        road_is_busy: bool,
    ) -> Option<Tale> {
        if self.clock == 0 {
            self.welcome(m);
        }
        self.clock += 1;
        self.since += 1;
        self.speech.step(m);
        self.sky.step(m, sounds);
        self.witness(m, sounds);
        self.visit(m, sounds);
        self.voices(m, sounds);
        self.carry_on(m, sounds);
        if self.coming.is_none() && self.clock + FORECAST_TICKS >= self.next {
            self.coming = self.draw(road_is_busy);
            match self.coming {
                Some(trouble) => self.forecast(trouble, m),
                None => self.next += RETRY_TICKS,
            }
        }
        if self.clock < self.next {
            return None;
        }
        let trouble = self.coming.take()?;
        self.next = self.clock + NEXT_TICKS;
        (self.now, self.since, self.acted) = (Some(trouble), 0, false);
        self.begin(trouble, m, sounds);
        Some(Tale {
            title: words::label(trouble),
            text: words::tip(trouble),
        })
    }

    pub fn calm(&mut self, m: &mut Match) {
        self.now = None;
        self.speech.step(m);
        self.sky.clear_up(m);
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub fn report(&self) -> String {
        let name = self
            .now
            .map_or("null".into(), |t| format!("\"{}\"", t.key()));
        format!(
            "{{\"now\":{name},\"clock\":{},\"next\":{},\"sky\":{:.2},\"lines\":{}}}",
            self.clock,
            self.next,
            self.sky.strength,
            self.speech.lines.len()
        )
    }
}

pub fn forced() -> Option<Trouble> {
    #[cfg(target_arch = "wasm32")]
    let key = crate::query_params()
        .into_iter()
        .find(|(k, _)| k == "e2e_life")
        .map(|(_, v)| v);
    #[cfg(not(target_arch = "wasm32"))]
    let key = std::env::var("UME_LIFE").ok();
    key.and_then(|key| Trouble::from_key(&key))
}

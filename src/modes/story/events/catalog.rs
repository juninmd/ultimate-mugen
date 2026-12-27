use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

const DEFAULT_TEXT: &str = include_str!("../../../../assets/story/events.toml");
pub const FILE: &str = "story-events.toml";

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default)]
pub struct Thing {
    pub sprite: String,
    pub frames: usize,
    pub size: [f32; 2],
    pub half_width: f32,
    pub height: f32,
    pub depth: f32,
    pub speed: f32,
    pub harm: f32,
    pub spins: bool,
}

impl Default for Thing {
    fn default() -> Self {
        Thing {
            sprite: String::new(),
            frames: 1,
            size: [48.0, 48.0],
            half_width: 20.0,
            height: 44.0,
            depth: 5.0,
            speed: 6.0,
            harm: 0.1,
            spins: false,
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Arena {
    pub rolling: String,
    pub falling: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Catalog {
    pub things: BTreeMap<String, Thing>,
    pub arenas: BTreeMap<String, Arena>,
}

impl Catalog {
    pub fn parse(text: &str) -> Option<Catalog> {
        toml::from_str(text).ok()
    }

    pub fn thing(&self, index: u16) -> Option<&Thing> {
        self.things.values().nth(index as usize)
    }

    pub fn index(&self, name: &str) -> Option<u16> {
        self.things.keys().position(|k| k == name).map(|i| i as u16)
    }

    pub fn rolling(&self, arena: &str) -> Option<u16> {
        self.index(
            &self
                .arenas
                .get(arena)
                .or(self.arenas.values().next())?
                .rolling,
        )
    }

    pub fn falling(&self, arena: &str) -> Option<u16> {
        self.index(
            &self
                .arenas
                .get(arena)
                .or(self.arenas.values().next())?
                .falling,
        )
    }
}

pub fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        crate::storage::read(FILE)
            .and_then(|text| Catalog::parse(&text))
            .or_else(|| Catalog::parse(DEFAULT_TEXT))
            .unwrap_or_default()
    })
}

#[cfg(test)]
pub(super) fn bundled() -> Catalog {
    Catalog::parse(DEFAULT_TEXT).expect("events.toml parses")
}

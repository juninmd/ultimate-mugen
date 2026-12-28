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
    pub fps: f32,
    pub launch: [f32; 2],
    pub gentle: bool,
    pub quiet: bool,
    pub grit: i32,
    pub altitude: f32,
    pub drops: Vec<String>,
    pub sound: String,
    pub every: i32,
    pub smoke: bool,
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
            fps: 0.0,
            launch: [3.4, -5.6],
            gentle: false,
            quiet: false,
            grit: 0,
            altitude: 0.0,
            drops: Vec::new(),
            sound: String::new(),
            every: 0,
            smoke: false,
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Arena {
    pub rolling: String,
    pub falling: String,
    pub bird: String,
    pub vendor: String,
    pub treat: String,
    pub neighbour: bool,
    pub life: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Walker {
    pub thing: String,
    pub after: i32,
    pub lane: f32,
    pub gentle: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Parade {
    pub cast: Vec<Walker>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Catalog {
    pub things: BTreeMap<String, Thing>,
    pub arenas: BTreeMap<String, Arena>,
    pub life: BTreeMap<String, Parade>,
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

    pub fn arena(&self, arena: &str) -> Option<&Arena> {
        self.arenas.get(arena).or(self.arenas.values().next())
    }

    pub fn name(&self, index: u16) -> &str {
        self.things
            .keys()
            .nth(index as usize)
            .map_or("", String::as_str)
    }

    pub fn rolling(&self, arena: &str) -> Option<u16> {
        self.index(&self.arena(arena)?.rolling)
    }

    pub fn falling(&self, arena: &str) -> Option<u16> {
        self.index(&self.arena(arena)?.falling)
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

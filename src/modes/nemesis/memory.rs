use serde::{Deserialize, Serialize};

const UNTOUCHED: f32 = 0.75;
const BY_A_HAIR: f32 = 0.2;
const SWIFT_SECONDS: u32 = 18;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum How {
    Clock,
    Swift,
    Untouched,
    Hair,
    Fair,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Memory {
    pub hero: String,
    pub hero_id: String,
    pub place: String,
    pub how: How,
    pub seconds: u32,
}

impl How {
    pub fn told(knockout: bool, winner_life: f32, seconds: u32) -> How {
        if !knockout {
            How::Clock
        } else if winner_life <= BY_A_HAIR {
            How::Hair
        } else if seconds <= SWIFT_SECONDS {
            How::Swift
        } else if winner_life >= UNTOUCHED {
            How::Untouched
        } else {
            How::Fair
        }
    }
}

use crate::paint::{hex, Tone};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub glow: Tone,
    pub rim: Tone,
    pub outline: Tone,
    pub cloth: Tone,
    pub cloth_edge: Tone,
}

const INK: Tone = hex(0x1a1420);

fn tone(value: &serde_json::Value) -> Option<Tone> {
    let code = value.as_str()?.strip_prefix('#')?;
    u32::from_str_radix(code, 16).ok().map(hex)
}

impl Look {
    pub fn plain(glow: Tone) -> Look {
        Look {
            glow,
            rim: glow.map(|v| 0.5 + v * 0.5),
            outline: INK,
            cloth: glow.map(|v| v * 0.4),
            cloth_edge: glow,
        }
    }

    pub fn read(value: &serde_json::Value, glow: Tone) -> Look {
        let plain = Look::plain(tone(&value["glow"]).unwrap_or(glow));
        Look {
            glow: plain.glow,
            rim: tone(&value["rim"]).unwrap_or(plain.rim),
            outline: tone(&value["outline"]).unwrap_or(plain.outline),
            cloth: tone(&value["cloth"]).unwrap_or(plain.cloth),
            cloth_edge: tone(&value["clothEdge"]).unwrap_or(plain.cloth_edge),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_look_keeps_what_the_file_says_and_derives_the_rest() {
        let look = Look::read(
            &serde_json::json!({ "glow": "#ff0000", "cloth": "#00ff00", "rim": "red" }),
            [0.0; 3],
        );
        assert_eq!((look.glow, look.cloth), ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]));
        assert_eq!(look.rim, [1.0, 0.5, 0.5]);
        assert_eq!(
            Look::read(&serde_json::Value::Null, [0.2, 0.4, 0.6]).glow,
            [0.2, 0.4, 0.6]
        );
    }
}

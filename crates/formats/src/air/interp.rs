#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Interp {
    pub blend: bool,
    pub offset: bool,
    pub scale: bool,
    pub angle: bool,
}

impl Interp {
    pub const fn none() -> Self {
        Interp {
            blend: false,
            offset: false,
            scale: false,
            angle: false,
        }
    }

    pub fn merge(&mut self, other: Interp) {
        self.blend |= other.blend;
        self.offset |= other.offset;
        self.scale |= other.scale;
        self.angle |= other.angle;
    }

    pub fn any(&self) -> bool {
        self.blend || self.offset || self.scale || self.angle
    }
}

pub fn parse_interpolate(line: &str) -> Option<Interp> {
    if line.len() < 11 || !line.is_char_boundary(11) {
        return None;
    }
    let rest = line[11..].trim();
    if rest.is_empty() {
        return None;
    }
    let mut interp = Interp {
        blend: false,
        offset: false,
        scale: false,
        angle: false,
    };
    let mut numeric: Vec<f32> = Vec::new();
    let mut keywords = false;
    for tok in rest
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|t| !t.is_empty())
    {
        if let Ok(v) = tok.parse::<f32>() {
            if !v.is_finite() {
                return None;
            }
            numeric.push(v);
        } else {
            keywords = true;
            match tok.to_ascii_lowercase().as_str() {
                "blend" => interp.blend = true,
                "offset" | "offset2" => interp.offset = true,
                "scale" => interp.scale = true,
                "angle" => interp.angle = true,
                _ => return None,
            }
        }
    }
    if keywords && !numeric.is_empty() {
        return None;
    }
    if !numeric.is_empty() {
        match numeric.as_slice() {
            [b, o, s, a] => {
                interp.blend = *b != 0.0;
                interp.offset = *o != 0.0;
                interp.scale = *s != 0.0;
                interp.angle = *a != 0.0;
            }
            [b, o, o2, s, a] => {
                interp.blend = *b != 0.0;
                interp.offset = *o != 0.0 || *o2 != 0.0;
                interp.scale = *s != 0.0;
                interp.angle = *a != 0.0;
            }
            _ => return None,
        }
    }
    interp.any().then_some(interp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keywords_parse_case_insensitively() {
        let all = parse_interpolate("Interpolate Blend Offset Scale Angle").unwrap();
        assert_eq!(
            all,
            Interp {
                blend: true,
                offset: true,
                scale: true,
                angle: true
            }
        );
        assert_eq!(
            parse_interpolate("INTERPOLATE  offset ").unwrap(),
            Interp {
                blend: false,
                offset: true,
                scale: false,
                angle: false
            }
        );
        assert!(
            parse_interpolate("Interpolate Offset, Blend")
                .unwrap()
                .blend
        );
    }

    #[test]
    fn numeric_flags_parse_with_optional_offset2() {
        assert_eq!(
            parse_interpolate("Interpolate 1 1 1 0").unwrap(),
            Interp {
                blend: true,
                offset: true,
                scale: true,
                angle: false
            }
        );
        assert_eq!(
            parse_interpolate("Interpolate 0, 1, 0, 0, 1").unwrap(),
            Interp {
                blend: false,
                offset: true,
                scale: false,
                angle: true
            }
        );
        assert_eq!(
            parse_interpolate("Interpolate 1, 0, 1, 1, 1").unwrap(),
            Interp {
                blend: true,
                offset: true,
                scale: true,
                angle: true
            }
        );
    }

    #[test]
    fn malformed_lines_are_ignored() {
        assert_eq!(parse_interpolate("Interpolate"), None);
        assert_eq!(parse_interpolate("Interpolate Nope"), None);
        assert_eq!(parse_interpolate("Interpolate 1 0 1"), None);
        assert_eq!(parse_interpolate("Interpolate 0 0 0 0"), None);
        assert_eq!(parse_interpolate("Interpolate 1 offset"), None);
        assert_eq!(parse_interpolate("Interpolate Angle 1"), None);
    }
}

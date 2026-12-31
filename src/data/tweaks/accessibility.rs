pub fn upsert(text: &str, key: &str, value: &str) -> String {
    upsert_in(text, "accessibility", key, value)
}

pub fn upsert_in(text: &str, section: &str, key: &str, value: &str) -> String {
    let header = format!("[{section}]");
    let line = format!("{key} = {value}");
    let mut out: Vec<String> = Vec::new();
    let mut in_section = false;
    let mut seen_section = false;
    let mut replaced = false;
    for raw in text.lines() {
        let trimmed = raw.trim();
        if trimmed.starts_with('[') {
            if in_section && !replaced {
                out.push(line.clone());
                replaced = true;
            }
            in_section = trimmed == header;
            seen_section |= in_section;
            out.push(raw.to_string());
            continue;
        }
        if in_section && !replaced {
            if let Some((name, _)) = trimmed.split_once('=') {
                if name.trim() == key {
                    out.push(line.clone());
                    replaced = true;
                    continue;
                }
            }
        }
        out.push(raw.to_string());
    }
    if in_section && !replaced {
        out.push(line.clone());
        replaced = true;
    }
    if !seen_section {
        if !out.is_empty() && !out.last().is_some_and(|last| last.trim().is_empty()) {
            out.push(String::new());
        }
        out.push(header);
        out.push(line);
    } else if !replaced {
        out.push(line);
    }
    let mut joined = out.join("\n");
    joined.push('\n');
    joined
}

pub fn remove_keys_in(text: &str, section: &str, keys: &[&str]) -> String {
    let header = format!("[{section}]");
    let mut out: Vec<String> = Vec::new();
    let mut in_section = false;
    for raw in text.lines() {
        let trimmed = raw.trim();
        if trimmed.starts_with('[') {
            in_section = trimmed == header;
            out.push(raw.to_string());
            continue;
        }
        if in_section {
            if let Some((name, _)) = trimmed.split_once('=') {
                if keys.contains(&name.trim()) {
                    continue;
                }
            }
        }
        out.push(raw.to_string());
    }
    let mut joined = out.join("\n");
    joined.push('\n');
    joined
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tweaks::parse;

    #[test]
    fn upsert_appends_a_missing_section() {
        let text = upsert("[theme]\naccent = \"#f00\"\n", "colorblind", "true");
        let (tweaks, _, warnings) = parse(&text);
        assert!(tweaks.colorblind);
        assert!(warnings.is_empty());
        assert!(text.contains("accent = \"#f00\""));
    }

    #[test]
    fn upsert_replaces_in_place_and_preserves_other_keys() {
        let before =
            "[accessibility]\ncolorblind = false\nhud_scale = 1.1\n\n[rules]\nrounds_to_win = 3\n";
        let text = upsert(before, "colorblind", "true");
        let (tweaks, _, warnings) = parse(&text);
        assert!(tweaks.colorblind);
        assert_eq!(tweaks.hud_scale, 1.1);
        assert_eq!(tweaks.rules.rounds_to_win, Some(3));
        assert!(warnings.is_empty());
        assert_eq!(text.matches("colorblind").count(), 1);
    }

    #[test]
    fn upsert_inserts_before_the_next_section() {
        let before = "[accessibility]\nhud_opacity = 0.5\n[rules]\nrounds_to_win = 3\n";
        let text = upsert(before, "reduce_flash", "true");
        let (tweaks, _, warnings) = parse(&text);
        assert!(tweaks.reduce_flash);
        assert_eq!(tweaks.hud_opacity, 0.5);
        assert!(warnings.is_empty());
    }

    #[test]
    fn upsert_into_empty_text() {
        let text = upsert("", "hud_opacity", "0.7");
        let (tweaks, _, warnings) = parse(&text);
        assert_eq!(tweaks.hud_opacity, 0.7);
        assert!(warnings.is_empty());
    }
}

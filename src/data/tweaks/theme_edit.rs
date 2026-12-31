use super::accessibility::{remove_keys_in, upsert_in};
use super::model::Tweaks;
use super::parse::DEFAULT_TEXT;

const FILE: &str = "tweaks.toml";

const STRIPPED_SECTIONS: [(&str, &[&str]); 2] = [
    (
        "theme",
        &[
            "background",
            "glow_bottom",
            "glow_left",
            "glow_right",
            "accent",
            "title",
            "info",
            "muted",
            "text",
        ],
    ),
    ("hud", &["life", "life_low", "damage", "p1_tint", "p2_tint"]),
];

const ACCENTS: [&str; 6] = [
    "#ff4d6d", "#14b87a", "#f06a1e", "#5c7cff", "#c04dff", "#00b8d9",
];
const TITLES: [&str; 6] = [
    "#ffcc33", "#d9f26b", "#ffe08a", "#84e8ff", "#ff9ad5", "#d6f0e4",
];
const INFOS: [&str; 6] = [
    "#22e8ff", "#6be8d0", "#ffa86b", "#a8b8ff", "#ff8ad5", "#b8f28a",
];
const MUTEDS: [&str; 6] = [
    "#a49cc0", "#8fb5a6", "#c4a094", "#8a9ab5", "#b09ac4", "#9a9a9a",
];
const TEXTS: [&str; 6] = [
    "#d8d0f0", "#d6f0e4", "#f5dcd0", "#dcf2f8", "#f2e6c8", "#e4e4e4",
];
const LIVES: [&str; 6] = [
    "#f0a812", "#2fc96b", "#f28a1e", "#d8d8e0", "#40c8ff", "#ff5c8a",
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ThemeAct {
    Preset,
    Accent,
    Title,
    Info,
    Muted,
    Text,
    Life,
    Reset,
}

pub fn hex(color: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2])
}

pub fn color_of(value: &str) -> Option<[u8; 3]> {
    super::fields::color(value)
}

pub fn apply_preset(text: &str, name: &str) -> String {
    let mut out = text.to_string();
    for (section, keys) in STRIPPED_SECTIONS {
        out = remove_keys_in(&out, section, keys);
    }
    upsert_in(&out, "theme", "preset", &format!("\"{name}\""))
}

pub fn preset_name_in(text: &str) -> String {
    let root: toml::Table = text.parse().unwrap_or_default();
    root.get("theme")
        .and_then(|value| value.get("preset"))
        .and_then(|value| value.as_str())
        .filter(|name| super::presets::names().contains(name))
        .unwrap_or("default")
        .to_string()
}

pub fn current_preset() -> String {
    let text = crate::storage::read(FILE).unwrap_or_else(|| DEFAULT_TEXT.to_string());
    preset_name_in(&text)
}

fn cycle_value(palette: &[&str], current: [u8; 3], step: i32) -> String {
    let pos = palette
        .iter()
        .position(|value| color_of(value) == Some(current));
    let base: i32 = match (pos, step >= 0) {
        (Some(index), _) => index as i32,
        (None, true) => -1,
        (None, false) => 0,
    };
    let len = palette.len() as i32;
    palette[((base + step).rem_euclid(len)) as usize].to_string()
}

fn role_edit(
    act: ThemeAct,
    tweaks: &Tweaks,
    step: i32,
) -> Option<(&'static str, &'static str, String)> {
    let (section, key, palette, current) = match act {
        ThemeAct::Accent => ("theme", "accent", &ACCENTS[..], tweaks.accent),
        ThemeAct::Title => ("theme", "title", &TITLES[..], tweaks.title),
        ThemeAct::Info => ("theme", "info", &INFOS[..], tweaks.info),
        ThemeAct::Muted => ("theme", "muted", &MUTEDS[..], tweaks.muted),
        ThemeAct::Text => ("theme", "text", &TEXTS[..], tweaks.text),
        ThemeAct::Life => ("hud", "life", &LIVES[..], tweaks.life),
        _ => return None,
    };
    Some((section, key, cycle_value(palette, current, step)))
}

pub fn edit_text(text: &str, tweaks: &Tweaks, act: ThemeAct, step: i32) -> String {
    match act {
        ThemeAct::Reset => apply_preset(text, "default"),
        ThemeAct::Preset => {
            let names = super::presets::names();
            let current = preset_name_in(text);
            let at = names.iter().position(|name| *name == current).unwrap_or(0) as i32;
            let next = names[((at + step).rem_euclid(names.len() as i32)) as usize];
            apply_preset(text, next)
        }
        _ => match role_edit(act, tweaks, step) {
            Some((section, key, value)) => upsert_in(text, section, key, &format!("\"{value}\"")),
            None => text.to_string(),
        },
    }
}

pub fn adjust(act: ThemeAct, step: i32) -> bool {
    let text = crate::storage::read(FILE).unwrap_or_else(|| DEFAULT_TEXT.to_string());
    let tweaks = crate::tweaks::current();
    let next = edit_text(&text, &tweaks, act, step);
    if next == text {
        return false;
    }
    crate::storage::write(FILE, &next);
    crate::tweaks::reload_now();
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tweaks::parse;

    fn text_of(theme: &str, hud: &str, rest: &str) -> String {
        format!("[theme]\n{theme}\n\n[hud]\n{hud}\n\n{rest}")
    }

    #[test]
    fn preset_round_trip_strips_stale_colours_and_keeps_other_sections() {
        let before = text_of(
            "preset = \"mono\"\nbackground = \"#000000\"\naccent = \"#7a3cff\"\ntitle = \"#b8ff5c\"\ninfo = \"#00ff00\"\nmuted = \"#111111\"\ntext = \"#222222\"\nglow_left = \"#333333\"",
            "life = \"#5cc8ff\"\nlife_low = \"#ff5ca8\"\ndamage = \"#7a3cff\"\nbar_offset_y = 6",
            "[rules]\nrounds_to_win = 3\n\n[accessibility]\ncolorblind = true\n\n[menu]\narcade = \"Fliperama\"\n\n[music]\nfight = \"music/a.ogg\"\n",
        );
        let after = apply_preset(&before, "sunset");
        let (tweaks, labels, warnings) = parse(&after);
        assert!(warnings.is_empty(), "{warnings:?}");
        let (expected, _, _) = parse("[theme]\npreset = \"sunset\"\n");
        assert_eq!(tweaks.accent, expected.accent);
        assert_eq!(tweaks.background, expected.background);
        assert_eq!(tweaks.glow_left, expected.glow_left);
        assert_eq!(tweaks.life, expected.life);
        assert_eq!(tweaks.p1_tint, expected.p1_tint);
        assert_eq!(tweaks.bar_offset_y, 6.0);
        assert_eq!(tweaks.rules.rounds_to_win, Some(3));
        assert!(tweaks.colorblind);
        assert_eq!(
            labels,
            vec![
                ("menu.arcade".to_string(), "Fliperama".to_string()),
                ("music.fight".to_string(), "music/a.ogg".to_string()),
            ]
        );
        assert!(after.contains("music/a.ogg"));
        assert_eq!(preset_name_in(&after), "sunset");
    }

    #[test]
    fn colour_upsert_adds_a_missing_section_and_keeps_preset() {
        let before = "[rules]\nlife_percent = 150\n";
        let after = upsert_in(before, "theme", "accent", "\"#14b87a\"");
        let (tweaks, _, warnings) = parse(&after);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(tweaks.accent, [0x14, 0xb8, 0x7a]);
        assert_eq!(tweaks.rules.life_percent, Some(150));
        let after = edit_text(before, &Tweaks::default(), ThemeAct::Accent, 1);
        let (tweaks, _, warnings) = parse(&after);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(tweaks.accent, color_of("#14b87a").unwrap());
    }

    #[test]
    fn invalid_hex_is_rejected() {
        assert_eq!(color_of("#zzzzzz"), None);
        assert_eq!(color_of("#12345"), None);
        assert_eq!(color_of("#f80"), Some([255, 136, 0]));
    }

    #[test]
    fn every_palette_entry_is_a_valid_colour() {
        for palette in [
            &ACCENTS[..],
            &TITLES[..],
            &INFOS[..],
            &MUTEDS[..],
            &TEXTS[..],
            &LIVES[..],
        ] {
            for value in palette {
                assert_eq!(color_of(value).map(hex).as_deref(), Some(*value));
            }
        }
    }

    #[test]
    fn cycling_wraps_and_reset_restores_defaults() {
        let tweaks = Tweaks::default();
        let before = "[theme]\naccent = \"#ff4d6d\"\n\n[rules]\nrounds_to_win = 2\n";
        let next = edit_text(before, &tweaks, ThemeAct::Accent, 1);
        let (t, _, _) = parse(&next);
        assert_eq!(t.accent, color_of("#14b87a").unwrap());
        let prev = edit_text(&next, &t, ThemeAct::Accent, -1);
        let (t, _, _) = parse(&prev);
        assert_eq!(t.accent, color_of("#ff4d6d").unwrap());
        let reset = edit_text(&next, &t, ThemeAct::Reset, 0);
        let (t, _, warnings) = parse(&reset);
        assert!(warnings.is_empty());
        assert_eq!(t.accent, Tweaks::default().accent);
        assert_eq!(t.rules.rounds_to_win, Some(2));
    }

    #[test]
    fn preset_cycles_through_all_names() {
        let tweaks = Tweaks::default();
        let mut text = String::new();
        let mut seen = Vec::new();
        for _ in 0..4 {
            text = edit_text(&text, &tweaks, ThemeAct::Preset, 1);
            seen.push(preset_name_in(&text));
        }
        assert_eq!(seen, vec!["emerald", "sunset", "mono", "default"]);
    }
}

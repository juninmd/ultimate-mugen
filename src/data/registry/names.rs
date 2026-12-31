/// "true_z_license_free_chara" -> "True Z", "Thunder_horse_GGX" -> "Thunder Horse GGX"
pub fn pretty_name(n: &str) -> String {
    let mut s = n.replace(['_', '-'], " ");
    for junk in [
        "license free mugen chara for official",
        "license free chara",
        "license free",
        "for official",
    ] {
        if let Some(i) = s.to_ascii_lowercase().find(junk) {
            s.replace_range(i..i + junk.len(), "");
        }
    }
    let words: Vec<String> = s
        .split_whitespace()
        .map(|w| {
            if w.chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
                && w.len() > 1
            {
                w.to_string()
            } else {
                let mut c = w.chars();
                c.next()
                    .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                    .unwrap_or_default()
            }
        })
        .collect();
    if words.is_empty() {
        n.to_string()
    } else {
        words.join(" ")
    }
}

const LEADING_WORDS: [&str; 9] = [
    "the", "el", "dr.", "mr.", "mrs.", "miss", "doctor", "captain", "lord",
];

pub fn short_name(name: &str) -> &str {
    let name = name.trim();
    let end_of_word = |from: usize| {
        name[from..]
            .find(char::is_whitespace)
            .map_or(name.len(), |at| from + at)
    };
    let first = end_of_word(0);
    if !LEADING_WORDS.contains(&name[..first].to_lowercase().as_str()) {
        return &name[..first];
    }
    let gap = name[first..].len() - name[first..].trim_start().len();
    &name[..end_of_word(first + gap)]
}

#[cfg(test)]
mod tests {
    use super::short_name;

    #[test]
    fn a_short_name_never_stops_at_an_article_or_a_title() {
        assert_eq!(short_name("Kung Fu Man"), "Kung");
        assert_eq!(short_name("The Other One"), "The Other");
        assert_eq!(short_name("DR.  VOLT"), "DR.  VOLT");
        assert_eq!(short_name("Captain Some One"), "Captain Some");
        assert_eq!(short_name("The"), "The");
        assert_eq!(short_name(" Véspera "), "Véspera");
        assert_eq!(short_name(""), "");
    }
}

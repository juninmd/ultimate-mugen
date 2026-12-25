#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Rank {
    NameStart,
    WordStart,
    InName,
    Elsewhere,
}

pub(crate) fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' | 'ā' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'ē' => 'e',
            'í' | 'ì' | 'î' | 'ï' | 'ī' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'ō' => 'o',
            'ú' | 'ù' | 'û' | 'ü' | 'ū' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            '-' | '_' => ' ',
            other => other,
        })
        .collect()
}

pub(crate) fn own_id(id: &str) -> &str {
    let file = id.rsplit(['/', ':']).next().unwrap_or(id);
    file.strip_suffix(".def").unwrap_or(file)
}

pub(crate) fn rank(name: &str, query: &str) -> Rank {
    let (name, query) = (fold(name), fold(query));
    let query = query.trim();
    if name.starts_with(query) {
        Rank::NameStart
    } else if name.split_whitespace().any(|w| w.starts_with(query)) {
        Rank::WordStart
    } else if name.contains(query) {
        Rank::InName
    } else {
        Rank::Elsewhere
    }
}

pub(crate) fn matches(fields: &[&str], query: &str, also: impl Fn(&str) -> bool) -> bool {
    let fields: Vec<String> = fields.iter().map(|field| fold(field)).collect();
    fold(query)
        .split_whitespace()
        .all(|word| fields.iter().any(|field| field.contains(word)) || also(word))
}

#[cfg(test)]
mod tests {
    use super::*;

    const INSTALLED: &str = "mugen:market:someone/fighters:umf/Kfm.zip:kfm/kfm.def";

    #[test]
    fn where_a_fighter_came_from_is_not_part_of_its_name() {
        let fields = ["Kung Fu Man", own_id(INSTALLED)];
        assert!(matches(&fields, "kfm", |_| false));
        assert!(!matches(&fields, "mar", |_| false));
        assert!(!matches(&fields, "zip", |_| false));
        assert_eq!(own_id("umf:kfm"), "kfm");
        assert_eq!(own_id("kfm"), "kfm");
    }

    #[test]
    fn accents_case_and_hyphens_do_not_hide_a_fighter() {
        assert!(matches(&["Véspera"], "VESPERA", |_| false));
        assert!(matches(&["Kung-Fu Man"], "kung fu", |_| false));
        assert!(matches(&["Vespera"], "véspera", |_| false));
    }

    #[test]
    fn every_typed_word_has_to_match_something() {
        assert!(matches(&["Kung Fu Man", "Elecbyte"], "man elec", |_| false));
        assert!(!matches(&["Kung Fu Man", "Elecbyte"], "man capcom", |_| {
            false
        }));
        assert!(matches(&["Kung Fu Man"], "man fire", |w| w == "fire"));
    }

    #[test]
    fn the_name_that_starts_with_the_query_comes_first() {
        let mut names = ["Storman", "Kung Fu Man", "Manfred", "Other"];
        names.sort_by_key(|name| rank(name, "man"));
        assert_eq!(names, ["Manfred", "Kung Fu Man", "Storman", "Other"]);
    }
}

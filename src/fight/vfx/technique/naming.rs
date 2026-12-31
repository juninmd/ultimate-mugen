#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ascent {
    Golden,
    Sparking,
    Unbound,
    Primal,
    Divine,
    Azure,
    Instinct,
    Ego,
    Branded,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Technique {
    Clones,
    Wave,
    Void,
    SpiritSphere,
    FingerShot,
    Drill,
    Sacrifice,
    Ascend(Ascent),
}

const MOVES: [(Technique, &[&str]); 7] = [
    (
        Technique::Clones,
        &[
            "kagebunshin",
            "kagebushin",
            "shadowclonejutsu",
            "multishadowclone",
            "clonesdasombra",
            "clonesdelassombras",
        ],
    ),
    (
        Technique::SpiritSphere,
        &["genkidama", "genkidamma", "spiritbomb", "spiritball"],
    ),
    (Technique::Drill, &["makankos", "specialbeamcannon"]),
    (Technique::Wave, &["kamehame", "kamehamaha"]),
    (
        Technique::Void,
        &[
            "infinitevoid",
            "unlimitedvoid",
            "muryokusho",
            "muryokusyo",
            "expansaoinfinita",
            "vazioinfinito",
            "vacioinfinito",
            "expansiondedominio",
            "expansaodedominio",
            "domainexpansion",
            "ryoikitenkai",
        ],
    ),
    (
        Technique::FingerShot,
        &["reigun", "leigun", "spiritgun", "reigan"],
    ),
    (
        Technique::Sacrifice,
        &[
            "finalexplosion",
            "explosaofinal",
            "explosionfinal",
            "selfdestruct",
            "autodestru",
            "sacrific",
            "lastflame",
        ],
    ),
];
const OTHER_DOMAINS: [&str; 7] = [
    "shrine",
    "malevolent",
    "chimera",
    "shadowgarden",
    "coffin",
    "perfection",
    "fukuma",
];
const SAIYAN: [&str; 3] = ["supersaiyan", "supersaiyajin", "supersayajin"];

fn plain(name: &str) -> String {
    let fold = |c: char| match c {
        'á' | 'à' | 'ã' | 'â' => 'a',
        'é' | 'ê' => 'e',
        'í' => 'i',
        'ó' | 'ō' | 'õ' | 'ô' => 'o',
        'ú' | 'ū' => 'u',
        'ç' => 'c',
        other => other,
    };
    name.chars()
        .flat_map(char::to_lowercase)
        .map(fold)
        .filter(char::is_ascii_alphanumeric)
        .collect()
}

pub(super) fn technique_called(name: &str) -> Option<Technique> {
    let name = plain(name);
    let (technique, _) = MOVES
        .iter()
        .find(|(_, words)| words.iter().any(|word| name.contains(word)))?;
    let another =
        *technique == Technique::Void && OTHER_DOMAINS.iter().any(|word| name.contains(word));
    (!another).then_some(*technique)
}

pub(super) fn crimson(name: &str) -> bool {
    plain(name).contains("x10")
}

fn saiyan_rank(name: &str) -> Option<Ascent> {
    let long = SAIYAN
        .iter()
        .find_map(|word| name.split_once(word))
        .map(|(_, rest)| rest);
    let rest = long
        .or_else(|| name.strip_prefix("ssj"))
        .or_else(|| name.strip_prefix("ss"))?;
    match rest {
        "" | "1" => Some(Ascent::Golden),
        "2" => Some(Ascent::Sparking),
        "3" => Some(Ascent::Unbound),
        "4" => Some(Ascent::Primal),
        _ if rest.starts_with("god") && !rest.contains("blue") => Some(Ascent::Divine),
        _ if rest.contains("blue") => Some(Ascent::Azure),
        _ => None,
    }
}

pub(super) fn ascent_called(form: &str) -> Option<Ascent> {
    let name = plain(form);
    if ["ultrainstinct", "instintosuperior", "migattenogokui"]
        .iter()
        .any(|word| name.contains(word))
    {
        return Some(Ascent::Instinct);
    }
    if ["ultraego", "egosuperior"]
        .iter()
        .any(|word| name.contains(word))
    {
        return Some(Ascent::Ego);
    }
    if name.starts_with("majin") {
        return Some(Ascent::Branded);
    }
    saiyan_rank(&name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_move_is_known_by_any_of_the_names_its_authors_use() {
        for (name, technique) in [
            ("Multi Shadow Clone Jutsu", Technique::Clones),
            ("Kage Bunshin no Jutsu", Technique::Clones),
            ("Kamehameha x10", Technique::Wave),
            ("super_kamehameha", Technique::Wave),
            ("Domain Expansion: Infinite Void", Technique::Void),
            ("Expansão Infinita", Technique::Void),
            ("Genki-Dama", Technique::SpiritSphere),
            ("Rei Gun", Technique::FingerShot),
            ("Makankōsappō", Technique::Drill),
            ("Special Beam Cannon Zero", Technique::Drill),
            ("Final Explosion", Technique::Sacrifice),
        ] {
            assert_eq!(technique_called(name), Some(technique), "{name}");
        }
    }

    #[test]
    fn a_move_of_another_kind_gets_no_scene() {
        for name in [
            "Shadow Clone Dash",
            "Explosive Wave",
            "Spirit Lance",
            "Domain Expansion: Malevolent Shrine",
            "Reiatsu Burst",
            "",
        ] {
            assert_eq!(technique_called(name), None, "{name}");
        }
    }

    #[test]
    fn every_step_of_the_ladder_has_its_own_ascent() {
        for (form, ascent) in [
            ("Super Saiyan", Ascent::Golden),
            ("SSJ2", Ascent::Sparking),
            ("Super Saiyajin 3", Ascent::Unbound),
            ("Super Saiyan 4", Ascent::Primal),
            ("Super Saiyan God", Ascent::Divine),
            ("Super Saiyan Blue", Ascent::Azure),
            ("SSGSS Blue", Ascent::Azure),
            ("True Ultra Instinct", Ascent::Instinct),
            ("Ego Superior", Ascent::Ego),
            ("Majin Pride", Ascent::Branded),
        ] {
            assert_eq!(ascent_called(form), Some(ascent), "{form}");
        }
        for form in [
            "Super Saiyan Rage",
            "Super Saiyan 5",
            "Limit Breaker",
            "Full Moon",
            "",
        ] {
            assert_eq!(ascent_called(form), None, "{form}");
        }
    }

    #[test]
    fn only_the_tenfold_wave_burns_red() {
        assert!(crimson("Kamehameha x10") && !crimson("Kamehameha"));
    }
}

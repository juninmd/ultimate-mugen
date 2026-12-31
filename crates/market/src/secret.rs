use serde::{Deserialize, Serialize};

const MIN_LEN: usize = 20;
const MAX_LEN: usize = 255;
const PREFIXES: [&str; 6] = ["github_pat_", "ghp_", "gho_", "ghu_", "ghs_", "ghr_"];

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Secret(String);

impl Secret {
    pub fn parse(input: &str) -> Option<Secret> {
        let t = input.trim();
        let plausible = (MIN_LEN..=MAX_LEN).contains(&t.len())
            && t.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
        plausible.then(|| Secret(t.to_string()))
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(hidden)")
    }
}

pub fn holds_token(text: &str) -> bool {
    PREFIXES.iter().any(|p| text.contains(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOKEN: &str = "github_pat_sample_only";

    #[test]
    fn accepts_github_tokens_with_stray_spaces_and_refuses_anything_else() {
        assert_eq!(
            Secret::parse(&format!("  {TOKEN}\n")).unwrap().expose(),
            TOKEN
        );
        assert!(Secret::parse(&"a1".repeat(20)).is_some());
        for bad in [
            "",
            "short",
            "https://github.com/owner/name",
            "some words with spaces between them",
            "aaaaaaaaaaaaaaaa\r\nX-Evil: 1aaaaaa",
        ] {
            assert!(Secret::parse(bad).is_none(), "{bad}");
        }
        assert!(Secret::parse(&"a".repeat(MAX_LEN + 1)).is_none());
    }

    #[test]
    fn debug_output_never_shows_the_token() {
        assert_eq!(
            format!("{:?}", Secret::parse(TOKEN)),
            "Some(Secret(hidden))"
        );
    }

    #[test]
    fn a_token_typed_in_the_wrong_field_is_recognized() {
        assert!(holds_token(TOKEN) && holds_token("https://ghp_abc@github.com/a/b"));
        assert!(!holds_token("owner/fighters"));
    }
}

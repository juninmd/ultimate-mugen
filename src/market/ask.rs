#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    Repo,
    RepoToken(String),
    GeneralToken,
}

impl Ask {
    pub fn is_token(&self) -> bool {
        *self != Ask::Repo
    }

    pub fn code(&self) -> String {
        match self {
            Ask::Repo => "repo".into(),
            Ask::GeneralToken => "general".into(),
            Ask::RepoToken(key) => format!("token {key}"),
        }
    }

    pub fn from_code(code: &str) -> Option<Ask> {
        match code {
            "repo" => Some(Ask::Repo),
            "general" => Some(Ask::GeneralToken),
            _ => code
                .strip_prefix("token ")
                .map(|key| Ask::RepoToken(key.to_string())),
        }
    }
}

pub fn new_token_url(owner: Option<&str>) -> String {
    let base = "https://github.com/settings/personal-access-tokens/new?name=Ultimate+MUGEN";
    match owner {
        Some(owner) => format!("{base}&target_name={owner}&contents=read"),
        None => base.to_string(),
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
extern "C" {
    fn ume_market_ask(form: &str);
}

#[cfg(target_arch = "wasm32")]
pub fn show_form(form: &serde_json::Value) {
    ume_market_ask(&form.to_string());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_form_code_comes_back_as_the_same_question() {
        for ask in [
            Ask::Repo,
            Ask::GeneralToken,
            Ask::RepoToken("own/fighters@dev:mugen/chars".into()),
        ] {
            assert_eq!(Ask::from_code(&ask.code()), Some(ask));
        }
        assert_eq!(Ask::from_code("other"), None);
    }

    #[test]
    fn the_new_token_page_asks_for_reading_contents_only() {
        assert_eq!(new_token_url(Some("own")), "https://github.com/settings/personal-access-tokens/new?name=Ultimate+MUGEN&target_name=own&contents=read");
        assert!(!new_token_url(None).contains("contents"));
    }
}

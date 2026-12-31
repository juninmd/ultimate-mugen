use super::*;
use crate::i18n::tr3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Open,
    Token,
    Refused,
}

pub struct Refusal {
    pub message: String,
    pub access: bool,
    pub missing: bool,
}

impl Refusal {
    pub fn of(e: &MarketError, has_token: bool) -> Refusal {
        let access = matches!(
            e,
            MarketError::NotFound | MarketError::Forbidden | MarketError::BadToken
        );
        Refusal {
            message: describe(e, has_token),
            access,
            missing: *e == MarketError::NotFound,
        }
    }
}

fn from_environment() -> Option<Secret> {
    #[cfg(target_arch = "wasm32")]
    return None;
    #[cfg(not(target_arch = "wasm32"))]
    ["UME_GITHUB_TOKEN", "GITHUB_TOKEN"]
        .iter()
        .find_map(|k| std::env::var(k).ok())
        .and_then(|t| Secret::parse(&t))
}

impl Market {
    pub(super) fn load_tokens(&mut self) {
        self.tokens = Tokens::load(self.persist.as_ref());
        if let Some(old) = self.state.token.take() {
            if self.tokens.general().is_none() {
                self.tokens.set_general(Some(old));
            }
            if self.tokens.save(self.persist.as_ref()).is_ok() {
                self.save_state();
            }
        }
    }

    pub fn has_general_token(&self) -> bool {
        self.tokens.general().is_some() || from_environment().is_some()
    }

    pub(super) fn listing_token(&self, repo: &RepoRef) -> Option<Secret> {
        self.tokens
            .of(repo)
            .or(self.tokens.general())
            .cloned()
            .or_else(from_environment)
    }

    pub(super) fn source(&self, repo_key: &str) -> Option<Source> {
        self.state
            .repo(repo_key)
            .map(|r| self.tokens.source(&r.repo))
    }

    pub fn access(&self, repo_key: &str) -> Access {
        if self.refused.contains(repo_key) {
            return Access::Refused;
        }
        match self.source(repo_key) {
            Some(Source { token: Some(_), .. }) => Access::Token,
            _ => Access::Open,
        }
    }

    pub fn has_token(&self, repo_key: &str) -> bool {
        self.source(repo_key).is_some_and(|s| s.token.is_some())
    }

    pub fn take_wanted_token(&mut self) -> Option<String> {
        self.wants_token.take()
    }

    pub(super) fn listing_refused(&mut self, repo_key: &str, refusal: Refusal) {
        self.notice = refusal.message;
        self.notice_error = true;
        if !refusal.access {
            return;
        }
        self.refused.insert(repo_key.to_string());
        let never_listed = self.state.repo(repo_key).is_some_and(|r| r.listed_at == 0);
        if refusal.missing && never_listed && !self.has_token(repo_key) {
            self.wants_token = Some(repo_key.to_string());
        }
    }

    pub fn set_repo_token(&mut self, repo_key: &str, input: Option<&str>) {
        let Some(repo) = self.state.repo(repo_key).map(|r| r.repo.clone()) else {
            return;
        };
        let Some(token) = self.accepted(input) else {
            return;
        };
        self.tokens.set(&repo, token);
        self.keep_tokens(input.is_some());
        self.refused.remove(repo_key);
        if let Some(r) = self.state.repo_mut(repo_key) {
            r.etag = None;
        }
        self.refresh(repo_key);
    }

    pub fn set_general_token(&mut self, input: Option<&str>) {
        if let Some(token) = self.accepted(input) {
            self.tokens.set_general(token);
            self.keep_tokens(input.is_some());
        }
    }

    pub(super) fn forget_token(&mut self, repo_key: &str, repo: &RepoRef) {
        self.refused.remove(repo_key);
        let shared = self.state.repos.iter().any(|r| {
            r.repo.owner.eq_ignore_ascii_case(&repo.owner)
                && r.repo.name.eq_ignore_ascii_case(&repo.name)
        });
        if !shared && self.tokens.of(repo).is_some() {
            self.tokens.set(repo, None);
            let _ = self.tokens.save(self.persist.as_ref());
        }
    }

    fn accepted(&mut self, input: Option<&str>) -> Option<Option<Secret>> {
        let parsed = input.map(Secret::parse);
        if parsed == Some(None) {
            self.notice = tr3(
                "Isto não parece um token do GitHub. Nada foi salvo.",
                "This does not look like a GitHub token. Nothing was saved.",
                "Esto no parece un token de GitHub. No se guardó nada.",
            )
            .into();
            self.notice_error = true;
            return None;
        }
        Some(parsed.flatten())
    }

    fn keep_tokens(&mut self, saved: bool) {
        self.notice_error = self.tokens.save(self.persist.as_ref()).is_err();
        self.notice = match (self.notice_error, saved) {
            (true, _) => tr3(
                "Não foi possível salvar o token neste aparelho.",
                "Could not save the token on this device.",
                "No se pudo guardar el token en este dispositivo.",
            ),
            (false, true) => tr3(
                "Token salvo neste aparelho.",
                "Token saved on this device.",
                "Token guardado en este dispositivo.",
            ),
            (false, false) => tr3(
                "Token removido deste aparelho.",
                "Token removed from this device.",
                "Token quitado de este dispositivo.",
            ),
        }
        .into();
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use ume_market::tokens::TOKENS_KEY;
    use ume_market::MemPersist;

    const TOKEN: &str = "github_pat_sample_only";
    const SAMPLE: &str = "own/fighters";

    fn market(persist: &Arc<MemPersist>) -> Market {
        let mut m = Market::with_persist(persist.clone());
        m.finish_hydration();
        m
    }

    fn with_repo(persist: &Arc<MemPersist>) -> Market {
        let mut m = market(persist);
        m.state.add_repo(RepoRef::parse("own/fighters").unwrap());
        m.listing.insert("own/fighters".into());
        m
    }

    fn refused(m: &mut Market, e: MarketError, has_token: bool) {
        m.handle(Event::Listed {
            repo_key: SAMPLE.into(),
            result: Err(Refusal::of(&e, has_token)),
        });
    }

    #[test]
    fn a_new_private_repository_asks_for_its_token_once() {
        let mut m = with_repo(&Arc::new(MemPersist::new()));
        refused(&mut m, MarketError::NotFound, false);
        assert_eq!(m.access("own/fighters"), Access::Refused);
        assert_eq!(m.take_wanted_token().as_deref(), Some("own/fighters"));
        assert_eq!(m.take_wanted_token(), None);
        m.listing.insert("own/fighters".into());
        refused(&mut m, MarketError::Network("offline".into()), false);
        assert_eq!(m.take_wanted_token(), None);
    }

    #[test]
    fn the_token_is_kept_apart_from_the_state_and_survives_a_restart() {
        let persist = Arc::new(MemPersist::new());
        let mut m = with_repo(&persist);
        m.set_repo_token("own/fighters", Some(TOKEN));
        m.save_state();
        assert_eq!(m.access("own/fighters"), Access::Token);
        assert!(!String::from_utf8(persist.read(STATE_KEY).unwrap())
            .unwrap()
            .contains(TOKEN));
        let mut again = market(&persist);
        assert_eq!(
            again
                .source("own/fighters")
                .unwrap()
                .token
                .unwrap()
                .expose(),
            TOKEN
        );
        again.listing.insert("own/fighters".into());
        again.set_repo_token("own/fighters", None);
        assert!(persist.read(TOKENS_KEY).is_none());
        assert_eq!(again.access("own/fighters"), Access::Open);
    }

    #[test]
    fn a_token_is_used_for_its_own_repository_only() {
        let mut m = with_repo(&Arc::new(MemPersist::new()));
        m.state.add_repo(RepoRef::parse("other/pack").unwrap());
        m.set_repo_token("own/fighters", Some(TOKEN));
        assert!(m.source("other/pack").unwrap().token.is_none());
        assert_ne!(
            m.listing_token(&RepoRef::parse("other/pack").unwrap())
                .map(|t| t.expose().to_string())
                .as_deref(),
            Some(TOKEN)
        );
        m.set_general_token(Some("general_sample_for_tests"));
        assert!(m.source("other/pack").unwrap().token.is_none());
        assert_eq!(
            m.listing_token(&RepoRef::parse("own/fighters").unwrap())
                .unwrap()
                .expose(),
            TOKEN
        );
    }

    #[test]
    fn removing_the_repository_forgets_its_token() {
        let persist = Arc::new(MemPersist::new());
        let mut m = with_repo(&persist);
        m.state
            .add_repo(RepoRef::parse("own/fighters/tree/dev").unwrap());
        m.set_repo_token("own/fighters", Some(TOKEN));
        m.remove_repo("own/fighters");
        assert!(m.has_token("own/fighters@dev"));
        m.remove_repo("own/fighters@dev");
        assert!(persist.read(TOKENS_KEY).is_none());
    }

    #[test]
    fn text_that_is_not_a_token_is_never_saved_or_repeated() {
        let persist = Arc::new(MemPersist::new());
        let mut m = with_repo(&persist);
        m.set_repo_token("own/fighters", Some("my password"));
        assert!(m.notice_error && !m.notice.contains("password"));
        assert!(persist.read(TOKENS_KEY).is_none());
    }

    #[test]
    fn a_token_saved_by_an_older_version_moves_out_of_the_state_file() {
        let persist = Arc::new(MemPersist::new());
        persist
            .write(
                STATE_KEY,
                format!(r#"{{"version":1,"repos":[],"installed":[],"token":"{TOKEN}"}}"#)
                    .as_bytes(),
            )
            .unwrap();
        let m = market(&persist);
        assert!(m.has_general_token());
        assert!(!String::from_utf8(persist.read(STATE_KEY).unwrap())
            .unwrap()
            .contains(TOKEN));
        assert!(String::from_utf8(persist.read(TOKENS_KEY).unwrap())
            .unwrap()
            .contains(TOKEN));
    }

    #[test]
    fn each_refusal_says_what_to_fix() {
        let say = |e: MarketError, has: bool| describe(&e, has);
        let all = [
            say(MarketError::NotFound, false),
            say(MarketError::NotFound, true),
            say(MarketError::BadToken, true),
            say(MarketError::Forbidden, true),
            say(MarketError::Forbidden, false),
        ];
        for (i, a) in all.iter().enumerate() {
            assert!(a.chars().count() <= 110, "{a}");
            assert!(all.iter().skip(i + 1).all(|b| a != b));
        }
    }
}

use crate::persist::Persist;
use crate::repo::RepoRef;
use crate::secret::Secret;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const TOKENS_KEY: &str = "tokens.json";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tokens {
    general: Option<Secret>,
    repos: BTreeMap<String, Secret>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub repo: RepoRef,
    pub token: Option<Secret>,
}

fn slot(repo: &RepoRef) -> String {
    format!("{}/{}", repo.owner, repo.name).to_ascii_lowercase()
}

impl Tokens {
    pub fn load(persist: &dyn Persist) -> Tokens {
        persist
            .read(TOKENS_KEY)
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, persist: &dyn Persist) -> Result<(), String> {
        if *self == Tokens::default() {
            persist.delete(TOKENS_KEY);
            return Ok(());
        }
        persist.write_private(
            TOKENS_KEY,
            &serde_json::to_vec(self).map_err(|e| e.to_string())?,
        )
    }

    pub fn general(&self) -> Option<&Secret> {
        self.general.as_ref()
    }

    pub fn set_general(&mut self, token: Option<Secret>) {
        self.general = token;
    }

    pub fn of(&self, repo: &RepoRef) -> Option<&Secret> {
        self.repos.get(&slot(repo))
    }

    pub fn set(&mut self, repo: &RepoRef, token: Option<Secret>) {
        match token {
            Some(t) => self.repos.insert(slot(repo), t),
            None => self.repos.remove(&slot(repo)),
        };
    }

    pub fn source(&self, repo: &RepoRef) -> Source {
        Source {
            repo: repo.clone(),
            token: self.of(repo).cloned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persist::MemPersist;

    fn secret(c: &str) -> Secret {
        Secret::parse(&c.repeat(40)).unwrap()
    }

    #[test]
    fn each_repository_keeps_its_own_token_on_every_branch() {
        let mut t = Tokens::default();
        let (a, b) = (
            RepoRef::parse("Own/Fighters").unwrap(),
            RepoRef::parse("own/other").unwrap(),
        );
        t.set(&a, Some(secret("a")));
        assert_eq!(
            t.of(&RepoRef::parse("own/fighters/tree/dev").unwrap()),
            Some(&secret("a"))
        );
        assert_eq!((t.of(&b), t.general()), (None, None));
        assert_eq!(t.source(&b).token, None);
        t.set(&a, None);
        assert_eq!(t, Tokens::default());
    }

    #[test]
    fn saved_tokens_come_back_and_removing_the_last_one_deletes_the_file() {
        let p = MemPersist::new();
        let repo = RepoRef::parse("own/fighters").unwrap();
        let mut t = Tokens::default();
        t.set(&repo, Some(secret("a")));
        t.set_general(Some(secret("b")));
        t.save(&p).unwrap();
        assert_eq!(Tokens::load(&p), t);
        t.set(&repo, None);
        t.set_general(None);
        t.save(&p).unwrap();
        assert!(p.keys().is_empty());
        p.write(TOKENS_KEY, b"garbage").unwrap();
        assert_eq!(Tokens::load(&p), Tokens::default());
    }
}

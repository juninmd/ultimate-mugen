use crate::repo::RepoRef;
use crate::safety::{host_of, percent_encode_path, MAX_FILE_BYTES, MAX_TREE_BODY_BYTES};
use crate::secret::Secret;
use crate::tokens::Source;

const API_HOST: &str = "api.github.com";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub url: String,
    pub etag: Option<String>,
    pub raw: bool,
    pub token: Option<Secret>,
    pub max_bytes: u64,
    pub range: Option<(u64, u64)>,
}

impl Request {
    pub fn headers_for(&self, url: &str) -> Vec<(&'static str, String)> {
        if host_of(url) != Some(API_HOST) {
            return self
                .range
                .map(|(a, b)| ("Range", format!("bytes={a}-{b}")))
                .into_iter()
                .collect();
        }
        let accept = if self.raw {
            "application/vnd.github.raw+json"
        } else {
            "application/vnd.github+json"
        };
        let mut out = vec![("Accept", accept.to_string())];
        out.extend(self.etag.iter().map(|e| ("If-None-Match", e.clone())));
        out.extend(
            self.token
                .iter()
                .map(|t| ("Authorization", format!("Bearer {}", t.expose()))),
        );
        out
    }
}

pub fn tree_request(repo: &RepoRef, etag: Option<&str>, token: Option<&Secret>) -> Request {
    Request {
        url: format!(
            "https://api.github.com/repos/{}/{}/git/trees/{}?recursive=1",
            repo.owner,
            repo.name,
            percent_encode_path(repo.git_ref())
        ),
        etag: etag.map(str::to_string),
        raw: false,
        token: token.cloned(),
        max_bytes: MAX_TREE_BODY_BYTES,
        range: None,
    }
}

fn file_url(repo: &RepoRef, path: &str, sha: &str, private: bool) -> String {
    if private {
        return format!(
            "https://api.github.com/repos/{}/{}/git/blobs/{}",
            repo.owner,
            repo.name,
            percent_encode_path(sha)
        );
    }
    format!(
        "https://raw.githubusercontent.com/{}/{}/{}/{}{}",
        repo.owner,
        repo.name,
        percent_encode_path(repo.git_ref()),
        percent_encode_path(path),
        crate::version::cache_bust(sha)
    )
}

pub fn file_request(src: &Source, path: &str, sha: &str, max_bytes: u64) -> Request {
    Request {
        url: file_url(&src.repo, path, sha, src.token.is_some()),
        etag: None,
        raw: true,
        token: src.token.clone(),
        max_bytes: max_bytes.min(MAX_FILE_BYTES),
        range: None,
    }
}

pub fn range_request(src: &Source, path: &str, sha: &str, start: u64, end: u64) -> Request {
    Request {
        range: Some((start, end)),
        max_bytes: (end - start + 1).min(MAX_FILE_BYTES),
        ..file_request(src, path, sha, MAX_FILE_BYTES)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::{check_request, interpret_range, Response};

    fn repo() -> RepoRef {
        RepoRef::parse("a/b").unwrap()
    }

    fn token() -> Secret {
        Secret::parse("github_pat_0123456789abcdef").unwrap()
    }

    fn public(link: &str) -> Source {
        Source {
            repo: RepoRef::parse(link).unwrap(),
            token: None,
        }
    }

    #[test]
    fn builds_github_urls_with_encoded_paths() {
        let r = tree_request(&repo(), Some("\"abc\""), Some(&token()));
        assert_eq!(
            r.url,
            "https://api.github.com/repos/a/b/git/trees/HEAD?recursive=1"
        );
        assert_eq!(
            (r.etag.as_deref(), r.token.clone()),
            (Some("\"abc\""), Some(token()))
        );
        let f = file_request(&public("a/b/tree/dev/x"), "chars/My Char/a#b.def", "", 10);
        assert_eq!(
            f.url,
            "https://raw.githubusercontent.com/a/b/dev/chars/My%20Char/a%23b.def"
        );
        assert!(f.token.is_none());
        assert!(check_request(&f).is_ok());
        assert!(check_request(&Request {
            url: "https://evil.example/x".into(),
            etag: None,
            raw: false,
            token: None,
            max_bytes: 1,
            range: None
        })
        .is_err());
    }

    #[test]
    fn a_private_file_is_read_from_the_api_and_the_token_goes_nowhere_else() {
        let src = Source {
            token: Some(token()),
            ..public("a/b/tree/dev")
        };
        let f = file_request(&src, "chars/x.zip", "ab12", 10);
        assert_eq!(f.url, "https://api.github.com/repos/a/b/git/blobs/ab12");
        assert!(check_request(&f).is_ok() && !f.url.contains(token().expose()));
        let sent = f.headers_for(&f.url);
        assert!(sent.contains(&("Accept", "application/vnd.github.raw+json".into())));
        assert!(sent.contains(&("Authorization", format!("Bearer {}", token().expose()))));
        for other in [
            "https://raw.githubusercontent.com/a/b/dev/x",
            "https://codeload.github.com/a",
            "https://github.com/a/b",
            "https://api.github.com.evil.com/x",
            "https://API.github.com@evil.com/x",
        ] {
            assert!(f.headers_for(other).is_empty(), "{other}");
        }
        assert!(!format!("{f:?}").contains(token().expose()));
    }

    #[test]
    fn ranges_are_asked_from_the_raw_host_only() {
        let r = range_request(&public("a/b"), "a.zip", "ab", 1, 2);
        assert_eq!(
            r.headers_for(&r.url),
            vec![("Range", "bytes=1-2".to_string())]
        );
    }
}

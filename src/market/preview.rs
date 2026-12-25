use super::*;

impl Market {
    pub fn preview_private(&mut self, repo_key: &str, token: &str) {
        self.listing.insert(repo_key.to_string());
        self.set_repo_token(repo_key, Some(token));
        self.listing.remove(repo_key);
    }

    pub fn preview_refusal(&mut self, repo_key: &str, error: &MarketError, has_token: bool) {
        self.listing_refused(repo_key, Refusal::of(error, has_token));
    }
}

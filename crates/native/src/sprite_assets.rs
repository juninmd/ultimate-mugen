use super::pixel::sprite_roots;
use std::sync::Arc;

pub fn fighter_file(id: &str, name: &str) -> Option<Arc<Vec<u8>>> {
    sprite_roots(id)
        .iter()
        .find_map(|root| super::pack::read_sprite(root, name))
}

pub fn sprite_assets_found(id: &str) -> bool {
    super::embedded::has(id) || sprite_roots(id).iter().any(|root| root.is_dir())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(fighters)]
    #[test]
    fn a_fighter_carries_files_that_are_not_sprites() {
        assert!(fighter_file("kaito", "meta.json").is_some());
        assert!(fighter_file("kaito", "no-such-file.ogg").is_none());
    }

    #[cfg(fighters)]
    #[test]
    fn finds_the_repository_sprites_and_rejects_unknown_fighters() {
        assert!(sprite_assets_found("kaito"));
        assert!(!sprite_assets_found("no-such-fighter-xyz"));
    }
}

use super::CharDef;

pub const FORCE: &str = "data.force";

impl CharDef {
    pub fn force(&self) -> f64 {
        self.c(FORCE, self.c("data.attack", 100.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fighter_whose_author_wrote_small_hits_is_not_stronger_for_it() {
        let mut def = CharDef::empty("probe");
        def.constants.insert("data.attack".into(), 250.0);
        assert_eq!(def.force(), 250.0);
        def.constants.insert(FORCE.into(), 118.0);
        assert_eq!(def.force(), 118.0);
    }
}

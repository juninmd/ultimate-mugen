use crate::i18n::{get, Lang};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalText {
    pub pt: &'static str,
    pub en: &'static str,
    pub es: &'static str,
}

impl LocalText {
    pub const fn new(pt: &'static str, en: &'static str, es: &'static str) -> Self {
        Self { pt, en, es }
    }

    pub fn shown(&self) -> &'static str {
        match get() {
            Lang::Pt => self.pt,
            Lang::En => self.en,
            Lang::Es => self.es,
        }
    }

    pub fn is_complete(&self) -> bool {
        !self.pt.trim().is_empty() && !self.en.trim().is_empty() && !self.es.trim().is_empty()
    }

    pub fn filled(&self, hero: &str, boss: &str) -> String {
        self.shown().replace("{hero}", hero).replace("{boss}", boss)
    }
}

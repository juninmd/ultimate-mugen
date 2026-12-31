use super::*;
use crate::i18n::tr3;
use crate::registry::Src;
use ume_engine::rivals::Bond;

const BADGE_Y: f32 = 681.0;
const BADGE_H: f32 = 32.0;

pub(super) fn label(bond: Bond) -> (&'static str, &'static str) {
    match bond {
        Bond::Rival => (tr3("RIVAIS", "RIVALS", "RIVALES"), "#ffb23a"),
        Bond::Enemy => (tr3("INIMIGOS", "ENEMIES", "ENEMIGOS"), "#ff4a5a"),
        Bond::Family => (tr3("FAMÍLIA", "FAMILY", "FAMILIA"), "#ff9ad0"),
        Bond::Friend => (tr3("AMIGOS", "FRIENDS", "AMIGOS"), "#5ae08a"),
        Bond::Mentor => (
            tr3("MESTRE E ALUNO", "MASTER AND STUDENT", "MAESTRO Y ALUMNO"),
            "#7fc8ff",
        ),
        Bond::Teammate => (
            tr3("COMPANHEIROS DE TIME", "TEAMMATES", "COMPAÑEROS DE EQUIPO"),
            "#7fe9ff",
        ),
        Bond::Love => (
            tr3("CORAÇÃO DIVIDIDO", "DIVIDED HEARTS", "CORAZÓN DIVIDIDO"),
            "#ff6ab0",
        ),
    }
}

impl App {
    fn bond_between(&self, a: usize, b: usize) -> Option<Bond> {
        let (Src::Native(one), Src::Native(two)) = (&self.reg.chars[a].src, &self.reg.chars[b].src)
        else {
            return None;
        };
        let known = one
            .rivals
            .get(&two.id)
            .or_else(|| two.rivals.get(&one.id))?;
        Some(known.kind.unwrap_or_default())
    }

    pub(super) fn draw_vs_bond(&self, t: f32) {
        let k = ((t - 0.75) / 0.25).clamp(0.0, 1.0);
        let Some(bond) = self
            .bond_between(self.sel.0, self.sel.1)
            .filter(|_| k > 0.0)
        else {
            return;
        };
        let (text, color) = label(bond);
        let width = self.ui.measure(text, 18.0, true) + 44.0;
        self.glass(
            VW / 2.0 - width / 2.0,
            BADGE_Y,
            width,
            BADGE_H,
            hex(color),
            k,
        );
        self.ui.text(
            text,
            VW / 2.0,
            BADGE_Y + 22.0,
            18.0,
            alpha(hex(color), k),
            Align::Center,
            true,
        );
    }
}

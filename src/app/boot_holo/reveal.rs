#[derive(Debug, Default)]
pub(super) struct GateReveal {
    warm: usize,
    shown: usize,
    pending: bool,
    visible: bool,
}

impl GateReveal {
    pub(super) const fn new() -> Self {
        Self {
            warm: 0,
            shown: 0,
            pending: false,
            visible: false,
        }
    }

    pub(super) fn request(&mut self) {
        self.warm = 0;
        self.pending = true;
        if !self.visible {
            self.shown = 0;
        }
    }

    pub(super) fn pending(&self) -> bool {
        self.pending
    }

    pub(super) fn warm_from(&self, total: usize) -> usize {
        self.warm.min(total)
    }

    pub(super) fn shown(&self, total: usize) -> usize {
        self.shown.min(total)
    }

    pub(super) fn advance(&mut self, warmed: usize, shown: usize, total: usize) -> usize {
        self.visible = true;
        self.warm = warmed.min(total);
        self.shown = self.shown.max(shown).min(total);
        self.shown
    }

    pub(super) fn hide(&mut self) {
        self.visible = false;
    }

    pub(super) fn finish(&mut self) {
        self.pending = false;
        self.visible = false;
    }
}

#[cfg(test)]
mod tests {
    use super::GateReveal;

    #[test]
    fn registry_change_while_visible_keeps_revealed_cards() {
        let mut g = GateReveal::new();
        g.request();
        assert_eq!(g.advance(28, 28, 28), 28);
        g.request();
        assert_eq!(g.warm_from(30), 0);
        assert_eq!(g.advance(2, 2, 30), 28);
    }

    #[test]
    fn boot_mosaic_resumes_where_installed_packs_stopped() {
        let mut g = GateReveal::new();
        g.request();
        g.advance(20, 20, 28);
        assert_eq!(g.shown(28), 20);
        assert_eq!(g.advance(28, 5, 28), 20);
    }

    #[test]
    fn a_fresh_gate_animates_from_zero() {
        let mut g = GateReveal::new();
        g.request();
        g.advance(28, 28, 28);
        g.finish();
        g.request();
        assert!(g.pending());
        assert_eq!(g.shown(28), 0);
    }

    #[test]
    fn hidden_gate_restarts_and_shrinking_roster_clamps() {
        let mut g = GateReveal::new();
        g.request();
        g.advance(28, 28, 28);
        assert_eq!(g.advance(28, 28, 10), 10);
        g.hide();
        g.request();
        assert_eq!(g.shown(10), 0);
    }
}

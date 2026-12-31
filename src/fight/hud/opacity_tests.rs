use super::*;
use crate::hud::Hud;
use crate::render::Gfx;
use crate::ui::Ui;
use std::sync::Arc;
use ume_engine::chardef::CharDef;
use ume_engine::matchs::{Match, StageInfo};

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn relative_scopes_multiply_with_the_hud_base() {
    assert!(close(effective_alpha(0.3, 0.85), 0.255));
    assert!(close(effective_alpha(1.0, 0.85), 0.85));
    assert!(close(effective_alpha(0.5, 2.0), 1.0));
}

#[test]
fn hud_scope_applies_the_setting_and_restores_the_previous_scale() {
    let expected = crate::tweaks::current().hud_opacity;
    let seen = ume_shell::alpha_scale::with(0.5, || hud(ume_shell::alpha_scale::current));
    assert!(close(seen, expected));
    assert!(close(ume_shell::alpha_scale::current(), 1.0));
}

#[test]
fn nested_scope_preserves_the_outer_hud_alpha() {
    ume_shell::alpha_scale::with(0.3, || {
        let seen = scope(GUARD, ume_shell::alpha_scale::current);
        assert!(close(seen, 0.27));
        assert!(close(ume_shell::alpha_scale::current(), 0.3));
    });
    assert!(close(ume_shell::alpha_scale::current(), 1.0));
}

#[test]
fn hud_scope_restores_when_draw_panics() {
    let result = std::panic::catch_unwind(|| {
        ume_shell::alpha_scale::with(0.6, || hud(|| panic!("boom")));
    });
    assert!(result.is_err());
    assert!(close(ume_shell::alpha_scale::current(), 1.0));
}

#[test]
fn hud_draw_keeps_the_caller_scale_untouched() {
    let mut hud = Hud::new();
    let mut g = Gfx::new();
    let ui = Ui::new();
    let m = Match::new(
        Arc::new(CharDef::empty("anyone")),
        None,
        StageInfo::default(),
    );
    ume_shell::alpha_scale::with(0.5, || {
        hud.draw(&ui, &mut g, &m, 0.0, None, &[], &[], None, false);
        assert!(close(ume_shell::alpha_scale::current(), 0.5));
    });
    assert!(close(ume_shell::alpha_scale::current(), 1.0));
}

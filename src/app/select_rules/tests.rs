use super::*;

#[test]
fn every_rule_cycles_and_wraps_in_both_directions() {
    let mut settings = Settings::default();
    assert!(cycle_rules(&mut settings, 0, 1));
    assert_eq!(settings.round_time, 1);
    assert!(cycle_rules(&mut settings, 0, -1));
    assert_eq!(settings.round_time, 0);
    assert!(cycle_rules(&mut settings, 0, -1));
    assert_eq!(settings.round_time, ROUND_SECONDS.len() - 1);

    assert!(cycle_rules(&mut settings, 1, 1));
    assert_eq!(settings.rounds, 2);
    assert!(cycle_rules(&mut settings, 1, 1));
    assert_eq!(settings.rounds, 0);
    assert!(cycle_rules(&mut settings, 1, -1));
    assert_eq!(settings.rounds, ROUNDS_TO_WIN.len() - 1);

    assert!(cycle_rules(&mut settings, 2, 1));
    assert_eq!(settings.life, 3);
    assert!(cycle_rules(&mut settings, 2, -1));
    assert_eq!(settings.life, 2);

    assert!(cycle_rules(&mut settings, 3, 1));
    assert_eq!(settings.game_speed, 3);
    assert!(cycle_rules(&mut settings, 3, -1));
    assert_eq!(settings.game_speed, 2);

    let single = settings.single_round;
    assert!(cycle_rules(&mut settings, 4, 1));
    assert_eq!(settings.single_round, !single);
    assert!(cycle_rules(&mut settings, 4, -1));
    assert_eq!(settings.single_round, single);

    let before = settings.knockdown;
    assert!(cycle_rules(&mut settings, 5, 1));
    assert_ne!(settings.knockdown, before);
    assert!(cycle_rules(&mut settings, 5, -1));
    assert_eq!(settings.knockdown, before);
}

#[test]
fn unknown_row_and_zero_step_leave_settings_untouched() {
    let mut settings = Settings::default();
    let before = settings;
    assert!(!cycle_rules(&mut settings, ROWS, 1));
    assert!(!cycle_rules(&mut settings, 0, 0));
    assert_eq!(settings, before);
}

#[test]
fn changed_rules_persist_round_trip_and_reach_the_match_rules() {
    let mut settings = Settings::default();
    cycle_rules(&mut settings, 0, 1);
    cycle_rules(&mut settings, 0, 1);
    cycle_rules(&mut settings, 1, 1);
    cycle_rules(&mut settings, 2, 1);
    cycle_rules(&mut settings, 3, 1);
    cycle_rules(&mut settings, 4, 1);
    let reloaded = Settings::from_text(&settings.to_text());
    assert_eq!(reloaded, settings);
    let rules = settings.rules();
    assert_eq!(
        (rules.round_ticks, rules.rounds_to_win, rules.life_percent),
        (30 * 60, 3, 150)
    );
    assert!(rules.single_round);
    assert!((rules.game_speed - 1.15).abs() < 1e-4);
}

#[test]
fn summary_shows_time_rounds_and_life_and_handles_infinite() {
    let mut settings = Settings::default();
    assert_eq!(summary(&settings), "99s·2R·100%");
    cycle_rules(&mut settings, 0, 2);
    cycle_rules(&mut settings, 2, 1);
    assert_eq!(summary(&settings), "30s·2R·150%");
    settings.round_time = ROUND_SECONDS.len() - 1;
    assert!(summary(&settings).starts_with("∞"));
}

#[test]
fn rows_cover_labels_values_and_bounds() {
    let mut settings = Settings::default();
    settings.round_time = ROUND_SECONDS.len() - 1;
    settings.single_round = true;
    for row in 0..ROWS {
        assert!(!row_label(row).is_empty());
        assert!(!row_value(&settings, row).is_empty());
        let (x, y, w, h) = row_rect(row);
        assert!(x >= PANEL.0 && x + w <= PANEL.0 + PANEL.2);
        assert!(y >= PANEL.1 && y + h <= PANEL.1 + PANEL.3);
    }
    let infinite = row_value(&settings, 0);
    assert!(["Infinito", "Infinite"].contains(&infinite.as_str()));
    let single = row_value(&settings, 4);
    assert!(["LIGADO", "ON", "SÍ"].contains(&single.as_str()));
}

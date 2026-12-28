use super::*;

use super::*;

#[test]
fn rank_score_orders_s_a_b_c() {
    assert_eq!(rank_score("S"), 3);
    assert_eq!(rank_score("A"), 2);
    assert_eq!(rank_score("B"), 1);
    assert_eq!(rank_score("C"), 0);
    assert_eq!(rank_score("s"), 0);
    assert_eq!(rank_score("Z"), 0);
    assert_eq!(rank_score(""), 0);
}

#[test]
fn better_record_compares_rank_then_combo_then_time() {
    let b = |rank, combo, ticks| Best { rank, combo, ticks };
    assert!(better(b(0, 0, 100), None));
    assert!(better(b(2, 1, 500), Some(b(1, 9, 100))));
    assert!(!better(b(1, 9, 100), Some(b(2, 1, 500))));
    assert!(better(b(2, 4, 500), Some(b(2, 3, 100))));
    assert!(!better(b(2, 3, 100), Some(b(2, 4, 500))));
    assert!(better(b(2, 4, 200), Some(b(2, 4, 500))));
    assert!(!better(b(2, 4, 500), Some(b(2, 4, 500))));
    assert!(!better(b(2, 4, 600), Some(b(2, 4, 500))));
    assert!(!better(b(3, 9, 0), Some(b(0, 0, 100))));
}

#[test]
fn parse_ignores_corrupt_lines_and_caps_rows() {
    assert!(parse("").is_empty());
    let junk = "junk\nCpu:a|X|1|10\nCpu:a|S|-1|10\nCpu:a|S|1|0\nCpu:a|S|1|-5\nCpu:a|S|1|abc\nCpu:a|S|1\nCpu:a|S|1|10|extra\n|S|1|10\n";
    assert!(parse(junk).is_empty());
    let mut text = String::new();
    for i in 0..(MAX_ROWS + 10) {
        text.push_str(&format!("Cpu:f{i}|A|{i}|100\n"));
    }
    let rows = parse(&text);
    assert_eq!(rows.len(), MAX_ROWS);
    assert_eq!(rows[0].0, "Cpu:f0");
    assert_eq!(rows[MAX_ROWS - 1].0, format!("Cpu:f{}", MAX_ROWS - 1));
}

#[test]
fn format_line_roundtrips_through_parse() {
    let best = Best {
        rank: 2,
        combo: 7,
        ticks: 1234,
    };
    let k = key("Cpu", "umf:také  nom");
    let line = format_line(&k, best);
    assert_eq!(line, "Cpu:umf:také  nom|A|7|1234");
    let rows = parse(&line);
    assert_eq!(rows, vec![(k, best)]);
}

#[test]
fn key_is_stable_and_pipe_safe() {
    assert_eq!(key("Cpu", "umf:kaito"), "Cpu:umf:kaito");
    assert_eq!(key("Watch", "a|b"), key("Watch", "a_b"));
    assert_eq!(key("Watch", &"x".repeat(200)).chars().count(), KEY_MAX);
}

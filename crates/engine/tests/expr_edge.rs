use crate::support::*;
use ume_engine::expr::{parse, truthy, Expr};

fn ev(src: &str) -> f64 {
    let m = duel(mugen_char("a", ""), mugen_char("b", ""));
    m.ev(0, &Expr::new(parse(src).unwrap()))
}

#[test]
fn ifelse_takes_false_branch_on_missing_redirect() {
    assert_eq!(ev("ifelse((helper, time), 10, 20)"), 20.0);
    assert_eq!(ev("ifelse(1, 10, 20)"), 10.0);
}

#[test]
fn sign_of_zero_is_zero() {
    assert_eq!(ev("sign(0)"), 0.0);
    assert_eq!(ev("sign(-3)"), -1.0);
    assert_eq!(ev("sign(2)"), 1.0);
}

#[test]
fn modulo_of_saturated_value_does_not_panic() {
    assert_eq!(ev("-10000000000000000000.0 % -1"), 0.0);
    assert!(truthy(ev("7 % 3 = 1")));
}

#[test]
fn non_ascii_in_expression_does_not_panic() {
    let _ = parse("time = é");
}

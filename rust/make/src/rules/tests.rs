use super::{Entry, written};

#[test]
fn a_cards_own_sums_are_refused() {
    let e = written("test", "fn f(x: f32) -> f32 { return sin(x); }", &[Entry { name: "f", same: &[] }]).map(drop).expect_err("refused");
    assert!(e.contains("sums.wgsl"), "{e}");
}

#[test]
fn what_is_the_same_for_the_eight_is_worked_out_once() {
    let rule = "fn f(x: f32, n: i32) -> f32 { var s = 0.0; for (var i = 0; i < n; i++) { if (x < f32(i)) { break; } s += x; } return s; }";
    let text = written("test", rule, &[Entry { name: "f", same: &["n"] }]).expect("written").1;
    let (one, eight) = text.split_at(text.find("pub mod eight").expect("eight"));
    assert!(eight.contains("a1: i32") && eight.contains(": i32 = ") && eight.contains("still0"), "{eight}");
    assert!(!one.contains("F8"), "{one}");
}

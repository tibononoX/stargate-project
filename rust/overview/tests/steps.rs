//! How far a turn is: by the steps it went through, and by the time told between them.
use overview::read::steps::{Step, Way, part, steps, way};
use overview::read::turns::{Done, Ticket};

const S: i64 = 1000;

fn step(kind: &str, from: i64, marks: &[(&str, i64)]) -> Step {
    Step { kind: kind.into(), from: from * S, marks: marks.iter().map(|m| (m.0.to_string(), m.1 * S)).collect() }
}
fn turn(who: &str, steps: Vec<Step>, now: &str) -> Ticket {
    Ticket { who: who.into(), started: Some(0), plan: ["check", "build", "test"].map(String::from).to_vec(), steps, now: now.into(), ..Ticket::default() }
}
/// A check of 20 s, a build of 100 with the land over at its 40th, tests of 30.
fn before(who: &str) -> Vec<Done> {
    let all = || vec![step("check", 0, &[]), step("build", 20, &[("world", 60), ("desk", 115)]), step("test", 120, &[])];
    (0..3).map(|_| Done { ticket: turn(who, all(), ""), ended: 150 * S, good: true, load: None }).collect()
}
fn left(w: &Way, told: Option<i64>, now: i64) -> i64 {
    w.left(told.map(|t| t * S), now * S) / S
}

#[test]
fn what_was_seen_is_read_from_the_file_of_the_turn() {
    let v = serde_json::json!({ "steps": [{ "kind": "build", "from": 0, "marks": [["sim", 900], ["odd"]] }], "now": "desk" });
    assert_eq!(steps(&v), [Step { kind: "build".into(), from: 0, marks: vec![("sim".into(), 900)] }]);
    assert_eq!(steps(&serde_json::Value::Null), []);
}

#[test]
fn a_turn_is_as_far_as_its_steps_and_what_was_over_in_them_say() {
    let done = before("sea");
    // Its build just begun: the build's 100 s and the tests' 30.
    let w = way(&done, &turn("sea", vec![step("check", 0, &[]), step("build", 20, &[])], "world")).expect("seen");
    assert_eq!((w.says.as_str(), left(&w, None, 20), left(&w, None, 50)), ("Building the land, 2 of 3", 130, 100));
    // The land over in half the time: what is left of the build is reckoned as fast.
    let w = way(&done, &turn("sea", vec![step("check", 0, &[]), step("build", 20, &[("world", 40)])], "desk")).expect("seen");
    assert_eq!((w.says.as_str(), left(&w, None, 40)), ("Building the game, 2 of 3", 60));
    // Tests are told by their name; past the last step told, at another again, it is not said to be at the last.
    let at = |steps: Vec<Step>, now: &str| way(&done, &turn("sea", steps, now)).expect("seen").says;
    let (check, build, tests) = (step("check", 0, &[]), step("build", 20, &[]), step("test", 120, &[]));
    assert_eq!(at(vec![check.clone(), build.clone(), tests.clone()], "world-saved_families"), "Testing the land, 3 of 3: saved families");
    assert_eq!(at(vec![check.clone(), build.clone(), tests.clone()], "desk"), "Testing the game, 3 of 3");
    assert_eq!(at(vec![check, build, tests, step("build", 200, &[])], "textures+"), "Building");
    // One whose session has done none is reckoned by the others'; nothing seen of it, nothing said.
    assert_eq!(left(&way(&done, &turn("new", vec![step("test", 0, &[])], "sim")).expect("seen"), None, 0), 30);
    assert_eq!(way(&done, &turn("sea", vec![], "")), None);
}

#[test]
fn the_time_goes_on_between_two_things_known() {
    let done = before("sea");
    let w = way(&done, &turn("sea", vec![step("check", 0, &[]), step("build", 20, &[]), step("test", 120, &[])], "")).expect("seen");
    // Between what the steps say, 30 s, and the time told; late, it is never over.
    let mixed = left(&w, Some(120), 120);
    assert!(mixed > 30 && mixed < 120, "{mixed}");
    assert!(left(&w, None, 220) >= 40);
    let parts: Vec<f32> = (120..400).map(|s| part(s * S, w.left(Some(((150 - s) * S).max(S)), s * S), None)).collect();
    assert!(parts.iter().all(|p| *p < 1.0));
}

#[test]
fn a_bar_never_goes_back_nor_stands_still() {
    // Half done by what was shown, a quarter by what is known since: on, more slowly.
    let slow = part(25 * S, 75 * S, Some((0.5, 10 * S)));
    assert!(slow > 0.5 && slow < 0.55, "{slow}");
    assert_eq!(part(25 * S, 75 * S, None), 0.25);
    assert_eq!(part(80 * S, 20 * S, Some((0.5, S))), 0.8);
}

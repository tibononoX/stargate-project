//! What shows over a job pointed at (the owner, 2027-01-01: "Reorganize the hover tooltips/descriptions for better layout, better info, colored text and icons").
use super::spending::texts;
use super::*;

/// What the computer did while a turn ran is under the mouse; the time there was room for one more is with the day's.
#[test]
fn a_finished_turn_says_what_the_computer_did_meanwhile() {
    let mut all = All::made();
    let ticket = Ticket { what: "cargo test".into(), asked: NOW - 5 * MINUTE, started: Some(NOW - 5 * MINUTE), ..Ticket::default() };
    let load = Load { cpu: 52, high: 80, free: 21, card: Some(9), room: 125, alone: None };
    all.turns.done = vec![Done { ticket: ticket.clone(), ended: NOW - 1000, good: true, load: Some(load) }, Done { ticket, ended: NOW, good: true, load: None }];
    all.turns.past = Arc::new(all.turns.done.iter().map(Done::past).collect());
    let v = all.view(NOW);
    let told = |t: &overview::view::tips::Tip| t.words(NOW);
    assert_eq!(told(&v.done[0].tip), "Tests\nDone: in 5min 00s");
    // (What it is for, whole; never the command, a script's path.)
    all.turns.next = vec![Ticket { who: "plants".into(), what: "bash C:/x/go.sh".into(), purpose: "The bushes up close, from one start; 4 min".into(), kind: "pictures".into(), asked: NOW - 65_000, ..Ticket::default() }];
    let next = told(&all.view(NOW).next[0].tip);
    assert!(next.contains("\nPictures, taken in the game\nThe bushes up close, from one start\nIn line: 1min 05s\n") && next.contains("\nShould take: ") && !next.contains("go.sh"), "{next}");
    // (Kept there by the owner, it says so in the place of a start.)
    all.turns.paused = Some(NOW);
    assert!(told(&all.view(NOW).next[0].tip).contains("Starts: once you start the turns again"));
    let load = told(&v.done[1].tip);
    assert!(load.ends_with("Processor: 52 %, 80 at its height\nGraphics card: 9 %\nMemory: 21 GB free at least"), "{load}");
    assert!(v.today.ends_with(", 2 min to spare"), "{}", v.today);
}

/// One in line pointed at tells its facts side by side, each name before its figure, none over another; what it needs first too.
#[test]
fn a_job_pointed_at_tells_its_facts_in_two_columns() {
    let mut all = All::made();
    let of = |id: &str, purpose: &str, asked: i64| Ticket { id: id.into(), who: "plants".into(), purpose: purpose.into(), kind: "tests".into(), plan: vec!["build".into(), "test".into()], asked, ..Ticket::default() };
    all.turns.next = vec![of("1", "The ferns built", NOW - 9 * MINUTE), of("2", "The ferns tried; 4 min", NOW - 5 * MINUTE)];
    let v = all.view(NOW);
    let size = [1700.0, 1000.0];
    let mut shown = Shown { page: Page::Turns, ..Shown::default() };
    let at = |all: &[(String, Rect)], text: &str| all.iter().find(|t| t.0 == text).map(|t| t.1).unwrap_or_else(|| panic!("no {text}: {all:?}"));
    let row = at(&texts(&v, &mut shown, size, None), "The ferns tried; 4 min");
    let over = texts(&v, &mut shown, size, Some(row.center()));
    let (mut names, mut facts) = (Vec::new(), Vec::new());
    for (name, says) in [("In line", ""), ("After", "its session's own job: The ferns built"), ("Should take", ""), ("Heavy", "builds Rust, on every thread there is")] {
        let n = at(&over, name);
        let f = over.iter().filter(|t| (t.1.top() - n.top()).abs() < 4.0 && t.1.left() > n.right()).min_by(|a, b| a.1.left().total_cmp(&b.1.left())).expect("its figure");
        assert!(says.is_empty() || f.0 == says, "{name}: {}", f.0);
        names.push(n);
        facts.push(f.1);
    }
    assert!(names.windows(2).all(|n| n[0].left() == n[1].left() && n[0].bottom() <= n[1].top()) && facts.windows(2).all(|f| f[0].left() == f[1].left()), "{names:?} {facts:?}");
    // (Its purpose, without the time told, which is among the facts.)
    assert!(at(&over, "The ferns tried").bottom() <= names[0].top());
}

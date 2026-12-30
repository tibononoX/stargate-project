//! What goes before a timing that is next: what should be over before it can start (the owner, 2026-12-26: "locking 2 slots for 23min just because a timing is next
//! isn't right"). The same line as scripts/turnTimed.test.mjs.
use overview::read::guess;
use overview::read::turns::{Held, Mode, Ticket, queue, starts};

const MIN: i64 = 60_000;

fn ticket(id: &str, asked: i64, lasts: i64) -> Ticket {
    Ticket { id: id.into(), who: id.into(), what: id.into(), asked, lasts: Some(lasts * MIN).filter(|l| *l > 0), ..Ticket::default() }
}

#[test]
fn short_jobs_go_before_a_timing_that_waits_for_a_long_one() {
    let merge = Ticket { started: Some(1), ..ticket("merge", 1, 16) };
    let timing = Ticket { timing: true, put: Some(0), ..ticket("timing", 2, 6) };
    let all = [merge.clone(), timing.clone(), ticket("long", 3, 9), ticket("short", 4, 3), ticket("silent", 5, 0)];
    let ids = |all: &[Ticket], now: i64, mode: Mode| queue(all, now, mode).into_iter().map(|t| t.id).collect::<Vec<_>>();
    assert_eq!(ids(&all, 2 * MIN, Mode::Slow), ["long", "short", "timing", "silent"], "one after the other in the turn that is free");
    assert_eq!(ids(&all, 6 * MIN, Mode::Slow), ["long", "timing", "short", "silent"], "no time for both");
    assert_eq!(ids(&all, 6 * MIN, Mode::Normal), ["long", "short", "timing", "silent"], "with two turns free");
    assert_eq!(ids(&all, 8 * MIN, Mode::Slow), ["short", "timing", "long", "silent"]);
    assert_eq!(ids(&all, 14 * MIN, Mode::Normal), ["timing", "long", "short", "silent"], "near its end");
    assert_eq!(ids(&all, 20 * MIN, Mode::Normal), ["short", "timing", "long", "silent"], "past it, short ones alone (the owner, 2026-12-30)");
    // (One let in before it, found to last longer since, makes no more room than it was let in for: scripts/turnTimed.test.mjs.)
    let let_in = [Ticket { started: Some(1), held: Held { until: Some(4 * MIN), ..Held::default() }, ..ticket("let in", 1, 40) }, timing.clone(), ticket("short", 4, 3)];
    assert_eq!(ids(&let_in, 2 * MIN, Mode::Normal), ["timing", "short"]);
    let game = all.clone().map(|t| if t.id == "short" { Ticket { kind: "open".into(), ..t } } else { t });
    assert_eq!(ids(&game, 20 * MIN, Mode::Normal), ["timing", "long", "silent", "short"], "never the game");
    let unsaid = [Ticket { lasts: None, ..merge.clone() }, timing.clone(), ticket("short", 4, 3)];
    assert_eq!(ids(&unsaid, 2 * MIN, Mode::Normal), ["timing", "short"]);
    let timed = [Ticket { started: Some(1), ..timing.clone() }, Ticket { id: "next".into(), ..timing.clone() }, ticket("short", 4, 3)];
    assert_eq!(ids(&timed, 2 * MIN, Mode::Normal), ["next", "short"], "beside one nothing starts");
    // And so they should start at once, the timing once the long one is over.
    let words = |t: Ticket, words: &str| Ticket { purpose: words.into(), ..t };
    let next = queue(&[merge.clone(), words(timing, "the timing; 6 min"), words(ticket("short", 4, 3), "a test; 3 min")], 2 * MIN, Mode::Slow);
    assert_eq!(starts(&[words(merge, "a merge; 16 min")], &next, &[], 2 * MIN, Mode::Slow), [Some(2 * MIN), Some(16 * MIN + 1)]);
}

/// The line is told by the script's own numbers.
#[test]
fn what_goes_before_a_timing_is_the_script_s_own_rule() {
    let timed = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../scripts/turnTimed.mjs")).expect("scripts/turnTimed.mjs");
    for said in [format!("SHORT_MS = {} * 60_000;", guess::SHORT_MS / 60_000), format!("MORE = {:.2};", guess::MORE - 1.0)] {
        assert!(timed.contains(&said), "{said}");
    }
}

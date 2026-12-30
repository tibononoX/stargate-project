//! How long a turn should take: by what its session told, by those before it; and what is left of one that runs.
use overview::read::guess::{over, said, usual, whole as in_all};
use overview::read::turns::{Done, Mode, Ticket, queue, starts};
use overview::read::{lines, text, whole, yes};

const MIN: i64 = 60_000;

fn of(who: &str, purpose: &str) -> Ticket {
    Ticket { who: who.into(), purpose: purpose.into(), what: format!("bash {purpose}"), kind: "tests".into(), started: Some(0), ..Ticket::default() }
}
fn done(who: &str, purpose: &str, ended: i64) -> Done {
    Done { ticket: of(who, purpose), ended, good: true, load: None }
}

#[test]
fn the_time_a_session_tells_is_read_from_its_words() {
    for (words, seconds) in [
        ("The sea measured: two minutes", 120),
        ("ten views before and after, some four minutes", 240),
        ("its tests; under a minute", 60),
        ("half a minute", 30),
        ("its tests, 45 s", 45),
        ("built, 1 min 55 s", 115),
        ("the long tests; last, 1 h 5 min", 3900),
        ("all of it, 2 h", 7200),
        ("one's own, ten seconds", 10),
        ("one start each, a minute and a half", 90),
        ("two and a half minutes", 150),
        ("Two minutes and a half.", 150),
        ("two or three minutes", 150),
        ("two to three minutes", 150),
        ("up to four minutes, closed by itself", 240),
        ("a hidden window, ten seconds", 10),
        ("some 3 min", 180),
        ("a view of ten seconds, 1.5 minutes in all", 90),
        ("an hour and a quarter", 4500),
    ] {
        assert_eq!(said(words), Some(1000 * seconds), "{words}");
    }
    for words in ["", "A first and a second look", "Pictures at the hour of the shot", "some minutes", "The levels hour by hour", "0 minutes"] {
        assert_eq!(said(words), None, "{words}");
    }
}

#[test]
fn how_long_a_turn_should_take_is_what_it_tells_put_right_by_how_the_last_ones_turned_out() {
    let t = of("sea", "Waves: four minutes");
    assert_eq!(usual(&[], &t), Some(4 * MIN), "nothing before it: as told");
    // Its own always take half of what it tells: the more of them, the nearer to half; everybody's count for two.
    let half: Vec<Done> = (0..12).map(|k| done("sea", &format!("Try {k}: two minutes"), MIN)).collect();
    assert_eq!(usual(&half, &t), Some(2 * MIN));
    let others: Vec<Done> = (0..9).map(|k| done("land", &format!("Hill {k}: one minute"), MIN)).collect();
    let both = [&others[..], &half[..2]].concat();
    assert_eq!(usual(&both, &t).map(|ms| (ms as f64 / MIN as f64 * 100.0).round()), Some(291.0), "two of its own at a half, others as told: between the two");
    // What it did last counts for more than what it did before.
    let late = |ends: [i64; 2]| usual(&ends.map(|m| done("sea", "Waves: two minutes", m * MIN)), &t).unwrap_or(0);
    assert!(late([2, 6]) > late([6, 2]) + MIN / 2, "{} {}", late([2, 6]), late([6, 2]));
    assert_eq!(usual(&both, &of("land", "Dunes: four minutes")), Some(4 * MIN));
    // One that failed says nothing, nor one of another sort: a timing, a copy held open.
    let failed: Vec<Done> = half.iter().cloned().map(|d| Done { good: false, ..d }).collect();
    assert_eq!(usual(&failed, &t), Some(4 * MIN));
    assert_eq!(usual(&half, &Ticket { timing: true, ..t.clone() }), Some(4 * MIN));
    assert_eq!(usual(&half, &Ticket { kept: true, ..t.clone() }), Some(4 * MIN));
    assert_eq!(usual(&half, &Ticket { tested: Some(7 * MIN), lasts: Some(9 * MIN), ..t.clone() }), Some(9 * MIN), "by the tests it runs, as they stand now");
    assert_eq!(usual(&half, &Ticket { lasts: Some(9 * MIN), ..t.clone() }), Some(2 * MIN), "the line's own reckoning by words is not better than this one");
    assert_eq!(usual(&half, &Ticket { play: true, ..t }), None, "the owner's own game: until they close it");
}

#[test]
fn a_turn_that_tells_no_time_goes_by_those_before_it_or_is_not_told() {
    let all = [done("sea", "Waves", 10 * MIN), done("sea", "Waves", 30 * MIN), done("sea", "Waves", 20 * MIN), done("land", "Hills", 5 * MIN)];
    assert_eq!(usual(&all, &of("sea", "Waves")), Some(20 * MIN), "the middle one of its last three for the same thing");
    let new = usual(&all, &of("sky", "Clouds")).expect("by its kind");
    assert_eq!(new, 20 * MIN, "a session never seen: the middle one of everybody's, of that kind");
    assert_eq!(usual(&all, &Ticket { kind: "build".into(), ..of("sky", "Clouds") }), None);
    assert_eq!(usual(&[], &of("sea", "Waves")), None);
}

#[test]
fn a_turn_past_its_time_is_not_about_to_end() {
    let t = of("sea", "Waves: three minutes");
    let left = |now: i64| over(&[], &t, now * MIN).map(|at| at / 1000 - now * 60);
    assert_eq!([0, 1, 3, 5].map(left), [Some(180), Some(120), Some(81), Some(135)]);
    // In all, as its card has it: more each time it is passed, and never reached by one that runs.
    assert_eq!([0, 179, 180, 260, 262, 500].map(|ran| in_all(3 * MIN, ran * 1000) / 1000), [180, 180, 261, 261, 378, 548]);
}

/// How far off the guesses are, each of the turns kept so far guessed by those before it alone; run by hand, it checks nothing:
/// `STARGATE_TURNS=<folder> cargo test -p overview --test guess -- --ignored --nocapture`.
#[test]
#[ignore = "reads this computer's own turns"]
fn how_far_off_the_guesses_were() {
    let Some(dir) = std::env::var_os("STARGATE_TURNS") else { return };
    let read = |v: &serde_json::Value| {
        let [who, what, purpose, kind] = ["who", "what", "purpose", "kind"].map(|k| text(v, k));
        let ticket = Ticket { who, what, purpose, kind, timing: yes(v, "timing"), kept: yes(v, "kept"), play: yes(v, "play"), started: whole(v, "started"), ..Ticket::default() };
        Done { ticket, ended: whole(v, "ended").unwrap_or(0), good: whole(v, "code") == Some(0), load: None }
    };
    let mut all: Vec<Done> = lines(&std::path::Path::new(&dir).join("done.jsonl")).iter().map(read).collect();
    all.sort_by_key(|d| d.ended);
    let (mut told, mut third, mut twice, mut of) = (0, 0, 0, 0);
    let begun = std::time::Instant::now();
    for (k, d) in all.iter().enumerate().skip(100).filter(|(_, d)| d.good && !d.ticket.play) {
        let from = d.ticket.started.unwrap_or(d.ended);
        let before: Vec<Done> = all[k.saturating_sub(400)..k].iter().filter(|b| b.ended <= from).cloned().collect();
        of += 1;
        if let Some(ms) = usual(&before, &d.ticket) {
            let off = ((d.ended - from).max(1) as f64 / ms as f64).ln().abs();
            told += 1;
            third += usize::from(off <= (4.0f64 / 3.0).ln());
            twice += usize::from(off <= 2.0f64.ln());
        }
    }
    println!("{of} turns: {told} guessed, {third} within a third, {twice} within twice; {} ms", begun.elapsed().as_millis());
}

/// How far off the times of the line were: at each third minute kept, those that ran, waited and were done then, each start foreseen beside the one that came;
/// run by hand, it checks nothing: a line each, minutes told, minutes waited, its place, how many waited, what ran, its kind.
#[test]
#[ignore = "reads this computer's own turns"]
fn how_far_off_the_line_was() {
    let (Some(dir), Some(to)) = (std::env::var_os("STARGATE_TURNS"), std::env::var_os("LINE_TO")) else { return };
    let mut all: Vec<(Done, Mode)> = lines(&std::path::Path::new(&dir).join("done.jsonl")).iter().map(|v| {
        let [who, what, purpose, kind, id] = ["who", "what", "purpose", "kind", "asked"].map(|k| text(v, k));
        let ticket = Ticket {
            id, who, what, purpose, kind, timing: yes(v, "timing"), kept: yes(v, "kept"), play: yes(v, "play"), first: yes(v, "first"), brief: yes(v, "brief"), asked: whole(v, "asked").unwrap_or(0), started: whole(v, "started"), ..Ticket::default()
        };
        let mode = match text(v, "mode").as_str() { "slow" => Mode::Slower, "normal" => Mode::Slow, _ => Mode::Normal };
        (Done { ticket, ended: whole(v, "ended").unwrap_or(0), good: whole(v, "code") == Some(0), load: None }, mode)
    }).collect();
    all.sort_by_key(|d| d.0.ended);
    let mut out = String::new();
    let (first, last) = (all[100].0.ended, all[all.len() - 1].0.ended);
    let mut now = first;
    while now < last {
        let k = all.partition_point(|d| d.0.ended <= now);
        let done: Vec<Done> = all[k.saturating_sub(400)..k].iter().map(|d| d.0.clone()).collect();
        let on = &all[k..(k + 80).min(all.len())];
        let began = |d: &Done| d.ticket.started.unwrap_or(d.ended);
        // (One that runs was not known to keep its copy open yet.)
        let running: Vec<Ticket> = on.iter().filter(|d| began(&d.0) <= now).map(|d| d.0.ticket.clone()).collect();
        let waits: Vec<Ticket> = on.iter().filter(|d| d.0.ticket.asked <= now && began(&d.0) > now).map(|d| Ticket { started: None, ..d.0.ticket.clone() }).collect();
        let mode = on.iter().find(|d| began(&d.0) <= now).map_or(Mode::Normal, |d| d.1);
        let both: Vec<Ticket> = running.iter().chain(&waits).cloned().collect();
        let next = queue(&both, now, mode);
        for (at, (t, start)) in next.iter().zip(starts(&running, &next, &done, now, mode)).enumerate() {
            let came = on.iter().find(|d| d.0.ticket.asked == t.asked && d.0.ticket.who == t.who).map_or(now, |d| began(&d.0));
            let min = |ms: i64| ms as f64 / MIN as f64;
            out += &format!("{now},{},{:.2},{at},{},{},{},{},{mode:?},{}\n", start.map_or(-1.0, |s| min(s - now)), min(came - now), next.len(), running.len(), t.kind, t.timing, min(now - t.asked));
        }
        now += 3 * MIN;
    }
    std::fs::write(to, out).expect("written");
}

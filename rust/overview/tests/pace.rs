//! How freely the sessions are to use the plan (docs/workflow/13-the-plans-pace.md): it follows what a day may take, neither comes and goes nor waits where the plan runs out.
use overview::clock::{DAY, HOUR};
use overview::read::turns::{Level, Pace, Reading, pace};
use overview::view::order::{One, waits};
use overview::view::pace::{Today, lands, level, turned};
use overview::view::week::weight;

const NOW: i64 = 1_798_000_000_000;

fn was(level: Level, since: i64) -> Option<Pace> {
    Some(Pace { level, since, ..Pace::default() })
}

#[test]
fn a_level_has_a_margin_before_it_goes_back() {
    let of = |times, was: Option<Pace>| level(times, was.as_ref(), NOW);
    assert_eq!([of(1.5, None), of(1.0, None), of(0.7, None)], [Level::More, Level::Usual, Level::Save]);
    let long = NOW - 3 * HOUR;
    assert_eq!([of(1.15, was(Level::More, long)), of(1.05, was(Level::More, long)), of(1.15, was(Level::Usual, long))], [Level::More, Level::Usual, Level::Usual]);
    assert_eq!([of(0.85, was(Level::Save, long)), of(0.95, was(Level::Save, long))], [Level::Save; 2]);
    assert_eq!([of(1.0, was(Level::Save, NOW - HOUR / 2)), of(1.0, was(Level::More, NOW - HOUR / 2))], [Level::Save, Level::Usual], "an hour at least, but for a tighter one");
    assert_eq!(
        [of(0.6, None), of(0.7, was(Level::Tight, long)), of(0.8, was(Level::Tight, long)), of(1.0, was(Level::Save, long))],
        [Level::Tight, Level::Tight, Level::Save, Level::Usual]
    );
    assert_eq!(of(1.5, was(Level::Land, NOW - HOUR / 2)), Level::More, "a week begun anew holds nothing of the landing");
}

#[test]
fn it_turns_when_two_figures_of_the_app_say_so_and_at_once_for_a_tight_one() {
    let mut p = Pace { level: Level::Usual, ..Pace::default() };
    let of = |new, p: &Pace, told| turned(new, Some(p), told);
    assert_eq!(turned(Level::Save, None, 5), (Level::Save, None));
    assert_eq!(of(Level::Save, &p, 5), (Level::Usual, Some((Level::Save, 5))));
    p.asks = Some((Level::Save, 5));
    assert_eq!(of(Level::Save, &p, 5), (Level::Usual, p.asks), "the same figures, reckoned again");
    assert_eq!(of(Level::Usual, &p, 6), (Level::Usual, None), "taken back");
    assert_eq!(of(Level::More, &p, 6), (Level::Usual, Some((Level::More, 6))), "the other way");
    assert_eq!(of(Level::Save, &p, 6), (Level::Save, None));
    assert_eq!([of(Level::Tight, &p, 5).0, of(Level::Land, &p, 5).0], [Level::Tight, Level::Land]);
    p.level = Level::Land;
    assert_eq!(of(Level::Save, &p, 5), (Level::Save, None));
}

#[test]
fn it_lands_near_the_end_and_goes_on_only_past_five_hours() {
    let landed = was(Level::Land, 0);
    assert!(lands(97.0, 1.0, None) && !lands(96.9, 16.0, None));
    assert!(lands(95.0, 41.0, None) && !lands(95.0, 39.0, None), "three hours at 40 a day are 5");
    assert!(lands(95.0, 25.0, landed.as_ref()) && !lands(95.0, 23.0, landed.as_ref()));
}

#[test]
fn a_day_has_its_part_of_the_plan_and_frees_it_as_it_goes() {
    let days = |a: i64, b: i64| (b - a) as f64 / DAY as f64;
    let midnight = NOW.div_euclid(DAY) * DAY;
    let day = Today::of(midnight, (midnight - 5 * DAY, midnight + 2 * DAY), days, |_| 28.0);
    assert_eq!((day.from, day.till, day.all), (midnight, midnight + DAY, 14.0));
    assert_eq!([0, 12, 18, 24].map(|h| day.room(midnight + h * HOUR, days)), [3.5, 10.5, 14.0, 14.0], "six hours ahead of its time");
    // The day the week starts again: till then all that is left, then its own part.
    let last = Today::of(midnight, (midnight + 5 * HOUR - 7 * DAY, midnight + 5 * HOUR), days, |_| 3.0);
    assert!(last.till == midnight + 5 * HOUR && (last.all - 3.0).abs() < 1e-9);
    let first = Today::of(midnight, (midnight + 5 * HOUR, midnight + 5 * HOUR + 7 * DAY), days, |from| if from == midnight + 5 * HOUR { 98.0 } else { 0.0 });
    assert!((first.all - 98.0 * 19.0 / 168.0).abs() < 1e-9);
}

/// The first of the owner's order go on, as many as there is room for; those after one that waits wait too.
#[test]
fn the_first_of_the_order_go_on_and_none_comes_and_goes() {
    let one = |live, claim, went| One { live, claim, went };
    let all = [one(true, 4.0, true), one(true, 4.0, true), one(true, 4.0, true), one(true, 1.0, true)];
    assert_eq!(waits(20.0, &all), [false; 4], "room for all");
    assert_eq!(waits(7.0, &all), [false, false, true, true], "one that went goes on while there is any");
    assert_eq!(waits(-3.0, &all), [false, true, true, true], "the first always does");
    let back = [one(true, 4.0, true), one(true, 4.0, false), one(true, 1.0, false)];
    assert_eq!(waits(7.0, &back), [false, true, true], "one that waited goes once all it takes has room, and nobody before it");
    assert_eq!(waits(9.0, &back), [false; 3]);
    let rests = [one(false, 4.0, true), one(true, 4.0, true), one(false, 4.0, true), one(true, 4.0, true)];
    assert_eq!(waits(8.5, &rests), [false; 4], "one at rest takes no room");
    assert_eq!(waits(3.0, &rests), [false, false, true, true]);
}

/// What counts half for a time (Claude's holiday of 2026) makes shorter days of the plan.
#[test]
fn the_days_of_an_offer_count_half() {
    let ends = 1_799_020_800_000;
    assert_eq!([weight(ends - DAY, ends), weight(ends, ends + DAY), weight(ends - DAY, ends + DAY)], [0.5, 1.0, 1.5]);
    let week = ends - 20 * HOUR;
    assert!((weight(week, week + 7 * DAY) - (7.0 - 10.0 / 24.0)).abs() < 1e-9, "the week that began twenty hours before its end");
}

#[test]
fn it_is_written_for_the_sessions_hook_and_read_again() {
    let dir = std::env::temp_dir().join(format!("pace-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("made");
    let one = Pace {
        level: Level::More,
        since: 5,
        at: 9,
        figures: [46, 81, 99, 13, 19],
        times: 146,
        asks: Some((Level::Usual, 7)),
        half: Some(3),
        waits: Some(vec!["a-1".into()]),
    };
    pace(&dir, &one).expect("written");
    assert_eq!(Reading::default().read(&dir, NOW).pace, Some(one.clone()));
    let kept =
        r#"{"asked":7,"asks":"usual","at":9,"day":13,"ends":81,"goal":99,"half":3,"level":"more","may":19,"since":5,"times":146,"used":46,"waits":["a-1"]}"#;
    assert_eq!(std::fs::read_to_string(dir.join("pace.json")).expect("kept"), kept);
    let two = Pace { asks: None, half: None, waits: None, ..one };
    pace(&dir, &two).expect("written");
    assert_eq!(Reading::default().read(&dir, NOW).pace, Some(two));
    std::fs::remove_dir_all(&dir).ok();
}

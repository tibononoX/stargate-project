//! How freely the sessions are to use the plan (docs/workflow/13-the-plans-pace.md): it follows what a day may take, neither comes and goes nor waits where the plan runs out.
use std::collections::BTreeMap;

use overview::clock::{DAY, HOUR};
use overview::read::turns::{Level, Pace, Reading, pace};
use overview::view::pace::{Today, lands, level, shares, turned};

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
fn a_day_s_plan_is_shared_by_what_each_took_twice_for_a_favoured_one() {
    let midnight = NOW.div_euclid(DAY) * DAY;
    let day = Today::of(midnight, (midnight - 5 * DAY, midnight + 2 * DAY), |_| 28.0);
    assert_eq!((day.from, day.till, day.all), (midnight, midnight + DAY, 14.0));
    // The day the week starts again: till then all that is left, then its own part.
    let last = Today::of(midnight, (midnight + 5 * HOUR - 7 * DAY, midnight + 5 * HOUR), |_| 3.0);
    assert_eq!((last.till, last.all), (midnight + 5 * HOUR, 3.0));
    let first = Today::of(midnight, (midnight + 5 * HOUR, midnight + 5 * HOUR + 7 * DAY), |from| if from == midnight + 5 * HOUR { 98.0 } else { 0.0 });
    assert!((first.all - 98.0 * 19.0 / 168.0).abs() < 1e-9);

    let took = BTreeMap::from([("a", 60.0), ("b", 30.0), ("c", 0.0)]);
    let (of, another) = shares(10.5, &took, |_| false);
    assert_eq!([of["a"], of["b"], of["c"], another], [6.0, 3.0, 1.5, 1.5], "a small one as half of the mean");
    let (of, _) = shares(13.5, &took, |who| who == "b");
    assert_eq!([of["a"], of["b"], of["c"]], [6.0, 6.0, 1.5]);
    assert_eq!(shares(10.0, &BTreeMap::new(), |_| false), (BTreeMap::new(), 0.0));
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
        from: 3,
        shares: vec![("a-1".into(), [15, 9])],
        another: 4,
    };
    pace(&dir, &one).expect("written");
    assert_eq!(Reading::default().read(&dir, NOW).pace, Some(one.clone()));
    let kept =
        r#"{"another":4,"asked":7,"asks":"usual","at":9,"day":13,"ends":81,"from":3,"goal":99,"level":"more","may":19,"shares":{"a-1":[15,9]},"since":5,"times":146,"used":46}"#;
    assert_eq!(std::fs::read_to_string(dir.join("pace.json")).expect("kept"), kept);
    let two = Pace { asks: None, ..one };
    pace(&dir, &two).expect("written");
    assert_eq!(Reading::default().read(&dir, NOW).pace, Some(two));
    std::fs::remove_dir_all(&dir).ok();
}

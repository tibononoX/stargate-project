//! Which sessions go on when the plan has not enough for all (the owner, 2026-12-30: "Build all three").
use overview::clock::DAY;
use overview::pages::Asked;
use overview::read::told::Limit;
use overview::read::tokens::{Of, Spent};
use overview::read::turns::{Level, Pace};
use overview::view::order::{Stands, first};
use overview::view::week::{Week, week};

use super::*;

/// The week that began twenty hours before what is used counts whole again (Monday 2027-01-04, 01:00 in Paris).
const WHOLE: i64 = 1_799_020_800_000;
const BEGAN: i64 = WHOLE - 20 * HOUR;

/// Four sessions at work at `now`, each hour of the two days before it `dollars` by each of them; the plan told an hour ago at `used`.
fn worked(now: i64, dollars: f64, used: f64) -> All {
    let mut all = All::made();
    let one = |id: &str, title: &str| session(id, title, now, record(Vec::new(), None, false));
    all.sessions = vec![one("a", "Sea waves"), one("b", "Plants"), one("c", "Load time"), one("m", "Tool - Merging")];
    all.turns.running.clear();
    for s in all.sessions.clone() {
        let who = format!("r{}", s.id);
        all.tokens.names.insert(who.clone(), s.title.clone());
        // (Written at 20 dollars a million.)
        let spent = Spent { written: (dollars * 50_000.0) as i64, answers: 1, ..Spent::default() };
        for k in 1..=48 {
            all.tokens.by.insert(Of { hour: now - k * HOUR, who: who.clone(), model: "claude-opus-5-6".into(), ..Of::default() }, spent);
        }
    }
    let told = |at: i64, used: f64| Limit { at, of: String::new(), used, resets: BEGAN + 7 * DAY };
    all.told.limits = vec![told(now, used)];
    // (54 dollars a percent while it counts half, 27 after.)
    let since = |at: i64| (BEGAN.max(now - 47 * HOUR)..at).step_by(HOUR as usize).map(|h| 4.0 * dollars / if h < WHOLE { 54.0 } else { 27.0 }).sum::<f64>();
    all.told.readings = (0..48).map(|k| now - k * HOUR).filter(|at| *at >= BEGAN).rev().map(|at| told(at, used - since(now) + since(at))).collect();
    all.told.goal = Some(100);
    all.told.order = ["b", "a", "c"].map(String::from).to_vec();
    all
}
fn of(all: &All, now: i64) -> Week {
    week(&all.read(None), Clock::default(), now).expect("told")
}

#[test]
fn while_it_counts_half_all_go_ahead_and_the_day_it_ends_the_sums_know_it() {
    let now = BEGAN + 15 * HOUR;
    let w = of(&worked(now, 8.0, 15.0 * 32.0 / 54.0), now);
    let pace = w.pace.expect("known");
    assert_eq!((pace.level, pace.half, pace.waits), (Level::More, Some(WHOLE), None));
    assert!(w.resets.contains("all counts half until"), "{}", w.resets);
    // 32 dollars an hour are 28 % a day from Monday on: where that leads is told on Sunday already.
    assert!((w.ends - (15.0 * 32.0 / 54.0 + 5.0 * 32.0 / 54.0 + 148.0 * 32.0 / 27.0)).abs() < 1.0, "{}", w.ends);
    // An hour after it, all counts whole, though nearly all it is reckoned by was at half.
    let now = WHOLE + HOUR;
    let w = of(&worked(now, 8.0, 13.0), now);
    let pace = w.pace.expect("known");
    assert_eq!((pace.level, pace.half), (Level::Tight, None));
    assert!((w.ends - (13.0 + 147.0 * 32.0 / 27.0)).abs() < 2.0, "{}", w.ends);
    assert!(!w.resets.contains("half"));
}

#[test]
fn the_first_of_the_owner_s_order_go_on_as_many_as_the_plan_has_room_for() {
    let now = WHOLE + 11 * HOUR;
    let mut all = worked(now, 8.0, 24.0);
    // (12 to 13 % a day, 7 of a day's 28 each: six hours of the merging and of the first are 3.6 of the 6.3 to 9.4 there is.)
    let gone = 12.0 * 32.0 / 27.0;
    let w = of(&all, now);
    let stands = |w: &Week| w.order.iter().map(|p| (p.id.clone(), p.stands)).collect::<Vec<_>>();
    let is = |all: [(&str, Stands); 4]| all.map(|(id, s)| (id.to_string(), s)).to_vec();
    assert!(gone > 12.0, "today's part is gone");
    assert_eq!(stands(&w), is([("m", Stands::Always), ("b", Stands::Goes), ("a", Stands::Waits), ("c", Stands::Waits)]));
    assert_eq!(w.pace.expect("known").waits, Some(vec!["ra".to_string(), "rc".to_string()]));
    // Enough for all: nobody waits, and nothing is said of an order.
    all.told.limits[0].used = 0.0;
    let quiet = worked(now, 1.0, 5.0);
    assert_eq!(of(&quiet, now).pace.expect("known").waits, None);
    // One that stopped and waits says so; with no order of the owner's, the ones that cost the most are first, and it is kept.
    all.turns.pace = Some(Pace { waits: Some(vec!["ra".into()]), ..Pace::default() });
    all.turns.awaits = vec!["ra".into()];
    all.sessions[0].record = record(steps(&[At::Done, At::Ahead]), None, true);
    assert_eq!(all.view(now).sessions.iter().find(|s| s.id == "a").expect("it").tag, "Waits for the plan");
    assert_eq!(first(&all.read(None), now), Vec::<String>::new());
    all.told.order.clear();
    all.tokens.by.insert(Of { hour: now - HOUR, who: "rc".into(), model: "claude-opus-5-6".into(), effort: "high".into(), ..Of::default() }, Spent { written: 1_000_000, ..Spent::default() });
    assert_eq!(first(&all.read(None), now), ["c", "b", "a"]);
}

/// Listed in that order, one is dragged to its place; the two that always go on have none.
#[test]
fn a_session_is_dragged_to_its_place_in_the_order() {
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let now = WHOLE + 11 * HOUR;
    let all = worked(now, 8.0, 24.0);
    let mut shown = Shown { page: Page::Sessions, ordered: true, ..Shown::default() };
    let mut time = 0.0;
    let mut go = |shown: &mut Shown, events: Vec<egui::Event>| {
        time += 0.5;
        let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1760.0, 990.0))), events, time: Some(time), ..RawInput::default() };
        let v = all.view(now);
        let _ = ctx.run_ui(raw, |ui| pages::draw(ui, &v, shown, false));
    };
    let button = |at: Pos2, pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    // Where each is: by a click on it, no lower than the last (a click beside them all leaves the one shown first).
    let mut rows: BTreeMap<String, f32> = BTreeMap::new();
    for k in 0..26 {
        let at = Pos2::new(300.0, 100.0 + 10.0 * k as f32);
        go(&mut shown, vec![egui::Event::PointerMoved(at)]);
        go(&mut shown, vec![button(at, true)]);
        shown.session = None;
        go(&mut shown, vec![button(at, false)]);
        rows.insert(shown.session.clone().expect("one"), at.y);
    }
    assert!(rows["m"] < rows["b"] && rows["b"] < rows["a"] && rows["a"] < rows["c"], "{rows:?}");
    let mut dragged = |from: f32, to: f32| {
        shown.asked.clear();
        let at = |y: f32| Pos2::new(300.0, y);
        go(&mut shown, vec![egui::Event::PointerMoved(at(from))]);
        go(&mut shown, vec![button(at(from), true)]);
        for k in 1..=4 {
            go(&mut shown, vec![egui::Event::PointerMoved(at(from + (to - from) * k as f32 / 4.0))]);
        }
        go(&mut shown, vec![button(at(to), false)]);
        std::mem::take(&mut shown.asked)
    };
    let order = |ids: [&str; 3]| vec![Asked::Rank(ids.map(String::from).to_vec())];
    // (Each at the last height that met it, its foot.)
    assert_eq!(dragged(rows["c"] - 20.0, rows["b"] - 45.0), order(["c", "b", "a"]), "to the top, after the one that always goes on");
    assert_eq!(dragged(rows["b"], rows["c"]), order(["a", "c", "b"]), "to the end");
    assert_eq!(dragged(rows["m"], rows["c"]), [], "that one is not moved");
}

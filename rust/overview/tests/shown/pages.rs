//! The pages of the turns, the plans and the telemetry (the owner, 2026-12-25: "rethink the Turns, Plans and Telemetry tab to improve the UX"): each says first
//! what is asked of it, and the rest is a click away.
use overview::read::plans::Category;
use overview::read::told::{Under, WHOLE};
use overview::view::{Slot, places};

use super::*;

/// A turn that begins or ends moves no other: each keeps its place until it is over, and the next takes the first that is free.
#[test]
fn a_turn_keeps_its_place_until_it_is_over() {
    let slot = |since: i64| Slot { job: Job::Build, heavy: false, who: format!("w{since}"), doing: String::new(), tip: overview::view::tips::Tip::default(), way: None, since, usual: None, timing: false, kept: false, play: false };
    let mut kept = Vec::new();
    let mut now = |running: &[i64]| {
        kept = places(&kept, &running.iter().map(|s| slot(*s)).collect::<Vec<_>>(), 3);
        kept.iter().map(|p| p.as_ref().map_or(0, |p| p.0)).collect::<Vec<_>>()
    };
    assert_eq!(now(&[]), [0, 0, 0]);
    assert_eq!(now(&[1, 2]), [1, 2, 0]);
    assert_eq!(now(&[2]), [0, 2, 0], "the first is over, the second stays where it is");
    assert_eq!(now(&[2, 3, 4]), [3, 2, 4]);
    assert_eq!(now(&[2, 3, 4, 5]), [3, 2, 4, 5], "one too many, opened by hand, is still told");
    assert_eq!(now(&[4]), [0, 0, 4]);
    // Two of the same moment are two.
    let mut twin = slot(7);
    twin.who = "another".into();
    assert_eq!(places(&[], &[slot(7), twin], 3).iter().flatten().count(), 2);
}

/// What is told of one in line is enough to draw it: since when, when it should start, for how long.
#[test]
fn one_in_line_tells_how_long_it_should_take() {
    let mut all = All::made();
    let of = |id: &str, purpose: &str| Ticket { id: id.into(), who: id.into(), purpose: purpose.into(), kind: "build".into(), asked: NOW - 5 * MINUTE, ..Ticket::default() };
    all.turns.next = vec![of("x", "The game, 4 min"), of("y", "")];
    let v = all.view(NOW);
    assert_eq!(v.next.iter().map(|n| (n.since, n.long)).collect::<Vec<_>>(), [(Some(NOW - 5 * MINUTE), Some(4 * MINUTE)), (Some(NOW - 5 * MINUTE), None)]);
}

/// Held by the mouse, one in line is let go where the owner wants it (2026-12-25: "drag and drop the next in lines to rearrange them manually").
#[test]
fn one_in_line_is_dragged_to_its_place() {
    let mut all = All::made();
    all.turns.next = ["b", "c", "d"].map(|id| Ticket { id: id.into(), who: id.into(), asked: NOW, ..Ticket::default() }).into();
    let v = all.view(NOW);
    let begin = Shown { page: Page::Turns, ..Shown::default() };
    // Where the rows are, by their buttons.
    let on = |id: &str| (40..100).map(|k| 10 * k).find(|y| clicks(&v, &begin, 1565.0, y / 10..y / 10 + 1)[0].asked.contains(&pages::Asked::First(id.into()))).expect("its button") as f32;
    let [c, d] = [on("c"), on("d")];
    let row = d - c;
    let dragged = |from: f32, to: f32| {
        let (ctx, mut shown) = (egui::Context::default(), begin.clone());
        ui::look::set(&ctx);
        let size = [2560.0, 1440.0];
        let ppp = ui::look::pixels_per_point(size.map(|s| s as u32));
        let at = |y: f32| Pos2::new(700.0, y) / ppp;
        let button = |y: f32, pressed| egui::Event::PointerButton { pos: at(y), button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        let events = [egui::Event::PointerMoved(at(from)), button(from, true), egui::Event::PointerMoved(at((from + to) / 2.0)), egui::Event::PointerMoved(at(to)), button(to, false)];
        for (k, event) in events.into_iter().enumerate() {
            let mut raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(size[0], size[1]) / ppp)), time: Some(0.4 * k as f64), ..RawInput::default() };
            raw.events.push(event);
            raw.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(ppp);
            let _ = ctx.run_ui(raw, |ui| pages::draw(ui, &v, &mut shown, true));
        }
        shown.asked
    };
    let order = |ids: &[&str]| vec![pages::Asked::Order(ids.iter().map(|s| s.to_string()).collect())];
    assert_eq!(dragged(d, c - 1.5 * row), order(&["d"]), "to the top");
    assert_eq!(dragged(c - row, d + row), order(&["c", "d", "b"]), "to the end: those it passed stay before it");
    assert_eq!(dragged(c, c + 0.2 * row), [], "let go where it was");
}

pub(super) fn clicks(v: &View, from: &Shown, x: f32, down: std::ops::Range<usize>) -> Vec<Shown> {
    let (ctx, mut time) = (egui::Context::default(), 0.0);
    ui::look::set(&ctx);
    down.map(|k| {
        let mut shown = from.clone();
        click(&ctx, v, &mut shown, true, Pos2::new(x, 10.0 * k as f32), &mut time);
        shown
    })
    .collect()
}

/// Plans of two categories, and one finished before.
fn planned() -> View {
    let mut all = All::made();
    let plan = |name: &str, under: Under, phases: Vec<Phase>| Plan { name: name.into(), under, phases, ..Plan::default() };
    all.told.plans.clear();
    all.trunk.categories = (1..=2).map(|n| Category { n, name: format!("Part {n}"), line: "What it is.".into() }).collect();
    let reefs = vec![phase(1, &[At::Done]), phase(2, &[At::Ahead]), phase(3, &[At::Now]), phase(4, &[At::Ahead])];
    let of = Under::Category;
    all.trunk.plans = vec![plan("Reefs", of(1), reefs), plan("Kelp", of(2), vec![phase(1, &[At::Ahead])]), plan("Shells", of(1), vec![phase(1, &[At::Done])]), plan("Sand", Under::Before, vec![phase(1, &[At::Done])])];
    all.view(NOW)
}
const SCREEN: [f32; 2] = [2560.0, 1440.0];
/// The page as it stands after what is done to it: every text of it that is seen, and its middle, in pixels.
fn after(ctx: &egui::Context, v: &View, shown: &mut Shown, done: &[egui::Event]) -> Vec<(String, Pos2)> {
    let ppp = ui::look::pixels_per_point(SCREEN.map(|s| s as u32));
    let mut out = Vec::new();
    for events in [done, &[], &[]] {
        let mut raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(SCREEN[0], SCREEN[1]) / ppp)), events: events.to_vec(), ..RawInput::default() };
        raw.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(ppp);
        out.clear();
        for s in ctx.run_ui(raw, |ui| pages::draw(ui, v, shown, true)).shapes {
            texts(&s.shape, s.clip_rect, ppp, &mut out);
        }
    }
    out
}
fn texts(s: &egui::Shape, within: Rect, ppp: f32, out: &mut Vec<(String, Pos2)>) {
    match s {
        egui::Shape::Vec(more) => more.iter().for_each(|s| texts(s, within, ppp, out)),
        egui::Shape::Text(t) => {
            let c = t.pos + t.galley.rect.center().to_vec2();
            if within.contains(c) {
                out.push((t.galley.text().to_string(), c * ppp));
            }
        }
        _ => {}
    }
}
/// The page with that text clicked, the first drawn of those from `x` pixels on.
fn pressed(v: &View, from: &Shown, text: &str, x: f32) -> Shown {
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let mut shown = from.clone();
    let at = after(&ctx, v, &mut shown, &[]).into_iter().find(|(t, c)| t == text && c.x > x).unwrap_or_else(|| panic!("{text} is not on the page of {:?}, {:?}", from.plan, from.phase)).1;
    click(&ctx, v, &mut shown, true, at, &mut 1.0);
    shown
}
fn on(plan: Option<&str>, phase: Option<usize>) -> Shown {
    Shown { page: Page::Plans, plan: plan.map(String::from), phase, ..Shown::default() }
}
fn opened(s: &Shown) -> (Page, Option<&str>, Option<usize>) {
    (s.page, s.plan.as_deref(), s.phase)
}
/// Past the list at the left, pixels.
const PAST: f32 = 800.0;

/// The owner, 2026-12-27: "navigation in plans can be a bit confusing": every plan is at the left whatever is opened, in the same place, and opens there.
#[test]
fn every_plan_is_a_click_away_wherever_one_is() {
    let v = planned();
    let from = [on(None, None), on(Some(WHOLE), Some(0)), on(Some(WHOLE), Some(1)), on(Some("Reefs"), None), on(Some("Reefs"), Some(1)), on(Some("Kelp"), Some(0)), on(Some("Sand"), None), on(Some("One since gone"), Some(7))];
    let listed = |s: &Shown| {
        let ctx = egui::Context::default();
        ui::look::set(&ctx);
        let all = after(&ctx, &v, &mut s.clone(), &[]);
        let names = ["Finishing the game", "1. Part 1", "Reefs", "Shells", "2. Part 2", "Kelp", "Finished before", "Sand"];
        names.map(|n| all.iter().find(|(t, c)| t == n && c.x < PAST).unwrap_or_else(|| panic!("{n} is at the left of {:?}", opened(s))).1.y.round())
    };
    let first = listed(&from[0]);
    assert!(first.is_sorted(), "by their categories: {first:?}");
    for s in &from {
        assert_eq!(listed(s), first, "nothing at the left moves: {:?}", opened(s));
        for name in ["Reefs", "Shells", "Kelp", "Sand"].into_iter().filter(|n| s.plan.as_deref() != Some(n)) {
            assert_eq!(opened(&pressed(&v, s, name, 0.0)), (Page::Plans, Some(name), None));
        }
        assert_eq!(opened(&pressed(&v, s, "2. Part 2", 0.0)), (Page::Plans, Some(WHOLE), Some(1)));
        assert_eq!(opened(&pressed(&v, s, "Finishing the game", 0.0)), (Page::Plans, None, None));
    }
}

/// The front: a card for each plan with something left, those in hand first; a phase on it opens the plan at that phase. A category has its own alone, done too.
#[test]
fn the_plans_open_on_what_is_in_hand() {
    let v = planned();
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let said = |s: Shown| after(&ctx, &v, &mut s.clone(), &[]).into_iter().filter(|(_, c)| c.x > PAST && c.y > 110.0).map(|(t, _)| t).collect::<Vec<_>>();
    let front = said(on(None, None));
    let place = |t: &str| front.iter().position(|o| o == t);
    assert!(place("IN HAND: 1") < place("Reefs") && place("Reefs") < place("NOT IN HAND NOW: 1") && place("NOT IN HAND NOW: 1") < place("Kelp"), "{front:?}");
    assert_eq!((place("Shells"), place("Sand"), place("Phase 3").is_some(), place("Phase 2").is_some(), place("Phase 4")), (None, None, true, true, None), "what is in hand, and what comes next");
    let of = said(on(Some(WHOLE), Some(0)));
    assert!(["Reefs", "Shells", "DONE: 1"].iter().all(|t| of.iter().any(|o| o == t)) && !of.iter().any(|o| o == "Kelp"), "{of:?}");
    assert_eq!(opened(&pressed(&v, &on(None, None), "Phase 3", PAST)), (Page::Plans, Some("Reefs"), Some(2)));
    assert_eq!(opened(&pressed(&v, &on(None, None), "Kelp", PAST)), (Page::Plans, Some("Kelp"), None));
}

/// A plan opened: what is in hand first, and picked; the arrows go down the phases as they are listed; the line on top, or Escape, leads back.
#[test]
fn a_plan_opened_says_where_it_is_and_what_is_in_hand_of_it() {
    let v = planned();
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let mut shown = on(Some("Reefs"), None);
    let all = after(&ctx, &v, &mut shown, &[]);
    let y = |t: &str| all.iter().find(|(o, c)| o == t && c.x > PAST).unwrap_or_else(|| panic!("{t}: {all:?}")).1.y;
    let down = ["In hand: 1", "Phase 3", "Still ahead: 2", "Phase 2", "Phase 4", "Done: 1", "Phase 1"].map(y);
    assert!(down.is_sorted_by(|a, b| a < b), "{down:?}");
    assert_eq!(all.iter().filter(|(t, _)| t == "Phase 3").count(), 2, "in the list, and whole beside it");
    let press = |key: egui::Key, shown: &mut Shown| {
        after(&ctx, &v, shown, &[egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }]);
        shown.phase
    };
    use egui::Key::{ArrowDown, ArrowUp, Escape};
    assert_eq!([ArrowDown, ArrowDown, ArrowDown, ArrowDown, ArrowUp].map(|k| press(k, &mut shown)), [Some(1), Some(3), Some(0), Some(0), Some(3)]);
    assert_eq!((press(Escape, &mut shown), opened(&shown), shown.asked.len()), (None, (Page::Plans, None, None), 0), "back to all of them, the window still there");
    press(Escape, &mut shown);
    assert_eq!(shown.asked, [pages::Asked::PutAway]);
    let within = on(Some("Reefs"), Some(1));
    assert_eq!(opened(&pressed(&v, &within, "1. Part 1", PAST)), (Page::Plans, Some(WHOLE), Some(0)));
    assert_eq!(opened(&pressed(&v, &within, "All plans", PAST)), (Page::Plans, None, None));
    assert_eq!(opened(&pressed(&v, &within, "Phase 1", PAST)), (Page::Plans, Some("Reefs"), Some(0)));
}

/// Under a plan's name, the sessions that have it: each opens its own page.
#[test]
fn a_plan_s_sessions_are_a_click_away() {
    let v = All::made().view(NOW);
    let hands = &v.plans.iter().find(|p| p.plan.name == "Now").expect("made").hands;
    assert!(!hands.is_empty());
    for h in hands {
        let shown = pressed(&v, &on(Some("Now"), None), &h.who, PAST);
        let named = v.sessions.iter().find(|s| Some(&s.id) == shown.session.as_ref()).map(|s| s.title.as_str());
        assert_eq!((shown.page, named), (Page::Sessions, v.sessions.iter().any(|s| s.title == h.who).then_some(h.who.as_str())));
    }
}

/// The telemetry opens on its summary: the owner's own play apart from the sessions' runs, every run a mark that opens it.
#[test]
fn a_run_is_opened_from_the_summary_and_the_three_views_are_a_click_away() {
    let run = |k: i64, who: &str| {
        let points = vec![Point { frames: 600.0, rate: 60.0, ..Point::default() }];
        let times = Times::of(Some(&json!([[16.7, 590], [40.0, 10]])));
        Arc::new(Run { world: format!("{k}"), tree: "a".into(), who: who.into(), path: format!("x:/{k}").into(), at: NOW - k * MINUTE, last: NOW - k * MINUTE, points, frames: 600.0, time: 10.0, times, ..Run::default() })
    };
    let mut all = All::made();
    all.runs = vec![run(1, ""), run(2, "rust-conversion"), run(3, "")];
    let v = all.view(NOW);
    let runs = v.runs.as_ref().expect("asked for");
    assert_eq!(runs.whose.each_ref().map(|g| g.as_ref().map(|g| g.runs)), [Some(1), Some(2)]);
    let begin = Shown { page: Page::Telemetry, span: runs.span, ..Shown::default() };
    // Across the chart, from the oldest; and along the three buttons.
    let (ctx, mut time) = (egui::Context::default(), 0.0);
    ui::look::set(&ctx);
    let mut across = |from: &Shown, y: f32, x: std::ops::Range<usize>| {
        let mut out: Vec<Option<String>> = x
            .map(|k| {
                let mut shown = from.clone();
                click(&ctx, &v, &mut shown, true, Pos2::new(8.0 * k as f32, y), &mut time);
                shown.run
            })
            .collect();
        out.dedup();
        out
    };
    let named = |all: &[Option<&str>]| all.iter().map(|n| n.map(String::from)).collect::<Vec<_>>();
    assert_eq!(across(&begin, 620.0, 105..150), named(&[None, Some("x:/3"), Some("x:/2"), Some("x:/1"), None]));
    let open = Shown { run: Some("x:/2".into()), ..begin };
    // (Between two of them nothing is clicked.)
    let mut buttons = across(&open, 200.0, 7..95);
    buttons.retain(|b| *b != open.run);
    buttons.dedup();
    assert_eq!(buttons, named(&[None, Some("Trends"), Some("Targets"), Some("Players")]));
}

/// Over its page's name stands how much of the game is to come live, whole, as the page itself has it; nothing once all of it is.
#[test]
fn the_game_s_name_says_how_much_is_to_come_live() {
    use overview::pages::{Page, mark};
    use overview::view::branches::Live;
    let mut v = All::made().view(NOW);
    v.tree.live = Some(Live { when: "a0.2.0, Thu 24 Dec, 13:20".into(), to_come: 191, ..Live::default() });
    let told = |v: &overview::view::View| mark(Page::Game, v);
    assert_eq!(told(&v), Some(("+191".into(), "191 to come live: not in a0.2.0, Thu 24 Dec, 13:20 yet".into())));
    v.tree.live = Some(Live::default());
    assert_eq!(told(&v), None);
    v.tree.live = None;
    assert_eq!(told(&v), None);
    v.counts.new = 12;
    assert_eq!(mark(Page::Issues, &v).map(|m| m.0), Some("9+".into()));
    assert_eq!(mark(Page::Plans, &v), None);
}

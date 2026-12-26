//! The pages of the turns, the plans and the telemetry (the owner, 2026-12-25: "rethink the Turns, Plans and Telemetry tab to improve the UX"): each says first
//! what is asked of it, and the rest is a click away.
use overview::read::plans::Category;
use overview::read::told::{Under, WHOLE};
use overview::view::{Slot, places};

use super::*;

/// A turn that begins or ends moves no other: each keeps its place until it is over, and the next takes the first that is free.
#[test]
fn a_turn_keeps_its_place_until_it_is_over() {
    let slot = |since: i64| Slot { job: Job::Build, heavy: false, who: format!("w{since}"), doing: String::new(), about: String::new(), way: None, since, usual: None, timing: false, kept: false, play: false };
    let mut kept = Vec::new();
    let mut now = |running: &[i64]| {
        kept = places(&kept, &running.iter().map(|s| slot(*s)).collect::<Vec<_>>());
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
    assert_eq!(places(&[], &[slot(7), twin]).iter().flatten().count(), 2);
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

fn clicks(v: &View, from: &Shown, x: f32, down: std::ops::Range<usize>) -> Vec<Shown> {
    let (ctx, mut time) = (egui::Context::default(), 0.0);
    ui::look::set(&ctx);
    down.map(|k| {
        let mut shown = from.clone();
        click(&ctx, v, &mut shown, true, Pos2::new(x, 10.0 * k as f32), &mut time);
        shown
    })
    .collect()
}

/// At the left the gate, then the nine categories, once each; a category opens on its plans, and what is in hand of any plan opens there, at its phase.
#[test]
fn the_plans_open_on_what_is_in_hand_and_a_category_on_its_plans() {
    let mut all = All::made();
    let plan = |name: &str, n: i64, phases: Vec<Phase>| Plan { name: name.into(), under: Under::Category(n), phases, ..Plan::default() };
    all.told.plans.clear();
    all.trunk.categories = (1..=2).map(|n| Category { n, name: format!("Part {n}"), line: "What it is.".into() }).collect();
    all.trunk.plans = vec![plan("Reefs", 1, vec![phase(1, &[At::Done]), phase(2, &[At::Now])]), plan("Kelp", 2, vec![phase(1, &[At::Ahead])]), plan("Shells", 1, vec![phase(1, &[At::Ahead])])];
    let v = all.view(NOW);
    let opened = |all: Vec<Shown>| {
        let mut out: Vec<(Option<String>, Option<usize>)> = all.into_iter().filter(|s| s.page == Page::Plans).map(|s| (s.plan, s.phase)).collect();
        out.dedup();
        out
    };
    let whole = |k| (Some(WHOLE.to_string()), Some(k));
    let begin = Shown { page: Page::Plans, plan: Some("Kelp".into()), phase: Some(0), ..Shown::default() };
    let kelp = (Some("Kelp".to_string()), Some(0));
    let left = opened(clicks(&v, &begin, 300.0, 12..80));
    let left: Vec<_> = left.into_iter().filter(|o| *o != kelp).collect();
    assert_eq!(left, [(None, None), whole(0), whole(1), (Some("New for a player".into()), None)], "from the top");
    let of = |name: &str, k: usize| (Some(name.to_string()), Some(k));
    let nothing = |o: &(Option<String>, Option<usize>)| *o != (None, None);
    let begin = Shown { page: Page::Plans, ..Shown::default() };
    assert_eq!(opened(clicks(&v, &begin, 1200.0, 12..120)).into_iter().filter(nothing).collect::<Vec<_>>(), [of("Reefs", 1)], "in hand");
    assert_eq!(opened(clicks(&v, &begin, 2100.0, 12..120)).into_iter().filter(nothing).collect::<Vec<_>>(), [of("Shells", 0), of("Kelp", 0)], "not begun, by their categories");
    // (The first category: the plan in hand of it is the one opened, its two phases under it; then the other plan.)
    let begin = Shown { page: Page::Plans, plan: Some(WHOLE.into()), phase: Some(0), ..Shown::default() };
    let within: Vec<_> = opened(clicks(&v, &begin, 1200.0, 12..120)).into_iter().filter(|o| *o != whole(0)).collect();
    assert_eq!(within, [of("Reefs", 0), of("Reefs", 1), (Some("Shells".into()), None)]);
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
    assert_eq!(buttons, named(&[None, Some("Trends"), Some("Targets")]));
}

/// Over its page's name stands how much of the game is to come live, whole, as the page itself has it; nothing once all of it is.
#[test]
fn the_game_s_name_says_how_much_is_to_come_live() {
    use overview::pages::{Page, mark};
    use overview::view::branches::Live;
    let mut v = All::made().view(NOW);
    v.tree.live = Some(Live { when: "Thu 24 Dec".into(), to_come: 191, ..Live::default() });
    let told = |v: &overview::view::View| mark(Page::Game, v);
    assert_eq!(told(&v), Some(("+191".into(), "191 to come live: not in the build of Thu 24 Dec yet".into())));
    v.tree.live = Some(Live::default());
    assert_eq!(told(&v), None);
    v.tree.live = None;
    assert_eq!(told(&v), None);
    v.counts.new = 12;
    assert_eq!(mark(Page::Issues, &v).map(|m| m.0), Some("9+".into()));
    assert_eq!(mark(Page::Plans, &v), None);
}

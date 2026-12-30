//! What is told of the game's runs, of what became faster, and of the tokens the sessions use.
use overview::read::runs::{End, Late};
use overview::view::runs::named;

use super::*;

#[test]
fn a_run_goes_on_until_it_says_nothing_more() {
    let run = |ago: i64, end: End| {
        Arc::new(Run { world: "7".into(), tree: "a".into(), at: NOW - HOUR, last: NOW - ago, end, points: vec![Point { foot: true, ..Point::default() }], ..Run::default() })
    };
    let mut all = All::made();
    all.runs = vec![run(1000, End::Well), run(60_000, End::None), run(1000, End::None), Arc::new(Run::default())];
    let v = all.view(NOW);
    let runs = v.runs.as_ref().expect("its page asks for them");
    assert_eq!(
        runs.each.iter().map(|r| (r.going, r.end)).collect::<Vec<_>>(),
        [(true, ""), (false, ""), (false, "Stopped from outside")],
        "one that goes on first, one that told of no frame left out"
    );
    let one = &runs.each[0];
    assert_eq!((one.place.as_str(), one.who.as_str()), ("World 7, on foot", v.cards.iter().find(|c| c.title == one.who).map_or("", |c| c.title.as_str())));
}

/// The runs of a time, all their frames together: a long run weighs as many frames as it drew, a world and a session have their own.
#[test]
fn the_runs_of_a_time_are_told_together() {
    let run = |ago: i64, world: &str, tree: &str, frames: f32, time: f32, times: serde_json::Value| {
        let points = vec![Point { frames, rate: frames / time, card: 1000.0 / frames, ..Point::default() }];
        let causes = vec![("woods".to_string(), 2)];
        Arc::new(Run { world: world.into(), tree: tree.into(), at: NOW - ago, last: NOW - ago, points, frames, time, causes, times: Times::of(Some(&times)), ..Run::default() })
    };
    let mut all = All::made();
    all.runs = vec![
        run(HOUR / 2, "7", "a", 5400.0, 90.0, json!([[16.7, 5399], [250.0, 1]])),
        run(30 * HOUR, "7", "b", 600.0, 60.0, json!([[100.0, 600]])),
        run(40 * 24 * HOUR, "8", "b", 10.0, 10.0, json!(null)),
    ];
    let over = |span: Span| {
        let read = view(&all.read(Some(span)), Clock::default(), NOW).runs.expect("asked for");
        (read.each.len(), read.timed, read.all.rates().map(|r| r.map(f32::round)), read.all.lates())
    };
    assert_eq!(over(Span::Hour), (1, 1, [Some(60.0), Some(48.0), Some(18.0)], 2));
    assert_eq!(over(Span::Week), (2, 2, [Some(40.0), Some(10.0), Some(8.0)], 4), "6000 frames in 150 s; nearly all of the slowest sixty took 100 ms");
    assert_eq!(over(Span::All).0, 3);
    let week = view(&all.read(Some(Span::All)), Clock::default(), NOW).runs.expect("asked for");
    let named: Vec<(&str, usize)> = week.worlds.iter().map(|g| (g.name.as_str(), g.runs)).collect();
    assert_eq!((named, week.people.len(), week.timed), (vec![("World 7", 2), ("World 8", 1)], 2, 2), "the most played first");
    assert!((week.all.mean(|p| p.card) - 0.499).abs() < 0.01, "each weighs its frames: {}", week.all.mean(|p| p.card));
    assert!(view(&all.read(None), Clock::default(), NOW).runs.is_none(), "not made while nobody looks");
}

/// The owner's own steps: "green at or above 60, red below 30".
#[test]
fn a_rate_has_its_colour() {
    use overview::pages::telemetry::hue;
    assert_eq!([60.0, 59.6, 144.0].map(hue), [ui::look::GREEN; 3], "as it is read");
    assert_eq!([59.0, 45.0].map(hue), [ui::look::LIME; 2]);
    assert_eq!([44.0, 30.0].map(hue), [ui::look::AMBER; 2]);
    assert_eq!(hue(29.0), hue(4.0));
    assert!(![ui::look::GREEN, ui::look::LIME, ui::look::AMBER].contains(&hue(29.0)));
}

/// A pass added to the game's frame needs its words here.
#[test]
fn every_pass_of_a_frame_has_plain_words() {
    let list = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../draw/src/list.rs")).expect("the game's passes").replace("\r\n", "\n");
    let frame = list.split_once("FRAME: &[Pass]").and_then(|l| l.1.split_once("\n];")).expect("its frame").0;
    let names: Vec<&str> =
        frame.lines().filter(|l| !l.trim().starts_with("//")).filter_map(|l| l.split_once("drawn(\"").or_else(|| l.split_once("name: \""))?.1.split('"').next()).collect();
    assert!(names.len() >= 19, "{names:?}");
    let without: Vec<&&str> = names.iter().filter(|n| named(n) == **n).collect();
    assert!(without.is_empty(), "no words for {without:?}: view/runs.rs, PASSES");
}

#[test]
fn a_late_frame_is_told_by_the_part_that_made_it() {
    let late = |took: f32, of: &[(&str, f32)]| Late { t: 0.0, took, of: of.iter().map(|(n, ms)| (n.to_string(), *ms)).collect() };
    let (deep, wide) = (
        late(150.0, &[("drawn", 140.0), ("the woods", 130.0), ("the meadow", 120.0), ("the pads", 1.0)]),
        late(130.0, &[("drawn", 67.0), ("the screen's picture", 60.0), ("the woods", 50.0)]),
    );
    assert_eq!((deep.cause(), wide.cause()), ("the meadow", "the screen's picture"));
}

/// This week, from when the plan last started again: the turns and the runs of it, and none from before.
#[test]
fn this_week_begins_when_the_plan_started_again() {
    use overview::clock::DAY;
    use overview::read::told::Limit;
    let mut all = All::made();
    all.turns.past = Arc::new(vec![turn("plants", 60 * 60, 59 * 60, 58 * 60), turn("plants", 50, 40, 20)]);
    let points = vec![Point { t: 1.0, rate: 60.0, longest: 18.0, card: 6.0, ..Point::default() }; 4];
    all.runs = [60, 2].map(|h| Arc::new(Run { at: NOW - h * HOUR, last: NOW - h * HOUR + MINUTE, points: points.clone(), ..Run::default() })).to_vec();
    let of = |all: &All| {
        let mut read = all.read(Some(Span::Plan));
        read.over = Some(Span::Plan);
        let v = view(&read, Clock::default(), NOW);
        (v.past.expect("turns").sessions[0].turns, v.runs.expect("runs").each.len())
    };
    assert_eq!(of(&all), (2, 2), "not told when it starts again: the last seven days");
    all.told.limits = vec![Limit { at: NOW, of: String::new(), used: 20.0, resets: NOW + 5 * DAY }];
    assert_eq!(of(&all), (1, 1), "it began two days ago");
}

/// Each kind at its own price, by its model, as Anthropic lists them; one not listed is told as such.
#[test]
fn a_cost_is_told_at_list_prices() {
    use overview::read::prices::cost;
    use overview::read::tokens::{Of, Spent};
    use overview::view::tokens::money;
    let of = |model: &str| Of { model: model.into(), ..Of::default() };
    let million = Spent { hour: 1_000_000, five: 1_000_000, plain: 1_000_000, again: 1_000_000, written: 1_000_000, answers: 1 };
    let told = |o: &Of| cost(o, &million).map(|c| [c.written, c.new, c.again].map(|d| (d * 1000.0).round() / 1000.0));
    assert_eq!(told(&of("claude-opus-5-6")), Some([20.0, 17.0, 0.2]), "8 kept an hour, 5 kept five minutes, 4 not kept");
    assert_eq!(told(&of("claude-fable-5-2[1m]")), Some([40.0, 34.0, 0.2]));
    assert_eq!(told(&Of { fast: true, ..of("claude-opus-5-6") }), Some([40.0, 34.0, 0.4]));
    assert_eq!(told(&of("claude-haiku-5-5-20261001")), Some([0.5, 0.425, 0.01]));
    assert_eq!(told(&Of { large: true, ..of("claude-haiku-5-5") }), Some([2.5, 2.125, 0.05]), "sent more than 100,000 at once");
    assert_eq!(told(&Of { large: true, ..of("claude-opus-5-6") }), Some([20.0, 17.0, 0.2]), "no other model goes by that");
    assert_eq!((told(&of("claude-opus-5-7")), told(&Of { old: true, ..of("claude-opus-5-6") })), (None, None), "not taken for one like it");
    assert_eq!([0.018, 14.3, 99.996, 312.4, 1240.0].map(money), ["$0.02", "$14.30", "$100", "$312", "$1,240"]);
    let mut all = All::made();
    for (model, answers) in [("claude-opus-5-6", 2), ("claude-new-9", 3)] {
        all.tokens.by.insert(Of { hour: NOW - HOUR, who: "a".into(), ..of(model) }, Spent { answers, ..million });
    }
    let u = all.view(NOW).tokens;
    assert_eq!((u.unpriced, u.cost), (3, cost(&of("claude-opus-5-6"), &million).expect("listed")));
}

/// What a session cost over the merges of its branch, three at least; beside it the same of as long a time before.
#[test]
fn a_merged_piece_is_held_against_the_session_s_own_earlier_ones() {
    use overview::read::tokens::{Of, Spent};
    use overview::view::tokens::used;
    let mut all = All::made();
    let s = all.sessions[0].clone();
    all.tokens.names.insert("x".into(), s.title.clone());
    all.trunk.branches = vec![Branch { name: "claude/x".into(), tree: PathBuf::from(&s.trees[0]), ..Branch::default() }];
    let merge = |hours: i64| (NOW - hours * HOUR, "claude/x".to_string());
    let spend = |hours: i64, millions: i64| {
        let of = Of { hour: (NOW - hours * HOUR).div_euclid(HOUR) * HOUR, who: "x".into(), model: "claude-opus-5-6".into(), ..Of::default() };
        (of, Spent { written: millions * 1_000_000, answers: 1, ..Spent::default() })
    };
    all.tokens.by.extend([spend(5, 3), spend(30, 6)]);
    let told = |all: &All| {
        let p = &used(&all.read(None), Span::Day, Clock::default(), NOW).sessions[0];
        (p.name.clone(), p.piece, p.before)
    };
    all.trunk.merges = [2, 4, 6, 26, 28, 30, 60].map(merge).to_vec();
    assert_eq!(told(&all), (s.title.clone(), Some(20.0), Some(40.0)));
    all.trunk.merges = [2, 4, 6, 26, 28, 60].map(merge).to_vec();
    assert_eq!(told(&all), (s.title.clone(), Some(20.0), None), "two tell nothing");
    all.trunk.merges = [2, 4, 6, 26].map(merge).to_vec();
    assert_eq!(told(&all).2, None, "nor a time whose merges are not all known");
    all.trunk.merges = [2, 4].map(merge).to_vec();
    assert_eq!(told(&all).1, None);
}

/// The tokens of a time by session and by model, those that cost the most first; one deleted is told by the title it had, or among those gone.
#[test]
fn tokens_are_told_by_the_hour_the_session_and_the_model() {
    use overview::read::tokens::{Of, Spent};
    use overview::view::tokens::count;
    let mut all = All::made();
    let mut add = |hours: i64, who: &str, model: &str, helper: bool, written: i64| {
        let of = Of { hour: (NOW - hours * HOUR).div_euclid(HOUR) * HOUR, who: who.into(), model: model.into(), helper, effort: "high".into(), ..Of::default() };
        all.tokens.by.insert(of, Spent { hour: 10, again: 1000, written, answers: 2, ..Spent::default() });
    };
    add(0, "a", "claude-opus-5-6", false, 300);
    add(1, "a", "claude-haiku-5-5-20261001", true, 100);
    add(1, "b", "claude-opus-5-6", false, 900);
    add(24 * 30, "a", "claude-opus-5-6", false, 7);
    all.tokens.names.insert("a".into(), "Sea waves".into());
    let u = all.view(NOW).tokens;
    let said = |p: &[overview::view::tokens::Part]| p.iter().map(|p| format!("{} {} {}", p.name, p.spent.written, p.helpers > 0.0)).collect::<Vec<_>>();
    assert_eq!(said(&u.sessions), ["Sessions deleted, or long idle 900 false", "Sea waves 400 true"]);
    assert_eq!(said(&u.models), ["Opus 5.6 1200 false", "Haiku 5.5 100 true"]);
    assert_eq!(said(&u.categories), ["No category 1300 true"]);
    assert_eq!((u.acts.len(), u.categories[0].was), (1, Some(0.0)), "kept for as long before: nothing then");
    assert_eq!((u.all.again, u.all.answers, u.unpriced, u.stretches.len()), (3000, 6, 0, 2));
    assert_eq!((u.sessions[1].model.as_str(), u.sessions[1].spent.held()), ("Opus 5.6, high", 505), "the one that cost the most");
    assert_eq!([count(850), count(12_400), count(999_960), count(3_440_000), count(1_204_000_000)], ["850", "12.4 k", "1.0 M", "3.4 M", "1.20 billion"]);
}

/// What weighs the most: by the first word of the sessions' names, by what the answers were at, each against as long a time before.
#[test]
fn tokens_are_told_by_category_and_by_what_was_done() {
    use overview::read::acts::Act;
    use overview::read::tokens::{Of, Spent};
    use overview::view::tokens::{Part, used};
    let mut all = All::made();
    let mut add = |hours: i64, who: &str, act: Act, millions: i64| {
        let of = Of { hour: (NOW - hours * HOUR).div_euclid(HOUR) * HOUR, who: who.into(), model: "claude-opus-5-6".into(), act, ..Of::default() };
        all.tokens.by.insert(of, Spent { written: millions * 1_000_000, answers: 1, ..Spent::default() });
    };
    for (hours, who, act, millions) in [(1, "a", Act::Look, 3), (2, "b", Act::Build, 1), (3, "c", Act::Look, 2), (30, "a", Act::Look, 1), (90, "c", Act::Look, 9)] {
        add(hours, who, act, millions);
    }
    for (id, title) in [("a", "World - Suns"), ("b", "World - Plants"), ("c", "A trial - of mine")] {
        all.tokens.names.insert(id.into(), title.into());
    }
    let of = |over| used(&all.read(None), over, Clock::default(), NOW);
    let said = |p: &[Part]| p.iter().map(|p| (p.name.clone(), p.cost.all().round() as i64, p.was)).collect::<Vec<_>>();
    let u = of(Span::Day);
    assert_eq!(said(&u.categories), [("World".into(), 80, Some(20.0)), ("No category".into(), 40, Some(0.0))]);
    assert_eq!(said(&u.acts), [("Reading files".into(), 100, Some(20.0)), ("Builds and tests".into(), 20, Some(0.0))]);
    assert!(u.categories[0].tip.contains("World - Suns: $60.00\nWorld - Plants: $20.00") && u.categories[0].tip.ends_with("before: $20.00"), "{}", u.categories[0].tip);
    assert_eq!((of(Span::All).categories[0].was, of(Span::Week).categories[0].was), (None, None), "not kept that far back");
    // The plan's week, 40 hours old: against the one before it, up to the same hour; not known when it began, the last seven days.
    assert_eq!(said(&of(Span::Plan).categories), said(&of(Span::Week).categories));
    for (hours, millions) in [(168 + 20, 5), (168 - 10, 7), (300, 1)] {
        let of = Of { hour: (NOW - hours * HOUR).div_euclid(HOUR) * HOUR, who: "a".into(), model: "claude-opus-5-6".into(), act: Act::Look, ..Of::default() };
        all.tokens.by.insert(of, Spent { written: millions * 1_000_000, answers: 1, ..Spent::default() });
    }
    all.told.limits = vec![overview::read::told::Limit { at: NOW, of: String::new(), used: 20.0, resets: NOW + 128 * HOUR }];
    let u = used(&all.read(None), Span::Plan, Clock::default(), NOW);
    assert_eq!(said(&u.categories), [("World".into(), 100, Some(100.0)), ("No category".into(), 40, Some(0.0))]);
}

/// A trend is told like for like: the same world, size and way of going; a place run once, a short run and one that goes on count for nothing.
#[test]
fn a_trend_is_each_place_s_later_runs_against_its_earlier_ones() {
    use overview::view::trend::{changes, trend};
    let run = |ago: i64, world: &str, wide: i64, rate: f32, woods: f32| {
        let (time, frames) = (100.0, 100.0 * rate);
        let points = vec![Point { frames, rate, card: woods, ..Point::default() }];
        let times = Times::of(Some(&json!([[1000.0 / f64::from(rate), frames as u64]])));
        let (at, last) = (NOW - ago * HOUR, NOW - ago * HOUR + MINUTE);
        Arc::new(Run { world: world.into(), size: [wide, 720], at, last, end: End::Well, points, frames, time, times, card: vec![("woods".into(), woods)], ..Run::default() })
    };
    let mut all = All::made();
    let short = Arc::new(Run { time: 5.0, ..(*run(1, "7", 1280, 5.0, 90.0)).clone() });
    // (World 9, run once, and World 7 larger, once: slow both, and compared with nothing.)
    all.runs = vec![run(1, "9", 1280, 10.0, 50.0), run(2, "7", 1920, 10.0, 50.0), run(3, "7", 1280, 50.0, 4.0), run(8, "7", 1280, 40.0, 6.0), short];
    let v = all.view(NOW);
    let t = &v.runs.as_ref().expect("asked for").trend;
    assert_eq!((t.runs, t.places.len(), t.places[0].name.as_str(), t.places[0].earlier), (2, 1, "World 7, 1280 x 720", 1));
    let by = changes(t.before, t.after).map(|c| c.map(|c| (100.0 * c).round()));
    assert_eq!(by, [Some(25.0); 3], "40 to 50 a second");
    let woods = &t.parts[0][0];
    assert!((woods.before - 6.0).abs() < 0.01 && (woods.after - 4.0).abs() < 0.01, "{woods:?}");
    assert_eq!(trend(&[]).places.len(), 0);
}

/// A picture clicked opens in the page's place, with the others of its ticket; the arrows go round them, Escape goes back; nothing else is opened so.
#[test]
fn a_picture_opens_in_the_page_s_place() {
    use overview::pages::large::Large;
    let files: Vec<std::path::PathBuf> = ["a.txt", "a.png", "a.mp4", "b.jpg"].map(Into::into).to_vec();
    assert_eq!((Large::of(&files, 0), Large::of(&files, 2), Large::of(&files, 9)), (None, None, None));
    let of = Large::of(&files, 3).expect("a picture");
    assert_eq!((of.all.len(), of.at), (2, 1));
    let (ctx, mut painter, size) = (egui::Context::default(), Painter::default(), [1280, 720]);
    ui::look::set(&ctx);
    let (v, mut shown) = (All::made().view(NOW), Shown { page: Page::Issues, large: Some(of), ..Shown::default() });
    let mut press = |key: egui::Key, shown: &mut Shown| {
        let key = |pressed| egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::NONE };
        for events in [vec![key(true)], vec![key(false)]] {
            let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(size[0] as f32, size[1] as f32))), events, ..RawInput::default() };
            let out = ctx.run_ui(raw, |ui| pages::draw(ui, &v, shown, true));
            painter.take(&out.textures_delta);
        }
        shown.large.as_ref().map(|l| l.at)
    };
    assert_eq!([egui::Key::ArrowRight, egui::Key::ArrowLeft, egui::Key::Escape].map(|k| press(k, &mut shown)), [Some(0), Some(1), None]);
    assert!(shown.asked.is_empty(), "the window stays");
    assert_eq!(shown.pictures.wanted.len(), 2, "each read as it is first shown: {:?}", shown.pictures.wanted);
    // Clicked where it stands on its ticket's page, wherever that is.
    let mut all = All::made();
    all.issues = vec![Issue { n: 4, title: "Holes".into(), files, ..Issue::default() }];
    let v = all.view(NOW);
    let mut opened = (0..40).filter_map(|k| {
        let (mut shown, at) = (Shown { page: Page::Issues, ..Shown::default() }, Pos2::new(900.0, 80.0 + 12.0 * k as f32));
        let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        for events in [vec![], vec![egui::Event::PointerMoved(at)], vec![press(true)], vec![press(false)]] {
            let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(size[0] as f32, size[1] as f32))), events, ..RawInput::default() };
            painter.take(&ctx.run_ui(raw, |ui| pages::draw(ui, &v, &mut shown, true)).textures_delta);
        }
        shown.large.map(|l| (l.all.len(), shown.asked.len()))
    });
    assert_eq!(opened.next(), Some((2, 0)), "here, and in no other program");
    // The turns' button, clicked where it stands: it asks for the pause, then for its end.
    for paused in [false, true] {
        let v = View { paused, ..all.view(NOW) };
        let mut asked = (0..60).flat_map(|k| (0..4).map(move |j| Pos2::new(700.0 + 12.0 * k as f32, 74.0 + 12.0 * j as f32))).filter_map(|at| {
            let mut shown = Shown { page: Page::Turns, ..Shown::default() };
            let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
            for events in [vec![], vec![egui::Event::PointerMoved(at)], vec![press(true)], vec![press(false)]] {
                let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(size[0] as f32, size[1] as f32))), events, ..RawInput::default() };
                painter.take(&ctx.run_ui(raw, |ui| pages::draw(ui, &v, &mut shown, true)).textures_delta);
            }
            shown.asked.iter().find_map(|a| if let pages::Asked::Pause(on) = a { Some(*on) } else { None })
        });
        assert_eq!(asked.next(), Some(!paused));
    }
    // The timings' own beside it, a stopwatch; and while they are off and some wait, the button that lets those go.
    for (timings, gathered) in [(true, 0), (false, 3)] {
        let v = View { timings, gathered, ..all.view(NOW) };
        let mut asked: Vec<&str> = (0..110).flat_map(|k| (0..4).map(move |j| Pos2::new(300.0 + 12.0 * k as f32, 74.0 + 12.0 * j as f32))).filter_map(|at| {
            let mut shown = Shown { page: Page::Turns, ..Shown::default() };
            let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
            for events in [vec![], vec![egui::Event::PointerMoved(at)], vec![press(true)], vec![press(false)]] {
                let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(size[0] as f32, size[1] as f32))), events, ..RawInput::default() };
                painter.take(&ctx.run_ui(raw, |ui| pages::draw(ui, &v, &mut shown, true)).textures_delta);
            }
            shown.asked.iter().find_map(|a| match a {
                pages::Asked::Timings(on) => Some(if *on { "on" } else { "off" }),
                pages::Asked::RunTimings => Some("run"),
                _ => None,
            })
        }).collect();
        asked.sort_unstable();
        asked.dedup();
        assert_eq!(asked, if timings { vec!["off"] } else { vec!["on", "run"] });
    }
    // "Show runs" and "Sound" beside it, lit while they are on: each asks for its other.
    for (seen, sound) in [(false, false), (true, false), (false, true), (true, true)] {
        let v = View { seen, heard: sound, ..all.view(NOW) };
        let mut asked = (0..80).flat_map(|k| (0..4).map(move |j| Pos2::new(560.0 + 12.0 * k as f32, 74.0 + 12.0 * j as f32))).filter_map(|at| {
            let mut shown = Shown { page: Page::Turns, ..Shown::default() };
            let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
            for events in [vec![], vec![egui::Event::PointerMoved(at)], vec![press(true)], vec![press(false)]] {
                let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(size[0] as f32, size[1] as f32))), events, ..RawInput::default() };
                painter.take(&ctx.run_ui(raw, |ui| pages::draw(ui, &v, &mut shown, true)).textures_delta);
            }
            shown.asked.iter().find_map(|a| match a {
                pages::Asked::Seen(on) if !sound => Some(*on != seen),
                pages::Asked::Heard(on) if sound => Some(!*on),
                _ => None,
            })
        });
        assert_eq!(asked.next(), Some(true));
    }
}

/// A run is the owner's own play, or a session's try, told apart by what opened it and the turn it ran in (the owner, 2026-12-23: "flag it as such").
#[test]
fn what_the_owner_played_is_told_apart_from_the_sessions_tests() {
    use overview::view::Job;
    use overview::view::runs::by;
    let run = |ago: i64, tree: &str, who: &str| {
        let points = vec![Point { frames: 60.0, rate: 60.0, ..Point::default() }];
        Arc::new(Run { tree: tree.into(), who: who.into(), at: NOW - ago * MINUTE, last: NOW - ago * MINUTE, points, frames: 60.0, time: 1.0, ..Run::default() })
    };
    let mut all = All::made();
    let turn = |tree: &str, kind: &str, timing: bool, from: i64, to: i64| Past { tree: tree.into(), kind: kind.into(), timing, ..turn("x", from, from, to) };
    all.turns.past = Arc::new(vec![turn("a", "pictures", false, 100, 90), turn("a", "", true, 80, 70), turn("rust-conversion", "open", false, 60, 50)]);
    all.runs = vec![
        run(10, "rust-conversion", "rust-conversion"),
        run(20, "rust-conversion", ""),
        run(55, "rust-conversion", ""),
        run(56, "rust-conversion", "Tool - Merging"),
        run(75, "a", "Sea waves"),
        run(95, "a", "Sea waves"),
        run(120, "a", ""),
    ];
    let v = all.view(NOW);
    let runs = v.runs.as_ref().expect("asked for");
    assert_eq!(runs.each.iter().map(|r| r.job).collect::<Vec<_>>(), [Job::Yours, Job::Yours, Job::Copy, Job::Copy, Job::Timing, Job::Pictures, Job::Copy]);
    assert!(runs.each.iter().all(|r| (r.who == "You") == (r.job == Job::Yours)));
    let mut kinds: Vec<(&str, usize, Option<Job>)> = runs.kinds.iter().map(|g| (g.name.as_str(), g.runs, g.job)).collect();
    kinds.sort_by_key(|k| std::cmp::Reverse(k.1));
    assert_eq!(kinds[..2], [(by(Job::Copy), 3, Some(Job::Copy)), (by(Job::Yours), 2, Some(Job::Yours))]);
}

/// The plan's week: what is used since it was told, by what the sessions cost; whether it lasts, or some of it is lost.
#[test]
fn the_plan_s_week_is_followed_to_its_end() {
    use overview::clock::DAY;
    use overview::read::prices::cost;
    use overview::read::told::Limit;
    use overview::read::tokens::{Of, Spent};
    use overview::view::week::{Leads, week};
    let mut all = All::made();
    let now = (NOW).div_euclid(HOUR) * HOUR;
    // (Four days in, the same cost each hour.)
    let one = Spent { written: 1_000_000, answers: 1, ..Spent::default() };
    for k in 1..=96 {
        all.tokens.by.insert(Of { hour: now - k * HOUR, who: "a".into(), model: "claude-opus-5-6".into(), ..Of::default() }, one);
    }
    assert!(cost(all.tokens.by.keys().next().expect("one"), &one).is_some());
    let title = all.sessions[0].title.clone();
    all.tokens.names.insert("a".into(), title);
    let resets = now + 3 * DAY;
    let mut of = |used: f64, at: i64, resets: i64, goal: Option<i64>| {
        all.told.limits = vec![Limit { at, of: String::new(), used, resets }, Limit { at, of: "Fable".into(), used: 11.0, resets }];
        all.told.goal = goal;
        week(&all.read(None), Clock::default(), now).expect("told")
    };
    let w = of(48.0, now, resets, None);
    assert_eq!((w.used, w.ends.round(), w.leads, w.goal), (48.0, 84.0, Leads::Spare, 98));
    assert!((w.even - 56.0).abs() < 1e-6 && w.says == "Ends at 84 %: 16 % of the plan lost" && !w.warns(), "{w:?}");
    assert!(w.days.starts_with("12 % in the last 24 hours") && w.days.contains("17 % a day") && w.others.starts_with("Fable alone 11 %"), "{w:?}");
    assert_eq!(w.pace.map(|p| (p.level.word(), p.at, p.figures)), Some(("more", now, [48, 84, 98, 12, 17])));
    let w = of(47.0, now - 2 * HOUR, resets, None);
    assert!((w.used - 48.0).abs() < 1e-6, "two hours since it was told, half a percent each: {}", w.used);
    assert_eq!(of(96.5, now, now + 6 * HOUR, None).pace.map(|p| p.level.word()), Some("tight"), "all but at the goal");
    let w = of(72.0, now, resets, None);
    assert_eq!(w.pace.as_ref().map(|p| (p.level.word(), p.times)), Some(("tight", 48)), "26 of the 98 left, for three days at 18 each");
    // (All of the day's part for the one session there is; of it, three quarters of a percent went an hour since midnight.)
    let h = (now - Clock::default().midnight(now)) as f64 / HOUR as f64;
    let may = (26.0 + 0.75 * h) * 24.0 / (72.0 + h);
    let tenths = |p: f64| (p * 10.0).round() as i64;
    assert_eq!(w.pace.as_ref().map(|p| p.shares.clone()), Some(vec![("a".to_string(), [tenths(may), tenths(0.75 * h)])]));
    assert!(w.leads == Leads::Out && w.warns() && w.says.starts_with("Used up"), "18 a day, 28 left: {w:?}");
    assert_eq!(of(55.0, now, resets, None).leads, Leads::Right);
    assert_eq!((of(48.0, now, resets, Some(100)).leads, of(50.0, now, resets, Some(90)).leads), (Leads::Spare, Leads::Right));
    let w = of(72.0, now - DAY, now - 12 * HOUR, None);
    assert!(w.used < 20.0 && w.used > 1.0, "started again twelve hours ago: {}", w.used);
    assert_eq!(w.ends.round(), 168.0, "the two days' pace, 24 % each, is counted across the start of a week");
    // (The owner, 2026-12-27, some minutes after a new week began: "the 4% used today are since midnight, not from the selected "This week" renew".)
    let clock = Clock::default();
    let midnight = clock.midnight(now);
    let mut since = |begun: i64| of(72.0, begun - DAY, begun, None).days;
    let begun = now - 2 * HOUR;
    assert!(begun > midnight && since(begun).starts_with(&format!("2 % since it started again at {}. To reach", clock.hour(begun))), "{}", since(begun));
    let yesterday = since(midnight - HOUR);
    assert!(yesterday.contains(" % today. To reach") && !yesterday.contains("24 hours"), "{yesterday}");
    // What was told of these last hours is what a percent costs now, not the week as a whole: 48 % in four days, but 10 in the last ten hours.
    all.told.limits = vec![Limit { at: now, of: String::new(), used: 48.0, resets }];
    let told = |hours: i64, used: f64, resets: i64| Limit { at: now - hours * HOUR, of: String::new(), used, resets };
    all.told.readings = vec![told(12, 99.0, resets - 7 * DAY), told(10, 38.0, resets), told(5, 43.0, resets), told(0, 48.0, resets)];
    let w = week(&all.read(None), Clock::default(), now).expect("told");
    assert!(w.days.starts_with("24 % in the last 24 hours") && w.leads == Leads::Out, "{w:?}");
    all.told.readings.remove(1);
    all.told.readings[1].used = 44.0;
    assert!(week(&all.read(None), Clock::default(), now).expect("told").days.starts_with("12 % in"), "four percent are too few to tell by");
    all.told.limits.clear();
    assert!(week(&all.read(None), Clock::default(), now).is_none());
}

/// The game's own page of features, and when each name came in; what a commit changed, by its files and what was said of it.
#[test]
fn what_is_in_the_game_is_read_with_when_it_came() {
    use overview::read::features::areas;
    use overview::read::git::{Commit, Kind, kinds};
    let page = "# What\n\n- **A rule**: not a feature\n\n## 1. The land\n\n- **Seas**: waves\n- **Caves**: dark: very\n\n## 2. Plants\n";
    let log = "@300\n\n-- **Caves**: old words\n+- **Caves**: dark: very\n@200\n+- **Caves**: old words\n@100\n+++ b/docs\n+- **Seas**: waves\n";
    let all = areas(page, log);
    assert_eq!(all.iter().map(|a| (a.n, a.name.as_str(), a.features.len())).collect::<Vec<_>>(), [(1, "The land", 2), (2, "Plants", 0)]);
    let told: Vec<_> = all[0].features.iter().map(|f| (f.name.as_str(), f.words.as_str(), f.since)).collect();
    assert_eq!(told, [("Seas", "waves", None), ("Caves", "dark: very", Some(200_000))], "new words are no new feature");

    let many: String = (0..9).map(|k| format!("+- **Seas {k}**: waves\n")).collect();
    let again = areas("## 1. The land\n- **Seas 3**: waves\n- To come: caves (Better land); animals\n", &format!("@300\n{many}@100\n+- **Seas**: waves\n"));
    assert_eq!(again[0].features[0].since, None, "the page written again: nothing new");
    assert_eq!(again[0].to_come, [("caves".to_string(), "Better land".to_string()), ("animals".into(), String::new())]);

    let commit = |id: &str, text: &str| Commit { id: id.into(), text: text.into(), ..Commit::default() };
    let mut trunk = [commit("a", "the sea"), commit("b", "the tuner. Nothing changes for a player."), commit("c", "the overview"), commit("d", "a plan"), commit("e", "a tool's crate"), commit("f", "Tests alone, a tree's")];
    kinds(&mut trunk, "@a\n\ndocs/x.md\nrust/draw/src/sea.rs\n@b\n\nrust/sound/src/a.rs\n@c\nrust/overview/src/view.rs\nrust/docs/y.md\n@d\ndocs/x.md\n@e\nrust/Cargo.lock\nrust/ascended/src/a.rs\n@f\nrust/world/src/a.rs\n");
    assert_eq!(trunk.map(|c| c.kind), [Kind::Game, Kind::Tool, Kind::Tool, Kind::Docs, Kind::Tool, Kind::Tool]);
}

/// F: is told of under 30 GB, C: under 10, again at each mark further down; what a build writes and clears again brings none back.
#[test]
fn a_disk_with_little_left_is_told() {
    use overview::read::machine::low;
    use overview::view::alerts::{alerts, came};
    let disks = |c: u64, f: u64| [('C', c), ('F', f)].map(|(name, free)| Disk { name, free, whole: 500 }).to_vec();
    assert_eq!(low(&[], &disks(10, 30)), []);
    assert_eq!(low(&[], &disks(9, 29)), [('C', 10), ('F', 30)]);
    let mut was = Vec::new();
    let marks = [29, 31, 32, 33, 31, 29, 14, 16, 18, 4].map(|f| {
        was = low(&was, &disks(100, f));
        was.first().map(|w| w.1)
    });
    assert_eq!(marks, [Some(30), Some(30), Some(30), None, None, Some(30), Some(15), Some(15), Some(30), Some(5)]);
    let mut all = All::made();
    let mut of = |free: u64, away: &[String], now: i64| {
        all.machine.disks = disks(100, free);
        all.machine.low = low(&[], &all.machine.disks);
        all.told.away = away.to_vec();
        alerts(&all.read(None), Clock::default(), now)
    };
    let first = of(26, &[], NOW);
    assert_eq!((first.len(), first[0].title.as_str(), first[0].under.as_str()), (1, "F: has 26 GB left", "of 500 GB"));
    assert!(!came(&first, &of(25, &[], NOW)), "a GB less is the same notice");
    let away = [first[0].id.clone()];
    assert_eq!((of(26, &away, NOW).len(), of(14, &away, NOW).len(), of(26, &away, NOW + 24 * HOUR).len()), (0, 1, 1));
}

/// What the turns' script cleared today is added up from its own lines, and stands with the disks, on both pages that show them: nothing else moves for it, nor is it said of nothing.
#[test]
fn what_was_cleared_by_itself_today_is_told_with_the_disks() {
    use overview::read::swept::since;
    let dir = std::env::temp_dir().join(format!("overview-swept-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("made");
    assert_eq!(since(&dir, NOW), 0, "never yet");
    let line = |at: i64, cache: u64, builds: u64| serde_json::json!({ "at": at, "took": 900, "freed": { "cache": cache << 29, "builds": builds << 29, "leftovers": 7 }, "many": { "cache": 3 }, "builds": ["sea/live"] }).to_string();
    std::fs::write(dir.join("swept.jsonl"), [line(NOW - HOUR, 80, 0), line(NOW, 13, 8), line(NOW + HOUR, 4, 0), "{\"at\":".into()].join("\n")).expect("written");
    let told = [since(&dir, NOW), since(&dir, NOW + 1), since(&dir, NOW + 2 * HOUR)];
    std::fs::remove_dir_all(&dir).ok();
    assert_eq!(told, [12, 2, 0], "whole GB, of all kinds, of that time alone");
    let mut all = All::made();
    all.machine.disks = [('C', 77), ('F', 115)].map(|(name, free)| Disk { name, free, whole: 1900 }).to_vec();
    for page in [Page::Home, Page::Turns] {
        for size in [[2560, 1440], [1920, 1080]] {
            let ppp = ui::look::pixels_per_point(size);
            let mut words = |gb: u64| {
                all.machine.cleared = gb;
                spending::texts(&all.view(NOW), &mut Shown { page, ..Shown::default() }, size.map(|s| s as f32 / ppp), None)
            };
            let (none, mut some) = (words(0), words(12));
            let (at, (_, r)) = some.iter().enumerate().find(|(_, (w, _))| w == "Cleared by itself today: 12 GB").expect("told whole");
            assert!(some.iter().enumerate().all(|(k, (_, o))| k == at || !o.shrink(1.0).intersects(*r)), "{page:?} {size:?}: over no other word");
            some.remove(at);
            assert_eq!(some, none, "{page:?} {size:?}");
        }
    }
}

/// A notice is over every page until it is put away; told again it is the same one, later a new one; past its time it is said to be too late.
#[test]
fn a_notice_stands_over_every_page_until_it_is_put_away() {
    use overview::read::told::told;
    use overview::view::alerts::{alerts, came};
    use serde_json::json;
    let line = |ago: i64, id: &str, title: &str, until: Option<i64>| json!({ "at": NOW - ago, "who": "sea", "alert": title, "text": "Pier 4", "open": "https://example.com", "until": until, "id": id });
    let mut all = All::made();
    let mut of = |lines: &[serde_json::Value], away: &[&str]| {
        all.told = told(&serde_json::Value::Null, lines);
        all.told.away = away.iter().map(|a| (*a).to_string()).collect();
        alerts(&all.read(None), Clock::default(), NOW)
    };
    let ids = |a: &[overview::view::alerts::Alert]| a.iter().map(|a| (a.id.clone(), a.late)).collect::<Vec<_>>();
    let boat = line(3 * HOUR, "n1", "The boat is in", None);
    let again = line(3 * HOUR - 5 * MINUTE, "n2", "The boat is in", Some(NOW - HOUR));
    let late = of(&[boat.clone(), again.clone()], &[]);
    assert_eq!(ids(&late), [("n1".to_string(), true)], "told twice it is one, by its last words");
    assert!(late[0].under.contains("too late since"), "{}", late[0].under);
    let new = line(MINUTE, "n3", "The boat is in", Some(NOW + HOUR));
    let both = of(&[boat.clone(), again.clone(), new.clone()], &[]);
    assert_eq!(ids(&both), [("n3".to_string(), false), ("n1".to_string(), true)]);
    assert!(came(&late, &both) && !came(&both, &late) && !came(&[], &late), "one too late calls nobody");
    assert_eq!(ids(&of(&[boat, again, new], &["n1", "n3"])), []);

    // (On each page: its button and its cross answer.)
    let v = View { alerts: both, ..all.view(NOW) };
    assert_eq!(v.title(), "The boat is in, Stargate Galaxy Overview");
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let mut time = 0.0;
    for (page, name, _) in PAGES {
        let mut shown = Shown { page, ..Shown::default() };
        let mut look = |shown: &mut Shown, events: Vec<egui::Event>| {
            time += 0.1;
            let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1900.0, 1000.0))), time: Some(time), events, ..RawInput::default() };
            let _ = ctx.run_ui(raw, |ui| pages::draw(ui, &v, shown, false));
        };
        look(&mut shown, Vec::new());
        let u = ui::look::UNIT;
        let y = (5.4 + 1.95) * u;
        for x in [1900.0 - (2.8 + 1.8) * u, 1900.0 - (2.8 + 5.5) * u] {
            let pos = Pos2::new(x, y);
            let press = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
            look(&mut shown, vec![egui::Event::PointerMoved(pos)]);
            look(&mut shown, vec![press(true)]);
            look(&mut shown, vec![press(false)]);
        }
        assert_eq!(shown.asked, [pages::Asked::Settle("n3".into()), pages::Asked::Page("https://example.com".into())], "{name}");
    }
    for (what, may) in [("https://example.com/a?b=1", true), ("http://example.com", false), ("https://", false), ("C:/Windows", true), ("C:/Windows/notepad.exe", false), ("claude://x", false), ("Windows", false)] {
        assert_eq!(overview::opens::may(what), may, "{what}");
    }
}

/// What is on its way, and what came in, is told by the features the commits name, else by the first words that say what they are about.
#[test]
fn what_comes_into_the_game_is_told_by_its_features() {
    use overview::read::git::{Commit, Kind, commits};
    use overview::view::branches::brief;
    let read = commits("a\u{1f}1\u{1f}p\u{1f}The ice\u{1f}Clear ice, Glacier streaks\nb\u{1f}1\u{1f}p\u{1f}The sea\u{1f}\n");
    assert_eq!((read[0].features.clone(), read[1].features.len(), read[1].text.as_str()), (vec!["Clear ice".to_string(), "Glacier streaks".into()], 0, "The sea"));
    let listed = commits("a\u{1f}1\u{1f}p\u{1f}The ground\u{1f}Scree, gravel, mud and snow up close,Clear ice\n");
    assert_eq!(listed[0].features, ["Scree, gravel, mud and snow up close", "Clear ice"], "a list inside one of them is not several");
    for (text, says) in [
        ("Clear ice lighter: cracks out of sight let go first, cheaper (not timed yet)", "Clear ice lighter"),
        ("WIP: a far planet's air in 8 steps", "A far planet's air in 8 steps"),
        ("Not looked at yet: the page Game, its features", "The page Game"),
        ("Ice: three grounds of it, near", "Ice: three grounds of it"),
        ("The sea.", "The sea"),
    ] {
        assert_eq!(brief(text), says);
    }
    let mut all = All::made();
    all.trunk.plans.clone_from(&all.told.plans);
    let one = |id: &str, kind: Kind, text: &str, named: &[&str]| Commit { id: id.into(), kind, text: text.into(), features: named.iter().map(|n| (*n).to_string()).collect(), ..Commit::default() };
    let of = |all: &All| all.view(NOW).tree.stems.iter().map(|s| s.features.join(" + ")).collect::<Vec<_>>();
    all.trunk.branches[0].own = vec![one("c", Kind::Docs, "The plan: more", &[]), one("d", Kind::Tool, "A viewer", &[]), one("e", Kind::Game, "Clear ice: cracks", &[])];
    assert_eq!(of(&all), ["Clear ice", "Now: phase 2"], "the game before a tool, before the docs; nothing committed: the phase in hand of its plan");
    all.trunk.branches[0].own[0].features = vec!["Glacier streaks".into()];
    all.trunk.branches[0].own[2].features = vec!["Frost".into(), "glacier streaks".into()];
    assert_eq!(of(&all)[0], "Glacier streaks + Frost", "each once");
    let came = |all: &All| all.view(NOW).tree.knots[0].features.clone();
    all.trunk.commits[0].brought = vec![one("f", Kind::Game, "Waves: they break on the shore", &[]), one("g", Kind::Game, "Waves break, foam", &[])];
    assert_eq!(came(&all), ["The waves break"]);
    all.trunk.commits[0].brought[1].features = vec!["Breaking waves".into()];
    assert_eq!(came(&all), ["Breaking waves"]);
}

/// What an area lacks is being built or comes later by the plan that brings it; the page itself keeps to what the cards have room for.
#[test]
fn an_area_says_what_is_being_built_and_what_comes() {
    use overview::read::features::{Area, areas};
    use overview::read::plans;
    use overview::read::told::Under;
    let mut all = All::made();
    all.trunk.plans.clone_from(&all.told.plans);
    all.trunk.plans[0].under = Under::Category(1);
    let brings = |plan: &str| vec![("caves".to_string(), plan.to_string()), ("animals".into(), String::new())];
    let of = |all: &All| (all.view(NOW).tree.areas[0].now.clone(), all.view(NOW).tree.areas[0].later.clone());
    all.trunk.features = vec![Area { n: 1, to_come: brings("Now"), ..Area::default() }];
    assert_eq!(of(&all), (vec!["caves".to_string()], vec!["animals".to_string()]));
    all.trunk.features[0].to_come = brings("Another");
    assert_eq!(of(&all), (vec!["Now".to_string()], vec!["caves".to_string(), "animals".into()]), "a plan in hand nothing is said of, by its name");
    all.trunk.features[0].to_come = brings("Now");
    all.trunk.plans[0].phases.truncate(1);
    assert_eq!(of(&all), (Vec::new(), vec!["animals".to_string()]), "what a finished plan brought is there");

    let page = |name: &str| std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs").join(name)).expect("the docs beside the workspace");
    let index = page("RUST_PLANS.md");
    let real = areas(&page("IN_THE_GAME.md"), "");
    assert_eq!(real.iter().map(|a| (a.n, a.name.clone())).collect::<Vec<_>>(), plans::categories(&index).iter().map(|c| (c.n, c.name.clone())).collect::<Vec<_>>());
    for a in &real {
        assert!((1..=7).contains(&a.features.len()), "{}: seven lines at most", a.name);
        for name in a.features.iter().map(|f| &f.name).chain(a.to_come.iter().map(|t| &t.0)) {
            assert!(name.chars().count() <= 40, "over 40 letters: {name}");
        }
        for (words, plan) in &a.to_come {
            assert!(plan.is_empty() || index.contains(&format!("\n| {plan} |")), "{words}: no such plan, {plan}");
        }
    }
}

/// What the owner found odd, going over each page (2026-12-24): work told by a folder's name, two pages that counted otherwise, a limit told as a measure.
#[test]
fn what_is_on_its_way_is_told_by_its_session_and_counted_alike() {
    let mut all = All::made();
    let title = |all: &All| all.view(NOW).tree.stems.iter().find(|s| s.name == all.trunk.branches[0].name).map(|s| s.title.clone()).expect("on its way");
    (all.trunk.branches[0].name, all.trunk.branches[0].tree) = ("claude/speed-pass".into(), "x:/repo/.claude/worktrees/fast".into());
    assert_eq!(title(&all), "Speed pass", "nobody's yet: by its own name");
    all.sessions[1].called = "swift".into();
    let ticket = Ticket { id: "9".into(), who: "swift".into(), root: "x:/repo/.claude/worktrees/fast".into(), started: Some(NOW - HOUR), ..Ticket::default() };
    all.turns.done = vec![Done { ticket, ended: NOW - MINUTE, good: true, load: None }];
    assert_eq!(title(&all), "Plants", "by who asks its turns from its folder");
    (all.trunk.branches[0].name, all.trunk.branches[0].tree, all.turns.done) = ("claude/swift-two-15e4e2".into(), PathBuf::new(), Vec::new());
    assert_eq!(title(&all), "Plants", "by the name it begins with");
    all.trunk.branches[0].own[0].features = vec!["Clear ice".into(), "Scree".into()];
    let v = all.view(NOW);
    assert_eq!((v.tree.stems.iter().filter(|s| s.stand == Stand::Committed).map(|s| s.features.len()).sum::<usize>(), v.tree.counts[2].0), (2, 2));
    let mut later = all.trunk.branches[0].clone();
    later.name = "claude/swift-three".into();
    later.own[0].features.push("Frost".into());
    all.trunk.branches.push(later);
    let v = all.view(NOW);
    assert_eq!((v.tree.stems.iter().filter(|s| s.title == "Plants").count(), v.tree.counts[2].0), (2, 3), "a branch made on another tells what it adds alone");
    (all.sessions[0].title, all.trunk.hands) = ("World - New light".into(), Vec::new());
    let at_work = all.view(NOW).tree.stems.iter().find(|s| s.stand == Stand::Written).map(|s| s.features.clone());
    assert_eq!(at_work, Some(vec!["New light: step 1".to_string()]), "a step alone says nothing of what it is for");
    assert_eq!([140.0, 2000.0, 18_123.0].map(overview::pages::telemetry::longest), ["140 ms", "over 2 s", "18123 ms"]);
}

//! What came into the game (the owner, 2026-12-26: "The game tab needs full rework"): what each merge is told by, the pictures that go with it, the page they are on.
use egui::{Event, Key, Modifiers, PointerButton};
use overview::pages::came::Go;
use overview::pages::game::Which;
use overview::pages::inside::spread;
use overview::read::features::{Area, Feature};
use overview::read::git::{Kind, TRUNK};
use overview::read::pictured::Sent;
use overview::read::told::Under;
use overview::view::came::says;

use super::*;

/// A merge by its own names alone where it has some: its commits say the same in other words, and all were told. Its area by its session's plan, else by its words.
#[test]
fn a_merge_is_told_by_its_own_names_its_sentence_and_its_area() {
    let mut all = All::made();
    all.trunk.features = [(1, "The land"), (4, "The weather"), (8, "The editor")].map(|(n, name)| Area { n, name: name.into(), ..Area::default() }).to_vec();
    all.trunk.commits[0].kind = Kind::Game;
    all.trunk.commits[0].features = vec!["Breaking waves".into(), "Foam".into()];
    all.trunk.commits[0].brought[0].features = vec!["Waves that break".into()];
    let knot = |all: &All| all.view(NOW).tree.knots[0].clone();
    let k = knot(&all);
    assert_eq!((k.features.join(", ").as_str(), k.says.as_str(), k.area), ("Breaking waves, Foam", "The waves break (on the shore)", None));
    all.trunk.plans.clone_from(&all.told.plans);
    all.trunk.plans[0].under = Under::Category(1);
    assert_eq!(knot(&all).area, Some(0), "its session's plan is of the land");
    all.trunk.plans.clear();
    all.trunk.commits[0].text = "Merge claude/a (def), into rust-conversion: rain falls from its own clouds".into();
    assert_eq!(knot(&all).area, Some(1), "by its words");
    all.trunk.commits[0].kind = Kind::Tool;
    assert_eq!(knot(&all).area, None, "a tool is of none");
    all.trunk.commits[0].text = "Merge claude/a (def), into rust-conversion: the editor's rain".into();
    assert_eq!(knot(&all).area, Some(2));
    assert_eq!(says("The Rust game: the sea."), "The sea.");
}

/// Those shown to the owner go with the merge of the same session they came before, by the words both have; what was handed over, with the commit its note names.
#[test]
fn a_picture_goes_with_the_merge_it_shows() {
    let mut all = All::made();
    all.tokens.names.insert("a".into(), "Sea waves".into());
    all.tokens.names.insert("b".into(), "Plants".into());
    let sent = |who: &str, ago: i64, words: &str| Sent { at: NOW - ago * MINUTE, who: who.into(), words: words.into(), files: vec![("a.jpg".into(), [1600, 900])], ..Sent::default() };
    let mut of = |s: Vec<Sent>| {
        all.pictured = s;
        all.view(NOW).tree.knots.iter().map(|k| k.pictures.iter().map(|p| p.words.clone()).collect::<Vec<_>>()).collect::<Vec<_>>()
    };
    let none: Vec<Vec<String>> = vec![Vec::new()];
    // (The merge is an hour old.)
    assert_eq!(of(vec![sent("a", 90, "The waves at noon")]), [["The waves at noon"]]);
    assert_eq!(of(vec![sent("a", 30, "The waves, as merged")]).concat().len(), 1, "half an hour after it");
    assert_eq!(of(vec![sent("a", 10, "The waves now")]), none, "too long after");
    assert_eq!(of(vec![sent("a", 3 * 24 * 60, "The waves then")]), none, "too long before");
    assert_eq!(of(vec![sent("b", 90, "The waves too")]), none, "another session's");
    assert_eq!(of(vec![sent("a", 90, "A chart of the cost")]), none, "nothing of what it brings");
    assert_eq!(of(vec![sent("a", 90, "Ideas for the waves, none in the game yet")]), none, "a proposal");
    let handed = Sent { note: "Waves: abfabfa on claude/a, tests passed".into(), ..sent("sea", 1, "") };
    assert_eq!(of(vec![handed.clone()]), none, "a commit nobody merged");
    all.trunk.commits[0].brought[0].id = "abfabfa12".into();
    all.pictured = vec![sent("a", 90, "The waves at noon"), handed];
    let first = all.view(NOW).tree.knots[0].pictures.iter().map(|p| p.words.clone()).collect::<Vec<_>>();
    assert_eq!(first, ["", "The waves at noon"], "what was handed over with it comes first");
    // Of two merges of its session, the one it has the most words of.
    let mut later = all.trunk.commits[0].clone();
    (later.id, later.at, later.text) = ("abd".into(), NOW - MINUTE, "Merge claude/a (dee), into rust-conversion: foam on the rocks at dusk".into());
    all.trunk.commits.insert(0, later);
    all.pictured = vec![sent("a", 90, "Foam at dusk, beside the waves"), sent("a", 95, "The waves")];
    let v = all.view(NOW);
    assert_eq!(v.tree.knots.iter().map(|k| k.pictures[0].words.as_str()).collect::<Vec<_>>(), ["Foam at dusk, beside the waves", "The waves"]);
}

/// The page is drawn each way; a click on a card opens it whole, Escape shuts it and leaves the window open.
#[test]
fn what_came_in_opens_by_a_click_and_shuts_by_escape() {
    let (ctx, mut painter) = (egui::Context::default(), Painter::default());
    ui::look::set(&ctx);
    let mut all = All::made();
    all.trunk.features = vec![Area { n: 1, name: "The land".into(), features: vec![Feature { name: "Seas".into(), words: "with waves".into(), since: None }], ..Area::default() }];
    all.trunk.commits[0].kind = Kind::Game;
    all.runs = vec![Arc::new(Run { who: TRUNK.into(), tree: TRUNK.into(), at: NOW - 2 * HOUR, last: NOW, ..Run::default() })];
    let v = all.view(NOW);
    let mut frame = |shown: &mut Shown, events: Vec<Event>| {
        let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 720.0))), events, ..RawInput::default() };
        painter.take(&ctx.run_ui(raw, |ui| pages::draw(ui, &v, shown, true)).textures_delta);
    };
    let mut shown = Shown { page: Page::Game, ..Shown::default() };
    frame(&mut shown, Vec::new());
    assert_eq!(shown.game.go, Go::Stay, "taken to now, then left where it is");
    let opened = (0..40).flat_map(|k| (0..20).map(move |j| Pos2::new(50.0 + 30.0 * k as f32, 220.0 + 20.0 * j as f32))).find_map(|at| {
        let press = |pressed| Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        for events in [vec![Event::PointerMoved(at)], vec![press(true)], vec![press(false)]] {
            frame(&mut shown, events);
        }
        shown.branch.clone()
    });
    assert_eq!(opened.as_deref(), Some("abc"));
    let escape = || vec![Event::Key { key: Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }];
    frame(&mut shown, escape());
    assert_eq!((shown.branch.clone(), shown.asked.len()), (None, 0), "shut, the window still there");
    for (which, area, way) in [(Which::All, None, false), (Which::Inside, None, false), (Which::Came, Some(0), false), (Which::Came, None, true)] {
        (shown.game.which, shown.game.area, shown.game.way) = (which, area, way);
        frame(&mut shown, Vec::new());
    }
    frame(&mut shown, escape());
    assert_eq!((shown.game.way, shown.asked.len()), (false, 0));
    frame(&mut shown, escape());
    assert_eq!(shown.asked, [pages::Asked::PutAway], "nothing more is open: the window goes");
}

/// The areas keep their order down the columns, and the highest is as low as can be.
#[test]
fn what_is_in_the_game_fills_three_columns_evenly() {
    assert_eq!(spread(&[5.0, 5.0, 5.0, 5.0, 5.0, 5.0]), [0, 0, 1, 1, 2, 2]);
    assert_eq!(spread(&[9.0, 1.0, 1.0, 8.0, 2.0]), [0, 1, 1, 1, 2]);
    assert_eq!(spread(&[4.0]), [0]);
    assert!(spread(&[]).is_empty());
}

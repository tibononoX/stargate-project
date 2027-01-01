//! What came into the game (the owner, 2026-12-26: "The game tab needs full rework"): what each merge is told by, the pictures that go with it, the page they are on.
use egui::{Event, Key, Modifiers, PointerButton};
use overview::pages::came::{Go, seen};
use overview::pages::game::Which;
use overview::pages::inside::spread;
use overview::read::features::{Area, Feature};
use overview::read::git::{Commit, Kind, TRUNK};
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
    assert_eq!((k.features.join(", ").as_str(), k.says.as_str(), k.area), ("Breaking waves, Foam", "The waves break (on the shore)", Some(0)), "a shore is of the land");
    all.trunk.plans.clone_from(&all.told.plans);
    all.trunk.plans[0].under = Under::Category(8);
    assert_eq!(knot(&all).area, Some(2), "its session's plan, before its words");
    let title = knot(&all).row.who;
    all.trunk.features.push(Area { n: 6, name: title.rsplit(" - ").next().unwrap_or_default().into(), ..Area::default() });
    assert_eq!(knot(&all).area, Some(3), "the one its session is named after ({title}), before all else");
    all.trunk.features.pop();
    all.trunk.plans.clear();
    all.trunk.commits[0].text = "Merge claude/a (def), into rust-conversion: rain falls from its own clouds".into();
    assert_eq!(knot(&all).area, Some(1), "by its words");
    all.trunk.commits[0].kind = Kind::Tool;
    assert_eq!(knot(&all).area, None, "a tool is of none");
    all.trunk.commits[0].text = "Merge claude/a (def), into rust-conversion: the editor's rain".into();
    assert_eq!(knot(&all).area, Some(2));
    assert_eq!(says("The Rust game: the sea."), "The sea.");
    assert_eq!(says("Merge claude/a (def), into rust-conversion: `near` told.; the docs alone."), "Near told.");
}

/// The owner, 2026-12-27, of the DHD's cards that said Spaceships, their session's one plan being the Tel'tak: "Fix those cards".
#[test]
fn a_merge_that_names_another_part_s_things_is_of_that_part() {
    let mut all = All::made();
    all.trunk.features = [(5, "The gate"), (6, "Spaceships"), (7, "The sound")].map(|(n, name)| Area { n, name: name.into(), ..Area::default() }).to_vec();
    all.trunk.plans.clone_from(&all.told.plans);
    all.trunk.commits[0].kind = Kind::Game;
    let mut of = |plan: i64, name: &str, text: &str| {
        all.trunk.plans[0].under = Under::Category(plan);
        all.trunk.commits[0].features = vec![name.into()];
        all.trunk.commits[0].text = format!("Merge claude/a (def), into rust-conversion: {text}");
        all.view(NOW).tree.knots[0].area
    };
    assert_eq!(of(6, "DHD without false shades", "the DHD asks for none of the jumper's numbers"), Some(0), "a word of its plan's in passing");
    assert_eq!(of(6, "Finer metal", "its plates and its rivets"), Some(1), "of nothing else: its plan's");
    assert_eq!(of(6, "Gate in the ship's cabin", "carried along"), Some(1), "its names have a thing of its plan's");
    assert_eq!(of(7, "Jumper's wind outside", "louder the faster"), Some(2), "a sound is of anything");
    assert_eq!(of(7, "Gate hushed", "behind a wall"), Some(2));
}

/// The first view has what changes the game and names it; one that names nothing is upkeep, and only among all the work: but those of before any named what it brought.
#[test]
fn what_names_nothing_is_among_all_the_work_alone() {
    let mut all = All::made();
    let one = Commit { kind: Kind::Game, features: Vec::new(), brought: Vec::new(), ..all.trunk.commits[0].clone() };
    let of = |k: i64, features: &[&str]| Commit { id: format!("ab{k}"), at: NOW - k * HOUR, features: features.iter().map(|f| (*f).into()).collect(), ..one.clone() };
    all.trunk.commits = vec![of(1, &["Clear `ice`"]), of(2, &[]), of(3, &["Waves"]), of(4, &[])];
    let v = all.view(NOW);
    assert_eq!(v.tree.knots.iter().map(|k| (k.front, k.named)).collect::<Vec<_>>(), [(true, true), (false, false), (true, true), (true, false)]);
    assert_eq!(v.tree.knots[0].features, ["Clear ice"]);
    assert_eq!([true, false].map(|every| v.tree.knots.iter().filter(|k| seen(k, every, None)).count()), [4, 3]);
}

/// Those shown to the owner go with the merge of the same session they came before, by the words both have; what was handed over, with the commit its note names.
#[test]
fn a_picture_goes_with_the_merge_it_shows() {
    let mut all = All::made();
    all.tokens.names.insert("a".into(), "Sea waves".into());
    all.tokens.names.insert("b".into(), "Plants".into());
    let sent =
        |who: &str, ago: i64, words: &str| Sent { at: NOW - ago * MINUTE, who: who.into(), words: words.into(), files: vec![("a.jpg".into(), [1600, 900])], ..Sent::default() };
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
    assert_eq!(of(vec![sent("a", 90, "The waves, drawn outside the game")]), none, "not of the game");
    assert_eq!(of(vec![sent("a", 8 * 60, "The waves in a storm")]), none, "one word alike, hours before");
    assert_eq!(of(vec![sent("a", 8 * 60, "The waves on the shore")]).concat().len(), 1, "two words are enough");
    let twice = of(vec![sent("a", 90, "The waves at noon"), sent("a", 90, "The waves at noon")]);
    assert_eq!(twice, [["The waves at noon"]], "a conversation copied shows it twice");
    let handed = Sent { files: vec![("b.jpg".into(), [1600, 900])], note: "Waves: cde4567 on claude/a, tests passed".into(), ..sent("nobody", 61, "") };
    assert_eq!(of(vec![handed.clone()]), none, "a commit nobody merged");
    assert_eq!(of(vec![Sent { who: "sea".into(), ..handed.clone() }]), [[""]], "of a session's own, its next merge");
    assert_eq!(of(vec![Sent { who: "sea".into(), at: NOW, ..handed.clone() }]), none, "not merged yet");
    all.trunk.commits[0].brought[0].id = "cde456789".into();
    all.pictured = vec![sent("a", 90, "The waves at noon"), handed];
    let first = all.view(NOW).tree.knots[0].pictures.iter().map(|p| p.words.clone()).collect::<Vec<_>>();
    assert_eq!(first, ["", "The waves at noon"], "what was handed over with it comes first");
    let mut later = all.trunk.commits[0].clone();
    (later.id, later.at, later.text) = ("abd".into(), NOW - MINUTE, "Merge claude/a (dee), into rust-conversion: foam on the rocks at dusk".into());
    all.trunk.commits.insert(0, later);
    // A note names what its piece caught up with too: its pictures are of the merge that came after it, and so is the same one shown to the owner, whatever is said of it.
    all.trunk.commits[0].brought[0].id = "dee456789".into();
    let note = |ago: i64| Sent { files: vec![("c.jpg".into(), [1600, 900])], note: "Foam: dee4567 on claude/a, caught up with cde4567".into(), ..sent("sea", ago, "Foam") };
    let mut each = |s: Vec<Sent>| {
        all.pictured = s;
        all.view(NOW).tree.knots.iter().map(|k| k.pictures.len()).collect::<Vec<_>>()
    };
    assert_eq!(each(vec![note(30)]), [1, 0], "what it caught up with came before it");
    let seen = Sent { files: note(30).files, ..sent("a", 31, "The waves on the shore") };
    assert_eq!(each(vec![seen.clone()]), [0, 1], "by its words alone");
    assert_eq!(each(vec![seen, note(30)]), [1, 0], "once, with what it was handed over with");
    // Of two merges of its session, the one it has the most words of.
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

/// The big number takes the line to where the owner last played, and it stays there; now, once more is come in, is still what is shown.
#[test]
fn the_line_of_time_stays_where_it_was_taken() {
    let (ctx, mut painter) = (egui::Context::default(), Painter::default());
    ui::look::set(&ctx);
    let mut all = All::made();
    let one = Commit { kind: Kind::Game, ..all.trunk.commits[0].clone() };
    let of = |k: i64| Commit { id: format!("ab{k}"), at: NOW - k * HOUR, ..one.clone() };
    all.trunk.commits = (1..80).map(of).collect();
    all.runs = vec![Arc::new(Run { who: TRUNK.into(), tree: TRUNK.into(), at: NOW - 60 * HOUR, last: NOW - 59 * HOUR, ..Run::default() })];
    let mut shown = Shown { page: Page::Game, ..Shown::default() };
    let mut stands = |shown: &mut Shown, all: &All| {
        let v = all.view(NOW);
        for _ in 0..3 {
            let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 720.0))), ..RawInput::default() };
            painter.take(&ctx.run_ui(raw, |ui| pages::draw(ui, &v, shown, true)).textures_delta);
        }
        shown.game.at
    };
    assert_eq!(stands(&mut shown, &all), None, "at now");
    all.trunk.commits.insert(0, of(0));
    assert_eq!(stands(&mut shown, &all), None, "at now still, with one more");
    shown.game.go = Go::Played;
    let there = stands(&mut shown, &all).expect("where they last played");
    assert_eq!(stands(&mut shown, &all), Some(there), "left there");
    let mut later = Shown { page: Page::Game, ..Shown::default() };
    later.game.go = Go::At(there as u32);
    assert!(stands(&mut later, &all).is_some_and(|x| (x - there).abs() < 1.0), "a window renewed stands where the old one did");
}

/// The areas keep their order down the columns, and the highest is as low as can be.
#[test]
fn what_is_in_the_game_fills_three_columns_evenly() {
    assert_eq!(spread(&[5.0, 5.0, 5.0, 5.0, 5.0, 5.0]), [0, 0, 1, 1, 2, 2]);
    assert_eq!(spread(&[9.0, 1.0, 1.0, 8.0, 2.0]), [0, 0, 1, 1, 2]);
    assert_eq!(spread(&[4.0]), [0]);
    assert!(spread(&[]).is_empty());
}

/// A game of the release counts as when they last played (the owner, 2026-12-31: "Yes, count them"), and shows them what that release has: what came in before they played, but
/// after it, is still new to them. Whichever of the two games has more is what they have seen.
#[test]
fn a_game_of_the_release_shows_what_the_release_has() {
    use overview::read::mine::Played;
    use overview::read::released::Released;
    let mut all = All::made();
    let one = all.trunk.commits[0].clone();
    all.trunk.commits = [1, 3, 5].map(|h| Commit { id: format!("c{h}"), at: NOW - h * HOUR, ..one.clone() }).to_vec();
    all.trunk.released = vec![Released { version: "a0.2.0".into(), at: NOW - 2 * HOUR, lacks: 1, till: NOW - 3 * HOUR }, Released { version: "a0.1.0".into(), at: NOW - 4 * HOUR, lacks: 2, till: NOW - 5 * HOUR }];
    let fresh = |all: &All| all.view(NOW).tree.knots.iter().map(|k| k.fresh).collect::<Vec<_>>();
    assert_eq!(fresh(&all), [false; 3], "never played");
    let mut played = |version: &str| {
        all.mine = Some(Played { at: NOW, version: version.into() });
        (fresh(&all), all.view(NOW).tree.played)
    };
    let (new, told) = played("a0.2.0");
    assert_eq!(new, [true, false, false]);
    assert!(told.ends_with("(a0.2.0)"), "{told}");
    assert_eq!(played("a0.1.0").0, [true, true, false]);
    assert_eq!(played("a0.3.0-dev"), (vec![false; 3], String::new()), "no release git knows of");
    // The game of the branch itself, played earlier than the release's, had more.
    played("a0.1.0");
    all.runs.push(Arc::new(Run { who: TRUNK.into(), tree: TRUNK.into(), at: NOW - 2 * HOUR, last: NOW, ..Run::default() }));
    assert_eq!(fresh(&all), [true, false, false]);
    assert!(all.view(NOW).tree.played.ends_with("(a0.1.0)"), "the last one is told");
}

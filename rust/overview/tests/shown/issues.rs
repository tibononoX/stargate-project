//! The tickets in one list that keeps its order, and the one opened beside it (the owner, 2026-12-24: "refactor/improve the Issues tab").
use overview::pages::issues::{Item, LISTS, NOTHING, Picked, list, show};

use super::*;

fn issue(n: u32, title: &str, about: &str, said: Vec<(i64, State, &str)>) -> Issue {
    let said: Vec<Said> = said.into_iter().map(|(at, to, text)| Said { at, who: "sea-waves".into(), text: text.into(), to: Some(to) }).collect();
    let last = said.last().map_or(NOW - 9 * HOUR, |s| s.at);
    let state = said.last().and_then(|s| s.to).unwrap_or_default();
    let hand = if said.iter().any(|s| s.to == Some(State::Hand)) { "sea-waves" } else { "" };
    Issue { n, title: title.into(), about: about.into(), by: "plants".into(), at: NOW - 9 * HOUR, last, state, said, hand: hand.into(), moved: "sea-waves".into(), ..Issue::default() }
}
fn made() -> All {
    let mut all = All::made();
    all.issues = vec![
        issue(1, "Dark moon", "Light", vec![]),
        issue(2, "Holes in the sea", "Sea", vec![(NOW - 3 * HOUR, State::Hand, "")]),
        issue(3, "Pad does not shake", "", vec![(NOW - 4 * HOUR, State::Hand, ""), (NOW - 2 * HOUR, State::Review, "No pad here")]),
        issue(4, "Foam", "Sea", vec![(NOW - HOUR, State::Fixed, "Looked at from the shore")]),
        issue(5, "Old idea", "Sea", vec![(NOW - 60 * HOUR, State::Dropped, "")]),
        issue(6, "White ground", "Light", vec![(NOW - 5, State::Hand, ""), (NOW - 4, State::Open, "Still white")]),
    ];
    all.bugs = vec![bug("Too dark", Mend::Open), bug("Too bright", Mend::ToConfirm), bug("Gone", Mend::Done)];
    all
}
fn told(items: &[Item]) -> Vec<(&str, &str)> {
    items.iter().map(|i| (i.under.as_str(), i.short.as_str())).collect()
}

#[test]
fn what_the_owner_is_to_check_comes_first_and_nothing_moves_for_a_word_said() {
    let mut all = made();
    let v = all.view(NOW);
    let to_do = [
        ("Yours to check", "Pad does not shake"),
        ("Yours to check", "Too bright"),
        ("In hand", "Holes in the sea"),
        ("Open", "White ground"),
        ("Open", "Dark moon"),
        ("Open", "Too dark"),
    ];
    assert_eq!(told(&list(&v, 0, "", None)), to_do);
    all.issues[0].said.push(Said { at: NOW, who: "plants".into(), text: "Seen again".into(), to: None });
    all.issues[0].last = NOW;
    let v = all.view(NOW);
    assert_eq!(told(&list(&v, 0, "", None)), to_do, "the one last spoken of stays where it was");
    // Closed: by when they were, a heading a day.
    let closed = list(&v, 1, "", None);
    assert_eq!(closed.iter().map(|i| (i.short.as_str(), i.dropped)).collect::<Vec<_>>(), [("Foam", false), ("Old idea", true), ("Gone", false)]);
    assert!(closed[1].below.starts_with("Dropped, Sea, Sea waves") && closed[0].under != closed[1].under, "{closed:?}");
}

#[test]
fn a_ticket_is_found_by_its_words_its_number_what_was_said_and_its_subject() {
    let v = made().view(NOW);
    let found = |which: usize, words: &str, of: Option<&str>| list(&v, which, words, of).into_iter().map(|i| i.short).collect::<Vec<_>>();
    assert_eq!(found(0, "SEA holes", None), ["Holes in the sea"], "every word, in any order");
    assert_eq!(found(0, "no pad", None), ["Pad does not shake"], "said of it");
    assert_eq!(found(1, "shore", None), ["Foam"]);
    assert_eq!(found(0, "6", None), ["White ground"]);
    assert_eq!(found(0, "", Some("Light")), ["White ground", "Dark moon"], "the bugs of the docs have no such subject");
    assert_eq!(found(0, "", Some(NOTHING)), ["Pad does not shake"]);
    assert_eq!(found(0, "moon", Some("Sea")), Vec::<String>::new());
}

#[test]
fn its_way_says_who_took_it_where_since_it_was_last_opened() {
    let v = made().view(NOW);
    let way = |n: u32| v.tickets.iter().find(|t| t.issue.n == n).expect("there").way.clone().map(|s| (s.name, s.who, s.at));
    let nobody = |name: &'static str| (name, String::new(), At::Ahead);
    let by = |name: &'static str, who: &str, at: At| (name, who.to_string(), at);
    assert_eq!(way(1), [by("Opened", "Plants", At::Done), nobody("In hand"), nobody("Yours to check"), nobody("Fixed")]);
    assert_eq!(way(3), [by("Opened", "Plants", At::Done), by("In hand", "Sea waves", At::Done), by("Yours to check", "Sea waves", At::Now), nobody("Fixed")]);
    assert_eq!(way(4), [by("Opened", "Plants", At::Done), nobody("In hand"), nobody("Yours to check"), by("Fixed", "Sea waves", At::Done)], "what it never was is not said done");
    assert_eq!(way(5)[3], by("Dropped", "Sea waves", At::Done));
    assert_eq!(way(6), [by("Opened again", "Sea waves", At::Done), nobody("In hand"), nobody("Yours to check"), nobody("Fixed")]);
}

/// The number by the page's name is of tickets marked so in the list; the first of them is the one opened, and it stays new until it is left.
#[test]
fn a_ticket_is_new_until_the_owner_goes_on_to_another() {
    let mut all = made();
    all.issues.push(issue(7, "Lamp", "", vec![(NOW - HOUR, State::Review, "By eye")]));
    all.told.away = vec![format!("seen7@{}", NOW - HOUR)];
    let (ctx, v) = (egui::Context::default(), all.view(NOW));
    ui::look::set(&ctx);
    let marked: Vec<String> = list(&v, 0, "", None).into_iter().filter(|i| i.new).map(|i| i.n).collect();
    assert_eq!((v.counts.new, marked), (1, vec!["3".to_string()]), "7 was read");
    assert_eq!(overview::pages::issues::news(&v), "Yours to check, not read yet:\n\n3. Pad does not shake");
    let mut shown = Shown { page: Page::Issues, ..Shown::default() };
    let settled = |shown: &mut Shown| {
        let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 720.0))), ..RawInput::default() };
        let _ = ctx.run_ui(raw, |ui| pages::draw(ui, &v, shown, false));
        shown.asked.drain(..).filter(|a| matches!(a, overview::pages::Asked::Settle(_))).count()
    };
    assert_eq!((settled(&mut shown), settled(&mut shown), &shown.issue), (0, 0, &Some(Picked::Ticket(3))), "open, though 7 stands above it");
    shown.issue = Some(Picked::Ticket(7));
    assert_eq!((settled(&mut shown), settled(&mut shown)), (1, 0));
    shown.issue = Some(Picked::Ticket(3));
    settled(&mut shown);
    shown.page = Page::Plans;
    assert_eq!((settled(&mut shown), settled(&mut shown)), (1, 0), "or leaves the page");
}

/// The page as it is used: the first one opened, the arrows, a button of the lists, a ticket opened from another page.
#[test]
fn the_arrows_and_the_lists_open_tickets_and_one_from_another_page_is_found() {
    let (ctx, v) = (egui::Context::default(), made().view(NOW));
    ui::look::set(&ctx);
    let draw = |shown: &mut Shown, events: Vec<egui::Event>| {
        let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 720.0))), events, ..RawInput::default() };
        let _ = ctx.run_ui(raw, |ui| pages::draw(ui, &v, shown, false));
    };
    let key = |key, pressed| egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::NONE };
    let ticket = |n: u32| Some(Picked::Ticket(n));
    let mut shown = Shown { page: Page::Issues, ..Shown::default() };
    draw(&mut shown, vec![]);
    assert_eq!(shown.issue, ticket(3), "the first, the owner's to check");
    for _ in 0..2 {
        draw(&mut shown, vec![key(egui::Key::ArrowDown, true)]);
        draw(&mut shown, vec![key(egui::Key::ArrowDown, false)]);
    }
    assert_eq!((&shown.issue, &shown.next), (&ticket(2), &ticket(6)), "past the bug of the docs");
    // Written in, the arrows are the words'.
    shown.typing = true;
    draw(&mut shown, vec![key(egui::Key::ArrowDown, true)]);
    draw(&mut shown, vec![key(egui::Key::ArrowDown, false)]);
    assert_eq!(shown.issue, ticket(2));
    // The second button, wherever it stands in its row.
    let press = |at, pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    let closed = (0..60).map(|k| Pos2::new(50.0 + 6.0 * k as f32, 100.0)).any(|at| {
        for events in [vec![egui::Event::PointerMoved(at)], vec![press(at, true)], vec![press(at, false)], vec![]] {
            draw(&mut shown, events);
        }
        shown.which == 1
    });
    assert!(closed && shown.issue == ticket(4), "{:?}", shown.issue);
    // From another page, whatever was sought here.
    (shown.page, shown.sought, shown.about) = (Page::Home, "foam".into(), Some("Sea".into()));
    show(&mut shown, &v, 1);
    draw(&mut shown, vec![]);
    assert_eq!((shown.page, LISTS[shown.which], &shown.issue, shown.sought.as_str(), &shown.about), (Page::Issues, "To do", &ticket(1), "", &None));
}

//! The friends' runs as the Telemetry's page shows them, all made up.
use overview::pages::players::{PLAYERS, on};
use overview::read::players::{Player, Theirs, Told as Brought, told};
use overview::view::players::{Players, brief};

use super::pages_of::clicks;
use super::*;

/// A run begun so long ago: a minute played, then what is given.
fn ran(ago: i64, whole: bool, version: &str, more: &[serde_json::Value]) -> Theirs {
    let mut page = format!(
        "{}\n{}\n{}\n{}\n",
        json!({"t": 0.1, "size": [1600, 900], "facts": {"card": "NVIDIA GeForce RTX 9999, Dx12", "world": "7"}}),
        json!({"t": 0.2, "computer": {"processor": "AMD Ryzen 5 9999X 6-Core Processor"}, "version": version, "fresh": false}),
        json!({"t": 0.3, "settings": {"graphics.quality": "High"}}),
        json!({"t": 0.4, "first": true}),
    );
    for k in 1..=6 {
        page += &format!("{}\n", json!({"t": k * 10, "for": 10.0, "frames": 450, "longest": 30.0, "world": "7", "times": [[22.2, 450]], "ram": [4u64 << 30, 32u64 << 30]}));
    }
    more.iter().for_each(|l| page += &format!("{l}\n"));
    let at = NOW - ago;
    let (run, more) = told(&page, std::path::Path::new(&format!("x:/players/AAA-111/live-{at}.jsonl")), at);
    Theirs { run: Arc::new(run), more: Arc::new(more), whole }
}
fn fault(t: f64, words: &str) -> serde_json::Value {
    json!({"t": t, "fault": format!("Stargate Galaxy, a fault\nfault: {words}\nworld: 7\n")})
}
fn well() -> Vec<serde_json::Value> {
    vec![json!({"t": 70, "end": true, "how": "quit from the menu"}), json!({"closed": 0})]
}
fn brought() -> Brought {
    let one = [fault(61.0, "index 9 of 4 at water.rs:12:5"), json!({"t": 62, "end": false, "how": "a fault"}), json!({"closed": 101})];
    let two = [fault(61.0, "index 31 of 4 at water.rs:12:5"), json!({"t": 62, "end": false, "how": "a fault"}), json!({"closed": 101})];
    let jump = [json!({"t": 80, "for": 10.0, "frames": 450, "times": [[22.2, 450]], "world": "7", "ram": [20u64 << 30, 32u64 << 30]})];
    let jo = Player { code: "AAA-111".into(), name: "Jo".into(), runs: vec![ran(HOUR, true, "0.10.0", &one), ran(2 * HOUR, true, "0.9.0", &well()), ran(3 * HOUR, true, "0.9.0", &[&jump[..], &well()].concat())] };
    let other = Player { code: "BBB-222".into(), name: String::new(), runs: vec![ran(4 * HOUR, true, "0.9.0", &two), ran(5 * HOUR, true, "0.9.0", &[]), ran(6 * HOUR, false, "0.9.0", &[]), ran(7 * HOUR, true, "0.9.0", &[json!({"closed": -1_073_741_819})])] };
    Brought { at: NOW - 3 * MINUTE, players: vec![jo, other] }
}
fn seen(all: &All, span: Span) -> Players {
    view(&all.read(Some(span)), Clock::default(), NOW).runs.and_then(|r| r.players).expect("asked for")
}

#[test]
fn a_fault_met_by_several_is_one_line() {
    let all = All { players: Some(brought()), ..All::made() };
    let p = seen(&all, Span::Week);
    assert_eq!((p.each.len(), p.players, p.asked.as_str()), (7, 2, "the site answered 3 min ago"));
    let told: Vec<(&str, usize, usize, &str)> = p.faults.iter().map(|f| (f.name.as_str(), f.times, f.players, f.since.as_str())).collect();
    assert_eq!(told[0], ("index 9 of 4 at water.rs:12:5", 2, 2, "a0.9.0"), "whatever its figures; 0.9 is before 0.10");
    let rest: Vec<&str> = told[1..].iter().map(|f| f.0).collect();
    assert_eq!(rest, ["Its memory jumped", "Cut short", "Crashed: memory not its own"], "one not whole yet may go on still");
    assert_eq!(p.faults[0].run, 0, "a click opens the last that had it");
    assert_eq!(p.computers.iter().map(|c| (c.name.as_str(), c.rates[0].map(f32::round))).collect::<Vec<_>>(), [("RTX 9999, High", Some(45.0))]);
    assert_eq!((p.each[0].who.as_str(), p.each[0].code.as_str(), p.each[3].who.as_str(), p.each[3].code.as_str()), ("Jo", "AAA-111", "BBB-222", ""));
    assert_eq!(seen(&all, Span::Hour).each.len(), 1);
}

/// "Kept apart from the sessions' runs: neither the targets nor the trends count them."
#[test]
fn the_friends_runs_count_in_nothing_of_ours() {
    let mut all = All::made();
    all.runs = vec![Arc::new(Run { world: "7".into(), tree: "a".into(), at: NOW - HOUR, last: NOW - HOUR, points: vec![Point::default()], ..Run::default() })];
    let of = |all: &All| view(&all.read(Some(Span::Week)), Clock::default(), NOW).runs.expect("asked for");
    let mut with = of(&All { players: Some(brought()), runs: all.runs.clone(), ..All::made() });
    assert!(with.players.take().is_some());
    assert_eq!(with, of(&all));
}

#[test]
fn a_card_and_a_processor_go_by_their_short_names() {
    let of = ["NVIDIA GeForce RTX 4060 Ti, Dx12", "AMD Radeon RX 9070 XT, Vulkan", "AMD Ryzen 7 5800X3D 8-Core Processor", "Intel(R) Core(TM) i7-9700K CPU @ 3.60GHz", "AMD Radeon(TM) Graphics", ""];
    assert_eq!(of.map(brief), ["RTX 4060 Ti", "RX 9070 XT", "Ryzen 7 5800X3D", "i7-9700K", "Graphics", ""]);
}

/// Drawn, one opened and nobody's too; what is opened is still there as the list is read again.
#[test]
fn the_friends_page_and_one_run_of_it_are_drawn() {
    assert!(on(Some(PLAYERS)) && on(Some("Players/AAA-111/live-1")) && !on(Some("Playersx")) && !on(None));
    let (ctx, mut painter, size) = (egui::Context::default(), Painter::default(), [1600, 900]);
    ui::look::set(&ctx);
    let mut pixels = vec![0u32; size[0] * size[1]];
    let mut lit = |v: &View, run: String| {
        let mut shown = Shown { page: Page::Telemetry, span: Span::Week, run: Some(run), ..Shown::default() };
        for _ in 0..3 {
            drawn(&ctx, &mut painter, size, &mut pixels, |ui| pages::draw(ui, v, &mut shown, false));
        }
        pixels.clone()
    };
    let v = |of: Brought| All { players: Some(of), ..All::made() }.view(NOW);
    let (some, none) = (v(brought()), v(Brought::default()));
    let all = [lit(&some, PLAYERS.into()), lit(&none, PLAYERS.into()), lit(&some, format!("Players/AAA-111/live-{}", NOW - HOUR)), lit(&some, format!("Players/AAA-111/live-{}", NOW - 2 * HOUR))];
    for (a, one) in all.iter().enumerate() {
        assert!(all.iter().skip(a + 1).all(|other| other != one), "each has its own page");
    }
}

/// The owner, 2026-12-31: "I do not see the past runs of me and my friend": the window told its reader of a page or a time picked, never of this button.
#[test]
fn a_part_of_a_page_picked_is_told_to_the_reader() {
    let (v, from) = (All::made().view(NOW), Shown { page: Page::Telemetry, span: Span::Week, ..Shown::default() });
    let mut told = overview::reader::Want::default();
    assert!(from.wants_else(&mut told) && !told.players && !from.wants_else(&mut told));
    let on = clicks(&v, &from, 480.0, 18..22).into_iter().find(|s| s.run.as_deref() == Some(PLAYERS)).expect("the button is there");
    assert!(on.wants_else(&mut told) && told.players, "asked for as it is pressed");
    assert!(!on.wants_else(&mut told), "once");
    assert!(from.wants_else(&mut told) && !told.players, "and no more once it is left");
}

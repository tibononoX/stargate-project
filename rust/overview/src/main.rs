//! `overview`: the owner's overview of the Rust project in a window of its own (docs/systems/the-overview.md), no console beside it.
//! `overview --shot=<file.ppm> [--page=sessions|turns|plans|branches|issues|telemetry] [--size=2560x1440] [--all] [--plan=<name>] [--phase=1] [--menu=1] [--ticket=4] [--new] [--branch=<name or commit>] [--run=<part of its file's way>] [--span=<its place in the menu>] [--point=x,y]`: the same drawn once into a picture,
//! the mouse there, no window opened.
//! `overview --time [--size=…]`: how long a look and a picture take, ms, written in `overview-time.txt` where it is run (it has no console to say it in).
//! `overview --tickets --who=<short name>`: the bugs of docs/BUGS.md that are none yet, made tickets; how many, in `overview-tickets.txt`.
//! `overview --lines`: no window; the turns, a line of JSON on its output each time they change, until its input is closed.
//! `overview --icon=<file.ico>`: its shortcut's own picture.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod edges;
mod icon;
mod window;

use overview::clock::now;
use overview::pages::issues::{Picked, begin};
use overview::pages::{Page, Shown};
use overview::read::docs;
use overview::read::issues::{self, Draft};
use overview::read::place::Place;
use overview::reader::{Reader, Want};
use overview::view::runs::SPANS;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let told = |k: &str| args.iter().find_map(|a| a.strip_prefix(&format!("--{k}=")).map(String::from));
    if let Some(file) = told("icon") {
        return written(&file, &icon::file());
    }
    let Some(place) = told("repo").map(|r| Place::of(r.as_ref())).or_else(Place::found) else {
        return eprintln!("The repository was not found: --repo=<its folder>");
    };
    if args.iter().any(|a| a == "--lines") {
        return overview::lines::run(&place);
    }
    if args.iter().any(|a| a == "--tickets") {
        let mut git = overview::read::git::Reading::default();
        let made = issues::convert(&place.issues, &docs::bugs(&git.read(&place.repo).bugs), &told("who").unwrap_or_else(|| "overview".into()), now());
        return written("overview-tickets.txt", format!("{made:?}\n").as_bytes());
    }
    let page = match told("page").as_deref() {
        Some("sessions") => Page::Sessions,
        Some("turns") => Page::Turns,
        Some("plans") => Page::Plans,
        Some("branches") => Page::Branches,
        Some("issues") => Page::Issues,
        Some("telemetry") => Page::Telemetry,
        _ => Page::Home,
    };
    let menu: usize = told("menu").and_then(|m| m.parse().ok()).unwrap_or(0);
    let mut shown = Shown {
        page,
        all: args.iter().any(|a| a == "--all"),
        plan: told("plan").map(|p| p.replace('_', " ")),
        phase: told("phase").and_then(|p| p.parse().ok()),
        which: menu,
        branch: told("branch"),
        span: told("span").and_then(|k| SPANS.get(k.parse::<usize>().ok()?)).map(|s| s.0).unwrap_or_default(),
        ..Shown::default()
    };
    let size = told("size").and_then(|s| s.split_once('x').and_then(|(w, h)| Some([w.parse().ok()?, h.parse().ok()?]))).unwrap_or([2560, 1440]);
    shown.issue = told("ticket").and_then(|n| n.parse().ok()).map(Picked::Ticket);
    if args.iter().any(|a| a == "--new") {
        begin(&mut shown, Draft::default());
    }
    if args.iter().any(|a| a == "--time") {
        return written("overview-time.txt", timed(&place, &shown, size).as_bytes());
    }
    let Some(file) = told("shot") else { return window::run(place, shown) };
    let point = told("point").and_then(|p| p.split_once(',').and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?))));
    let mut reader = Reader::default();
    reader.want = Want { folders: if page == Page::Branches { usize::MAX } else { 0 }, runs: (page == Page::Telemetry).then_some(shown.span) };
    let view = reader.look(&place, now()).unwrap_or_default();
    if let Some(run) = told("run") {
        let of = view.runs.iter().flat_map(|r| &r.each).map(|r| r.run.path.to_string_lossy().into_owned()).find(|p| p.contains(&run));
        shown.run = of.or(Some(run.replace('_', " ")));
    }
    if page == Page::Turns {
        shown.live = overview::live::a_while(5);
    }
    let mut bytes = format!("P6 {} {} 255\n", size[0], size[1]).into_bytes();
    bytes.extend(overview::paint::rgb(&window::still(&view, &shown, size, point)));
    written(&file, &bytes);
}

/// The first look and picture, then the middle of eleven more: a look at the turns alone, one with the sessions, one with all.
fn timed(place: &Place, shown: &Shown, size: [usize; 2]) -> String {
    let took = |f: &mut dyn FnMut()| {
        let t = std::time::Instant::now();
        f();
        t.elapsed().as_secs_f64() * 1000.0
    };
    let middle = |f: &mut dyn FnMut()| {
        let mut all: Vec<f64> = (0..11).map(|_| took(f)).collect();
        all.sort_by(f64::total_cmp);
        all[5]
    };
    let (mut reader, mut at, mut view) = (Reader::default(), now(), None);
    let first = took(&mut || view = reader.look(place, at));
    let mut by = |ms: i64| {
        middle(&mut || {
            at += ms;
            reader.look(place, at);
        })
    };
    let (turns, people, all) = (by(100), by(4000), by(60_000));
    let view = view.unwrap_or_default();
    let mut still = window::Still::new(size);
    let mut shown = shown.clone();
    let opened = took(&mut || still.draw(&view, &mut shown));
    let again = middle(&mut || still.draw(&view, &mut shown));
    format!(
        "a look, ms: the first {first:.0}, the turns {turns:.2}, the sessions with them {people:.2}, all {all:.2}\na picture {size:?}, ms: the first {opened:.0}, again {again:.1}\n"
    )
}

fn written(file: &str, bytes: &[u8]) {
    if let Err(e) = std::fs::write(file, bytes) {
        eprintln!("{file}: {e}");
    }
}

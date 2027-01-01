//! `overview`: the owner's overview of the Rust project in a window of its own (docs/systems/the-overview.md), no console beside it.
//! `overview --shot=<file.ppm> [--page=sessions|turns|plans|game|issues|telemetry|tokens] [--size=2560x1440] [--all] [--down=<units>] [--read] [--plan=<name>] [--phase=1] [--menu=1] [--ticket=4 [--large=0]] [--new] [--branch=<name or commit>] [--came=1|2] [--area=<its place>] [--way] [--played|--live] [--session=<its name in the Claude app>] [--run=<part of its file's way>] [--span=<its place in the menu>] [--point=x,y [--held=x,y]]`: the same drawn once into a picture,
//! the mouse there, no window opened.
//! `overview --renews=<x,y,wide,high,full,keys>`: opened by an older one, in its place (`renew`).
//! `overview --time [--size=…]`: how long a look and a picture take, whole, with the mouse going over it and scrolled, ms, written in `overview-time.txt` where it is run (it has no console to say it in).
//! `overview --tickets --who=<short name>`: the bugs of docs/BUGS.md that are none yet, made tickets; how many, in `overview-tickets.txt`.
//! `overview --cards=<file.json>`: what friends see of the page Game, as it is written for scripts/progress.mjs.
//! `overview --laptop=<its folder>`: the laptop's own small overview (docs/workflow/16-the-laptop.md); by itself, where it lies in that folder.
//! `overview --icon=<file.ico>`: its shortcut's own picture.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod edges;
mod icon;
mod window;

use overview::clock::now;
use overview::pages::issues::{Picked, begin};
use overview::pages::large::Large;
use overview::pages::{Page, Shown};
use overview::read::docs;
use overview::read::issues::{self, Draft};
use overview::read::mine;
use overview::read::place::Place;
use overview::reader::Reader;
use overview::renew;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let told = |k: &str| args.iter().find_map(|a| a.strip_prefix(&format!("--{k}=")).map(String::from));
    if let Some(file) = told("icon") {
        return written(&file, &icon::file());
    }
    // (On the laptop it lies beside what does its jobs there.)
    let beside = std::env::current_exe().ok().and_then(|p| p.parent().filter(|d| d.join("there.mjs").is_file()).map(std::path::Path::to_path_buf));
    let small = told("laptop").map(std::path::PathBuf::from).or(beside).map(|home| Place::small(&home));
    let Some(place) = small.or_else(|| told("repo").map(|r| Place::of(r.as_ref()))).or_else(Place::found) else {
        return eprintln!("The repository was not found: --repo=<its folder>");
    };
    let place = Place { game: mine::home().filter(|_| !place.own && !place.small), ..place };
    if args.iter().any(|a| a == "--tickets") {
        let mut git = overview::read::git::Reading::default();
        let made = issues::convert(&place.issues, &docs::bugs(&git.read(&place.repo).bugs), &told("who").unwrap_or_else(|| "overview".into()), now());
        return written("overview-tickets.txt", format!("{made:?}\n").as_bytes());
    }
    if let Some(file) = told("cards") {
        let seen = Reader::default().look(&place, now()).unwrap_or_default();
        return written(&file, overview::read::friends::cards(&seen.tree).map(|c| c.to_string()).unwrap_or_default().as_bytes());
    }
    let mut shown = renew::shown(&args);
    let page = shown.page;
    let size = told("size").and_then(|s| s.split_once('x').and_then(|(w, h)| Some([w.parse().ok()?, h.parse().ok()?]))).unwrap_or([2560, 1440]);
    if args.iter().any(|a| a == "--new") {
        begin(&mut shown, Draft::default());
    }
    if args.iter().any(|a| a == "--time") {
        return written("overview-time.txt", timed(&place, &shown, size).as_bytes());
    }
    let Some(file) = told("shot") else { return window::run(place, shown, renew::stands(&args)) };
    let [point, held] = ["point", "held"].map(|k| told(k).and_then(|p| p.split_once(',').and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)))));
    // (What is looked at says what is read; which of our own runs is known once they are.)
    shown.run = shown.run.or(told("run").map(|r| r.replace('_', " ")));
    let mut reader = Reader::default();
    reader.ask(shown.want(usize::MAX));
    let mut small = overview::reader::Small::default();
    let mut look = |reader: &mut Reader| if place.small { Some(small.look(&place, now())) } else { reader.look(&place, now()) };
    let mut view = look(&mut reader).unwrap_or_default();
    // (Whether the laptop answers is known at a later look.)
    if view.far.is_some() {
        std::thread::sleep(std::time::Duration::from_millis(1700));
        reader.ask(shown.want(usize::MAX));
        view = look(&mut reader).unwrap_or(view);
    }
    // (All the tokens' records first: with a folder of one's own for what it keeps, STARGATE_OVERVIEW.)
    while args.iter().any(|a| a == "--read") && view.spent.as_ref().is_some_and(|u| u.part.is_some()) {
        view = reader.look(&place, now()).unwrap_or(view);
    }
    shown.down = told("down").and_then(|d| d.parse().ok());
    if let Some(run) = told("run") {
        let of = view.runs.iter().flat_map(|r| &r.each).map(|r| r.run.path.to_string_lossy().into_owned()).find(|p| p.contains(&run));
        shown.run = of.or(shown.run);
    }
    if let Some(k) = told("large").and_then(|k| k.parse().ok()) {
        let of = view.tickets.iter().find(|t| shown.issue == Some(Picked::Ticket(t.issue.n)));
        shown.large = of.and_then(|t| Large::of(&t.issue.files, k));
    }
    if [Page::Turns, Page::Home].contains(&page) {
        shown.live = overview::live::a_while(told("watched").and_then(|n| n.parse().ok()).unwrap_or(5));
        shown.live.far = overview::read::far::look(&place.turns, now());
    }
    let mut bytes = format!("P6 {} {} 255\n", size[0], size[1]).into_bytes();
    bytes.extend(overview::paint::rgb(&window::still(&view, &shown, size, point, held)));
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
    let whole = middle(&mut || {
        still.whole();
        still.draw(&view, &mut shown);
    });
    // (The mouse from place to place down the left, then the wheel turned there.)
    let ppp = ui::look::pixels_per_point(size.map(|s| s as u32));
    let mut y = 0.2;
    let over = middle(&mut || {
        y += 0.05;
        still.done(vec![egui::Event::PointerMoved(egui::pos2(size[0] as f32 * 0.2, size[1] as f32 * y) / ppp)]);
        still.draw(&view, &mut shown);
    });
    let mut way = -1.0;
    let scrolled = middle(&mut || {
        way = -way;
        let delta = egui::vec2(0.0, -120.0 * way);
        still.done(vec![egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta, phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: egui::Modifiers::NONE }]);
        still.draw(&view, &mut shown);
    });
    format!(
        "a look, ms: the first {first:.0}, the turns {turns:.2}, the sessions with them {people:.2}, all {all:.2}\na picture {size:?}, ms: the first {opened:.0}, whole {whole:.1}, the mouse over it {over:.1}, scrolled {scrolled:.1}\n"
    )
}

fn written(file: &str, bytes: &[u8]) {
    if let Err(e) = std::fs::write(file, bytes) {
        eprintln!("{file}: {e}");
    }
}

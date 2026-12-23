//! `overview`: the owner's overview of the Rust project in a window of its own (docs/systems/the-overview.md), no console beside it.
//! `overview --shot=<file.ppm> [--page=now|plan|came|bugs|figures] [--size=2560x1440] [--all] [--dial=1] [--menu=1] [--point=x,y]`: the same drawn once into a picture,
//! the mouse there, no window opened.
//! `overview --time [--size=…]`: how long a look and a picture take, ms, written in `overview-time.txt` where it is run (it has no console to say it in).
//! `overview --icon=<file.ico>`: its shortcut's own picture.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod edges;
mod icon;
mod window;

use overview::clock::now;
use overview::pages::{Page, Shown};
use overview::read::place::Place;
use overview::reader::Reader;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let told = |k: &str| args.iter().find_map(|a| a.strip_prefix(&format!("--{k}=")).map(String::from));
    if let Some(file) = told("icon") {
        return written(&file, &icon::file());
    }
    let Some(place) = told("repo").map(|r| Place::of(r.as_ref())).or_else(Place::found) else {
        return eprintln!("The repository was not found: --repo=<its folder>");
    };
    let page = match told("page").as_deref() {
        Some("plan") => Page::Plan,
        Some("came") => Page::Came,
        Some("bugs") => Page::Bugs,
        Some("figures") => Page::Figures,
        _ => Page::Now,
    };
    let menu: usize = told("menu").and_then(|m| m.parse().ok()).unwrap_or(0);
    let shown = Shown { page, all: args.iter().any(|a| a == "--all"), dial: told("dial").and_then(|d| d.parse().ok()).unwrap_or(0), bugs: menu, came: menu, ..Shown::default() };
    let size = told("size").and_then(|s| s.split_once('x').and_then(|(w, h)| Some([w.parse().ok()?, h.parse().ok()?]))).unwrap_or([2560, 1440]);
    if args.iter().any(|a| a == "--time") {
        return written("overview-time.txt", timed(&place, &shown, size).as_bytes());
    }
    let Some(file) = told("shot") else { return window::run(place, shown) };
    let point = told("point").and_then(|p| p.split_once(',').and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?))));
    let view = Reader::default().look(&place, now()).unwrap_or_default();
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
    let opened = took(&mut || still.draw(&view, shown));
    let again = middle(&mut || still.draw(&view, shown));
    format!(
        "a look, ms: the first {first:.0}, the turns {turns:.2}, the sessions with them {people:.2}, all {all:.2}\na picture {size:?}, ms: the first {opened:.0}, again {again:.1}\n"
    )
}

fn written(file: &str, bytes: &[u8]) {
    if let Err(e) = std::fs::write(file, bytes) {
        eprintln!("{file}: {e}");
    }
}

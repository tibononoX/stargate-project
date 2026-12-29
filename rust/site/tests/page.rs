//! The page round the game, read as text: what it says to a browser that cannot play, and the words of its address that are its own.
use std::path::Path;

fn page(name: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("page").join(name)).expect("the page's file")
}

#[test]
fn firefox_and_a_browser_without_webgpu_are_told_so() {
    let js = page("page.js");
    assert!(js.contains("/firefox|fxios/i.test(navigator.userAgent)"), "Firefox is known");
    assert!(js.contains("runs in Chromium browsers for now"), "Firefox is told");
    let (known, begun) = (js.find("if (firefox) {").expect("Firefox apart"), js.find("load().catch(").expect("the page begins"));
    assert!(known < begun && js.matches("load()").count() == 2, "nothing is loaded in Firefox: it begins there alone, and is written once");
    // (Begun before the last of its own was there, the page stopped at once: 2026-12-23.)
    let last = ["\nconst ", "\nfunction ", "\nasync function ", "\nlet "].iter().filter_map(|w| js.rfind(w)).max();
    assert!(last < Some(known), "it begins once all of its script is there");
    assert!(js.contains("!navigator.gpu") && js.contains("has no WebGPU"), "a browser without WebGPU is told");
}

#[test]
fn the_page_s_own_words_are_not_the_game_s() {
    let js = page("page.js");
    assert!(js.contains("const OWN = ['faults', 'play'];"));
    assert!(js.contains(".filter(([k]) => !OWN.includes(k))"), "what the game is told leaves them out");
}

#[test]
fn the_server_serves_wasm_as_wasm_and_stays_in_its_folder() {
    let s = page("serve.mjs");
    assert!(s.contains("'.wasm': 'application/wasm'"), "streamed compilation needs its type");
    assert!(s.contains("if (!file.startsWith(root)) return res.writeHead(403).end();"));
    assert!(s.contains("'127.0.0.1'"), "this computer alone");
}

/// (The owner, 2026-12-23: "make sure it leave just enough room for the CPU to not be overwhelmed".)
#[test]
fn a_page_s_shaders_leave_the_computer_room() {
    let js = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../draw/src/apart.js")).expect("the shaders' way in a page");
    assert!(js.contains("Math.max(1, threads - Math.ceil(threads / 20) - 1 - jobs)"), "a twentieth of its threads free, one for the page, the jobs' own counted");
    assert!(js.contains("while (busy < atMost && waits.length)"), "no more than that at a time");
}

/// What a page has not, or has otherwise, by the words that ask for it: std's clock, a thread started or put to sleep, another program.
const NOT_THERE: [&str; 6] = ["std::time::Instant", "std::time::SystemTime", "thread::spawn(", "thread::sleep(", "Command::new(", "process::id()"];
/// Files where they may be: a page runs none of it, or does without.
const APART: [&str; 22] = [
    "main.rs", "kept.rs", "stood.rs", "watch.rs", "tries.rs", "shot.rs", "weigh.rs", "views.rs", "pops.rs", "scales.rs", "reference.rs", "tour.rs", "live.rs", "render.rs",
    // (Whoever waits for all of a world with no window; `Pool::rest`, whose page's half does its jobs; the reports' own thread; a file's age.)
    "flown.rs", "boarding.rs", "jobs.rs", "reports.rs", "files.rs",
    // (Its owner's ear in a copy of a session's, asked for by this computer's files alone; the pause between two large things, a computer's job's; what a
    // hidden run shows, on Windows alone.)
    "ear.rs", "laying.rs", "shown.rs",
];
fn sources(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let (path, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
        if path.is_dir() {
            if name != "tests" {
                sources(&path, out);
            }
        } else if name.ends_with(".rs") && name != "tests.rs" && !APART.contains(&&*name) {
            out.push(path);
        }
    }
}
/// (`web_time`'s clock is std's own on a computer.)
#[test]
fn nothing_a_page_lacks_is_asked_for_by_what_it_runs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for c in ["base", "rules", "forms", "world", "packet", "sim", "draw", "ui", "sound", "desk"] {
        sources(&root.join(c).join("src"), &mut files);
    }
    assert!(files.len() > 300, "the game's own files are found: {}", files.len());
    let clock = |l: &str| l.starts_with("use std::time::{") && (l.contains("Instant") || l.contains("SystemTime"));
    let mut wrong = Vec::new();
    for f in files {
        let text = std::fs::read_to_string(&f).expect("a file of ours");
        // (Its tests aside, and its remarks.)
        let code = text.split("#[cfg(test)]").next().unwrap_or("");
        let met = code.lines().map(str::trim_start).filter(|l| !l.starts_with("//") && (clock(l) || NOT_THERE.iter().any(|w| l.contains(w))));
        wrong.extend(met.map(|l| format!("{}: {l}", f.display())));
    }
    assert!(wrong.is_empty(), "a page has none of this (web_time's clock, Pool::rest; or its file told in APART):\n{}", wrong.join("\n"));
}

/// (The owner, 2026-12-24: "you'll need to let the browser use other peripherals like my virpil".)
#[test]
fn a_page_s_controllers_are_read_by_its_own_script() {
    let desk = Path::new(env!("CARGO_MANIFEST_DIR")).join("../desk");
    let read = |f: &str| std::fs::read_to_string(desk.join(f)).expect("the page's reading of them");
    let js = read("src/pads/sticks.js");
    assert!(js.contains("navigator.getGamepads()") && js.contains("g.mapping === 'standard'"), "a stick is not taken for a standard pad");
    assert!(js.contains("requestDevice({ filters: KINDS })") && js.contains("hid.getDevices()"), "one picked, and those picked before, read whole");
    // (gilrs takes every device of a browser for a standard pad: it is not in the page.)
    let manifest = read("Cargo.toml").replace("\r\n", "\n");
    assert!(manifest.contains("[target.'cfg(not(target_arch = \"wasm32\"))'.dependencies]\ngilrs"));
}

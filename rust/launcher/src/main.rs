//! `Stargate Galaxy Launcher.exe` (docs/systems/the-launcher.md), no console beside it. Opened from anywhere else than its own folder, it installs itself.
//! `--remove`: it and the game taken off this computer, asked first (Windows' own list of apps calls it so).
//! Its own words to the next one: `--after` (it is just closing), `--renewed=<sum>`, `--update` (it was bringing one), `--left=<folder>` (it was there before, let go of), `--gone=<folder>` (the same, and no more than that).
//! `--send`: the player's runs sent if they said yes, no window opened.
//! For who tries it: `--home=<folder>`, in place of the player's own, Windows told nothing; `--site=<address>`; `--shot=<file.ppm> [--as=new|looking|coming|moving|ready|picking|offline|stuck|update|settings|asking]
//! [--size=1080x645]`, a picture with no window; `--icon=<file.ico>`.
#![windows_subsystem = "windows"]

mod window;

use std::path::PathBuf;
use std::sync::Arc;

use launcher::home::Home;
use launcher::list::{Branch, KEY, Kind, New, Version};
use launcher::page::{self, Runs, Shown};
use launcher::site::{ADDRESS, Web};
use launcher::work::{AFTER, At, HELD, Offer, SEND, State, UPDATE, Work, alone, removed};
use launcher::{marks, runs, sums};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let told = |name: &str| args.iter().find_map(|a| a.strip_prefix(&format!("--{name}="))).map(String::from);
    let done = if let Some(file) = told("icon") {
        std::fs::write(file, painted::icon::file(page::icon)).map_err(|e| e.to_string())
    } else if let Some(file) = told("shot") {
        shot(&file, &told("as").unwrap_or_default(), &told("size").unwrap_or("1080x645".into()))
    } else if let Some(folder) = told("gone") {
        Home(folder.into()).cleared(HELD).map_err(|e| format!("It couldn't all be removed. Still held: {e}"))
    } else {
        opens(&args, told("home"), &told("site").unwrap_or(ADDRESS.into()), told("renewed"), told("left"))
    };
    if let Err(e) = done {
        marks::said(&e);
        std::process::exit(1);
    }
}

fn opens(args: &[String], place: Option<String>, site: &str, renewed: Option<String>, left: Option<String>) -> Result<(), String> {
    let marked = place.is_none();
    let own = std::env::current_exe().map_err(|e| e.to_string())?;
    // (Its own folder; else, opened from elsewhere, where Windows was told that one is, if it still is.)
    let home = place.map(|p| Home(PathBuf::from(p))).or_else(|| Home::of(&own)).or_else(|| marks::place().map(Home).filter(Home::there)).or_else(Home::usual);
    let home = home.ok_or("Windows gave no folder to keep the game in")?;
    let remove = args.iter().any(|a| a == "--remove");
    let with: Vec<String> = args.iter().filter(|a| a.starts_with("--site=")).cloned().collect();
    let web = Arc::new(Web::to(site).ok_or_else(|| format!("The site's address is wrong: {site}"))?);
    if args.iter().any(|a| a == SEND) {
        // (Nobody waits for it, and nothing is said of a fault: what is left goes at the next opening.)
        if let Some(_held) = runs::alone(&home, false) {
            runs::send(&home, web.as_ref()).ok();
        }
        return Ok(());
    }
    // (Downloaded again though it is here: the one here is opened.)
    let same = || sums::of_file(&own).ok().zip(sums::of_file(&home.launcher()).ok()).is_some_and(|(a, b)| a == b);
    let work = Work {
        site: web.clone(),
        key: KEY.into(),
        own: own.clone(),
        marked,
        renewed,
        updates: args.iter().any(|a| a == UPDATE),
        with: with.clone(),
        way: Arc::default(),
        able: marks::able(),
        state: State::default(),
        home: home.clone(),
    };
    if !remove && !work.installed() && same() {
        return work.opens(&home, &[]).map_err(|e| e.to_string());
    }
    // (Opened by one that is just closing, it waits for it; by the player, the one open comes to the front at once.)
    let after = args.iter().any(|a| a == AFTER) || work.renewed.is_some() || left.is_some();
    let Some(held) = alone(&home, after) else {
        marks::front();
        return Ok(());
    };
    if let Some(old) = left.map(|l| Home(l.into())).filter(|o| o.there() && o.0 != home.0) {
        old.left();
    }
    if !remove && !window::run(work, web, site)? {
        return Ok(());
    }
    if home.played() {
        marks::said("The game is open: close it first.");
        return Ok(());
    }
    let sure = marks::sure(&format!("Uninstall Stargate Galaxy?\n\nYour own files stay, in {}", home.saved().display()));
    if sure {
        removed(&home, marked).map_err(|e| format!("It couldn't all be removed. Still held: {e}"))?;
        drop(held);
    } else {
        drop(held);
        // (Asked for in the window, which is closed: there again.)
        if !remove {
            let place = (!marked).then(|| format!("--home={}", home.0.display()));
            std::process::Command::new(home.launcher()).args(&with).args(place).arg(AFTER).current_dir(&home.0).spawn().ok();
        }
    }
    Ok(())
}

/// What it shows in each of its states, for who looks at it: the words are examples.
fn shot(file: &str, named: &str, size: &str) -> Result<(), String> {
    let size: Vec<usize> = size.split('x').filter_map(|s| s.parse().ok()).collect();
    let [w, h] = size[..] else { return Err("--size=1080x645".into()) };
    let new = |kind, name: &str, says: &str| New { kind, name: name.into(), says: says.into() };
    let version = |version: &str, at, news| Version { version: version.into(), at, news };
    let log = vec![
        version("a0.3.0", 1_798_917_691_000, vec![
            new(Kind::New, "Sand beaches", "Many coasts are real beaches now: pale sand, dunes with grass, and a sea floor that slopes gently from your feet."),
            new(Kind::New, "Landing on small moons", "You can land on the smaller moons."),
            new(Kind::Smoother, "Faster clear ice, Faster cliffs", "Glaciers of clear ice run faster when you stand on them, and so do cliffs when you fly by."),
            new(Kind::Smoother, "Lighter woods in flight", ""),
            new(Kind::Fixed, "Rivers without teeth", "From high up, the great rivers no longer run in zigzags like a saw: they wind."),
        ]),
        version("a0.2.1", 1_798_733_652_000, vec![new(Kind::Fixed, "Surer first loading", "A shader that can't be prepared the usual way no longer stops the game while it loads.")]),
        version("a0.2.0", 1_798_719_600_000, vec![new(Kind::Fixed, "Clean cliff edges", "The orange lines that ran along the cliffs of deserts are gone.")]),
    ];
    let release = Some(("a0.3.0".to_string(), 1_798_917_691_000, log));
    let at = |at| State { at, release: release.clone(), ..State::default() };
    let places = [r"C:\Users\Someone\AppData\Local\Stargate Galaxy", r"D:\Someone's own\Documents\Games\Saves of all of them\Stargate Galaxy"].map(PathBuf::from);
    let mut shown = Shown { offered: Branch::ALL.map(|branch| Offer { branch, version: ["a0.3.0", "a0.4.0-dev"][branch as usize].into(), made: 1_798_617_691_000 }).to_vec(), places, free: [Some(212_000_000_000), Some(1_480_000_000_000)], ..Shown::default() };
    let s = match named {
        "new" => {
            shown.installed = false;
            State { at: At::New, ..State::default() }
        }
        "looking" => State::default(),
        "coming" => at(At::Coming),
        "moving" => {
            shown.settings = true;
            at(At::Moving)
        }
        "update" => State { release: Some(("a0.2.1".into(), 1_798_617_691_000, vec![])), next: release.clone(), ..at(At::Ready) },
        "offline" => State { word: Some("The site can't be reached: this is the last version that came".into()), ..at(At::Ready) },
        "stuck" => State { at: At::Stuck("The site can't be reached. Is this computer online?".into()), ..State::default() },
        "erasing" => {
            (shown.settings, shown.save, shown.erasing) = (true, true, true);
            at(At::Ready)
        }
        "seed" => {
            (shown.settings, shown.save, shown.custom, shown.seed) = (true, true, true, "643809".into());
            shown.runs = Runs { yes: true, code: Some("K7F-42Q".into()), any: true, name: "Someone".into(), ..Runs::default() };
            at(At::Ready)
        }
        "asking" => {
            shown.runs.ask = true;
            at(At::Ready)
        }
        "settings" => {
            (shown.settings, shown.save) = (true, true);
            shown.runs = Runs { yes: true, code: Some("K7F-42Q".into()), any: true, name: "Someone".into(), ..Runs::default() };
            at(At::Ready)
        }
        _ => at(At::Ready),
    };
    let way = if ["coming", "moving"].contains(&named) { [21_400_000, 33_400_000] } else { [0, 0] };
    let pixels = window::still(&s, way, &shown, [w, h], (named == "picking").then_some(page::BRANCH));
    let mut out = format!("P6 {w} {h} 255\n").into_bytes();
    out.extend(painted::paint::rgb(&pixels));
    std::fs::write(file, out).map_err(|e| e.to_string())
}

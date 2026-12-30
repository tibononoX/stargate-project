//! The game away from the repository, as a player has it (`tools/away.mjs` builds it, without `watch`): what it needs lies beside it (`sounds/`,
//! `compiler/`), what it keeps is in a folder of the player's own, and it has no console: what stops it is said in a small window.
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

use world::worlds::{Placed, Which};

/// Whether this is that game. A page is neither: it has no files.
pub const AWAY: bool = cfg!(not(any(feature = "watch", target_arch = "wasm32")));
/// The player's folder, in Windows' own for what a program keeps on this computer alone.
const OWN: &str = "Stargate Galaxy/player";
/// What the launcher says of its two folders, in its own.
const PLACES: &str = "places.json";
/// The player's save, in their own folder: where they are, their ships, their places, what crossed the ground, and the world they begin on. Their settings and the logs are
/// none of it. The launcher erases it whole (launcher/src/home.rs `Home::erases`), and the next start is a new game.
const SAVE: &str = "save";
/// The world each player begins on, in their save (the owner, 2026-12-30: "each player should have a random seed", "tied to the player's save, that they should be able to
/// erase to generate a new one on next start"). (World 3000 is who makes the game's own.)
const FIRST: &str = "world.txt";
/// Seeds drawn from: names short enough to be told to a friend.
const SEEDS: u32 = 1_000_000;

/// The branch's folder in the launcher's, `Live` or `Dev`, of which this very program is `game/<number>/Stargate Galaxy.exe` (launcher/src/home.rs); none for a game put
/// there by hand.
fn launched() -> Option<PathBuf> {
    std::env::current_exe().ok()?.ancestors().nth(3).filter(|d| d.parent().is_some_and(|all| all.join(PLACES).is_file())).map(Path::to_path_buf)
}
/// Where the player chose to have their own files, as the launcher wrote it: this branch's, never the other's.
fn chosen(launched: &Path) -> Option<PathBuf> {
    let said: serde_json::Value = serde_json::from_slice(&std::fs::read(launched.parent()?.join(PLACES)).ok()?).ok()?;
    said["saved"].as_str().map(PathBuf::from).filter(|p| p.is_absolute()).map(|p| p.join(launched.file_name().unwrap_or_default()))
}
/// What is kept to load faster alone, made again when it is lost: with the game, not among the player's own files.
pub fn cache() -> Option<PathBuf> {
    AWAY.then(launched).flatten().map(|d| d.join("cache"))
}
/// The player's folder, made if it is not there: their settings, their places, the logs.
pub fn own() -> Result<PathBuf, String> {
    if let Some(own) = launched().and_then(|d| chosen(&d)) {
        std::fs::create_dir_all(&own).map_err(|e| format!("The folder of your own files can't be opened: {}: {e}", own.display()))?;
        return Ok(own);
    }
    let all = ["LOCALAPPDATA", "XDG_DATA_HOME"].iter().find_map(|n| std::env::var_os(n)).ok_or("no folder to keep the game's settings in")?;
    let own = PathBuf::from(all).join(OWN);
    std::fs::create_dir_all(&own).map_err(|e| format!("{}: {e}", own.display()))?;
    Ok(own)
}
/// Where the save is, of what is kept in `root`: beside all the rest for who works on the game.
pub fn save(root: &Path) -> PathBuf {
    if !AWAY {
        return root.into();
    }
    let save = root.join(SAVE);
    // (It can't be: what is written there then says so.)
    let _ = std::fs::create_dir_all(&save);
    save
}
/// What came with the program, beside it; none, it is not there.
pub fn beside(name: &str) -> Option<PathBuf> {
    AWAY.then(|| std::env::current_exe().ok()).flatten().and_then(|e| there(e.parent()?, name))
}
fn there(folder: &Path, name: &str) -> Option<PathBuf> {
    Some(folder.join(name)).filter(|p| p.exists())
}

/// Whether one can begin there: a person can live on it (`livable`), its land is made (undersea and caverns are not yet), and it is none of the show's.
fn fit(seed: u32) -> bool {
    use rules::environment::{Biome, derive_environment};
    let env = derive_environment(seed);
    let made = !matches!(env.biome, Biome::Undersea | Biome::Cavern | Biome::Icecave);
    made && rules::canon::canon_of(seed).is_none() && rules::limits::livable(&env, &rules::system::star_system(&env, seed))
}
/// The year's mean where one first steps out, °C: from Siberia's coldest towns to the hottest place ever lived in. (What kills is farther: `rules::limits`. But a world's own
/// mean says little of its gate's: of 140 gates on worlds fit to live on, one stood at -63, and a third out of these.)
const MILD: std::ops::RangeInclusive<f64> = -15.0..=36.0;
fn mild(p: &Placed) -> bool {
    let at = &p.gate.place;
    at.livable && !at.make_do && MILD.contains(&at.warmth)
}
/// So many worlds made for their gate to be looked at, at the most, the last of them taken as it is: near half are refused.
const LOOKED: u32 = 8;
/// By chance, the first that is fit.
fn drawn() -> u32 {
    use std::hash::BuildHasher;
    let by = std::hash::RandomState::new();
    (0..10_000u32).map(|n| (by.hash_one(n) % u64::from(SEEDS)) as u32).find(|s| fit(*s)).unwrap_or(3000)
}
/// This player's world, kept in their `save`. None where there is none yet, or where the last run stopped before that world was ever open: one that can't be opened would else keep
/// them out of the game for good.
pub fn first_world(save: &Path, well: bool) -> Option<u32> {
    let kept: Option<u32> = std::fs::read_to_string(save.join(FIRST)).ok().and_then(|t| t.trim().parse().ok());
    kept.filter(|_| well || save.join(crate::resume::FILE).exists())
}
/// The first world of a new save, being drawn: another in its place while its gate is not `mild`, looked at as it is made, behind its loading screen (some 6 s each).
#[derive(Clone, Debug)]
pub struct First {
    save: PathBuf,
    /// The seed drawn last, how many were.
    now: Arc<[AtomicU32; 2]>,
}
impl PartialEq for First {
    fn eq(&self, o: &First) -> bool {
        Arc::ptr_eq(&self.now, &o.now)
    }
}
impl First {
    pub fn new(save: PathBuf) -> First {
        First { save, now: Arc::new([drawn().into(), 1.into()]) }
    }
    pub fn seed(&self) -> u32 {
        self.now[0].load(Relaxed)
    }
    /// The one drawn last, its gate standing: another to make in its place; none: it is theirs from now on.
    pub fn another(&self, made: &Placed) -> Option<Which> {
        let another = self.settles(mild(made)).map(Which::gate);
        if another.is_none() {
            crate::dialling::began_on(self.seed());
        }
        another
    }
    fn settles(&self, mild: bool) -> Option<u32> {
        if mild || self.now[1].fetch_add(1, Relaxed) >= LOOKED {
            // (Not kept, it is drawn again at the next start: said by nobody, and no harm.)
            let _ = std::fs::write(self.save.join(FIRST), self.seed().to_string());
            return None;
        }
        self.now[0].store(drawn(), Relaxed);
        Some(self.seed())
    }
}

/// What it is told where it was told no place, as by a double click: to go on where the player was, on the world they began on (`first`) the first time. After a run that
/// did not end `well`, from its gate again: a place that stops the game would else stop it at every start.
pub fn told(mut args: Vec<String>, well: bool, first: impl FnOnce() -> u32) -> Vec<String> {
    let places = ["--world=", "--from-report=", "--from-run=", "--spot=", "--help"];
    if !args.iter().any(|a| !a.starts_with("--") || places.iter().any(|p| a.starts_with(p))) {
        args.push(format!("--world={}", first()));
        if !args.iter().any(|a| a.starts_with("--resume")) {
            args.push(if well { "--resume" } else { "--resume=new" }.into());
        }
    }
    args
}

/// Held while the game is open, so that a second copy, that would write over the first one's save, does not begin: what holds it; none: another is open. One that is closing is waited for.
pub fn alone(own: &Path) -> Option<Option<std::fs::File>> {
    let mut file = std::fs::OpenOptions::new();
    file.write(true).create(true).truncate(false);
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::share_mode(&mut file, 0);
    for _ in 0..40 {
        match file.open(own.join("open.txt")) {
            Ok(f) => return Some(Some(f)),
            // (Windows' word for a file another program has to itself; anything else, a folder nothing can be written in, is no other copy.)
            Err(e) if e.raw_os_error() == Some(32) => std::thread::sleep(std::time::Duration::from_millis(100)),
            Err(_) => return Some(None),
        }
    }
    None
}
/// Said in a small window: the game is open already.
pub fn open_already() {
    #[cfg(windows)]
    said("Stargate Galaxy is already open.", false);
    #[cfg(not(windows))]
    eprintln!("Stargate Galaxy is already open.");
}

/// What stopped it, said in a small window till it is closed: there is no console to read it in. One line at the most of what went wrong, the rest is in the logs.
pub fn stopped(why: &str, logs: &Path) {
    let text = words(why, logs);
    #[cfg(windows)]
    said(&text, true);
    #[cfg(not(windows))]
    eprintln!("{text}");
}
fn words(why: &str, logs: &Path) -> String {
    let first: String = why.lines().next().unwrap_or_default().chars().take(300).collect();
    format!("Stargate Galaxy had to stop.\n\n{first}\n\nWhat it knew when it stopped is in:\n{}", logs.display())
}
#[cfg(windows)]
#[allow(unsafe_code)] // (Windows' own small window, had by its call alone.)
fn said(text: &str, fault: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_ICONINFORMATION, MB_OK, MB_SETFOREGROUND, MessageBoxW};
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (text, title) = (wide(text), wide("Stargate Galaxy"));
    // SAFETY: both texts end with a zero and outlive the call; it is of no window.
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_OK | MB_SETFOREGROUND | if fault { MB_ICONERROR } else { MB_ICONINFORMATION }) };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::made::Made;
    use base::jobs::Pool;
    use world::worlds::Stand;

    /// A second copy finds the first; once that is closed, it begins. Where nothing can be written, the game is played all the same.
    #[cfg(windows)]
    #[test]
    fn one_copy_is_open_at_a_time() {
        let own = std::env::temp_dir().join(format!("stargate-alone-{}", std::process::id()));
        std::fs::create_dir_all(&own).expect("a folder");
        let first = alone(&own);
        assert!(matches!(first, Some(Some(_))) && alone(&own).is_none());
        drop(first);
        assert!(matches!(alone(&own), Some(Some(_))));
        assert!(matches!(alone(&own.join("nowhere")), Some(None)));
        std::fs::remove_dir_all(&own).expect("gone");
    }

    #[test]
    fn started_by_a_double_click_it_goes_on_where_the_player_was() {
        let of = |a: &str, well: bool| told(a.split_whitespace().map(String::from).collect(), well, || 12).join(" ");
        assert_eq!(of("", true), "--world=12 --resume");
        assert_eq!(of("", false), "--world=12 --resume=new", "a place that stopped it is not gone back to");
        assert_eq!(of("--vulkan", true), "--vulkan --world=12 --resume");
        assert_eq!(of("--resume=new", true), "--resume=new --world=12");
        for place in ["--world=12", "--spot=x", "--from-report=f.txt", "--help", "1km --time=5"] {
            assert_eq!(of(place, true), place, "as it was told");
        }
        let t = crate::told::Told::of(told(Vec::new(), true, || 12).into_iter()).expect("its options");
        assert!(t.window() && t.resume == Some(true) && t.world.is_some() && !t.visit);
        // (As the launcher asks for a seed: launcher/src/work.rs `visit`.)
        let t = crate::told::Told::of(told(vec!["--world=643809".into(), "--visit".into()], true, || 12).into_iter()).expect("its options");
        assert!(t.window() && t.visit && t.resume.is_none() && t.world == Some(Which::gate(643_809)), "at its gate, nothing kept");
    }
    #[test]
    fn each_player_begins_on_a_world_of_their_own() {
        let dir = std::env::temp_dir().join(format!("stargate-first-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let first = First::new(dir.clone());
        assert_eq!((first_world(&dir, true), first.settles(true)), (None, None));
        assert!(fit(first.seed()) && first_world(&dir, true) == Some(first.seed()), "the same at every start");
        assert_eq!(first_world(&dir, false), None, "another where that one stopped the game before it was open");
        std::fs::write(dir.join(crate::resume::FILE), "there").expect("written");
        assert_eq!(first_world(&dir, false), Some(first.seed()), "it had been open: theirs");
        std::fs::remove_dir_all(&dir).expect("cleared");
        let share = (0..2000).filter(|s| fit(*s)).count();
        assert!((1000..1900).contains(&share), "many to draw from: {share} in 2000");
        let many: std::collections::BTreeSet<u32> = (0..50).map(|_| drawn()).collect();
        assert!(many.len() > 45 && !many.contains(&3000), "{many:?}");
    }
    #[test]
    fn one_steps_out_into_the_mild() {
        let pool = Pool::for_this_computer();
        pool.all_hands(true);
        let made = |seed: u32| Made::new(Which::gate(seed), (Stand::Drawn, false, None), 64, (&pool, &mut |_| ())).expect("a world").1;
        assert!(fit(501_221) && !mild(&made(501_221)), "a rock whose gate stands at -63");
        assert!(mild(&made(3000)));
        let dir = std::env::temp_dir().join(format!("stargate-mild-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let first = First::new(dir.clone());
        let tried: Vec<u32> = std::iter::from_fn(|| first.settles(false)).collect();
        assert!(tried.len() == LOOKED as usize - 1 && tried.iter().all(|s| fit(*s)), "another while it is not, but never without end: {tried:?}");
        assert_eq!(first_world(&dir, true), tried.last().copied());
        std::fs::remove_dir_all(&dir).expect("cleared");
    }
    #[test]
    fn what_stops_it_is_said_in_a_few_words() {
        let said = words(&format!("the card was lost\n{}", "trace\n".repeat(50)), Path::new("logs"));
        assert!(said.contains("the card was lost") && !said.contains("trace") && said.ends_with("logs"), "{said}");
        assert!(words(&"x".repeat(5000), Path::new("logs")).len() < 500);
    }
    #[test]
    fn the_players_files_are_where_the_launcher_says() {
        let dir = std::env::temp_dir().join(format!("stargate-places-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let said = |text: &str| {
            std::fs::write(dir.join(PLACES), text).expect("written");
            chosen(&dir.join("Dev"))
        };
        let place = dir.join("mine, à moi");
        assert_eq!(said(&serde_json::json!({ "saved": place }).to_string()), Some(place.join("Dev")));
        assert_eq!((said("{}"), said("not that"), said(r#"{"saved":"a/b"}"#)), (None, None, None));
        std::fs::remove_dir_all(&dir).expect("cleared");
    }
    #[test]
    fn what_is_not_beside_it_is_none() {
        let dir = std::env::temp_dir().join(format!("stargate-away-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sounds")).expect("a folder");
        assert_eq!((there(&dir, "sounds"), there(&dir, "compiler/dxcompiler.dll")), (Some(dir.join("sounds")), None));
        std::fs::remove_dir_all(&dir).expect("cleared");
    }
}

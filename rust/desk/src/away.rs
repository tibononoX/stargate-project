//! The game away from the repository, as a player has it (`tools/away.mjs` builds it, without `watch`): what it needs lies beside it (`sounds/`,
//! `compiler/`), what it keeps is in a folder of the player's own, and it has no console: what stops it is said in a small window.
use std::path::{Path, PathBuf};

/// Whether this is that game. A page is neither: it has no files.
pub const AWAY: bool = cfg!(not(any(feature = "watch", target_arch = "wasm32")));
/// The player's folder, in Windows' own for what a program keeps on this computer alone.
const OWN: &str = "Stargate Galaxy/player";
/// What the launcher says of its two folders, in its own.
const PLACES: &str = "places.json";
/// The world it opens on the first time.
const WORLD: &str = "--world=3000";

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
/// What came with the program, beside it; none, it is not there.
pub fn beside(name: &str) -> Option<PathBuf> {
    AWAY.then(|| std::env::current_exe().ok()).flatten().and_then(|e| there(e.parent()?, name))
}
fn there(folder: &Path, name: &str) -> Option<PathBuf> {
    Some(folder.join(name)).filter(|p| p.exists())
}

/// What it is told where it was told no place, as by a double click: to go on where the player was. After a run that did not end `well`, from the
/// gate again: a place that stops the game would else stop it at every start.
pub fn told(mut args: Vec<String>, well: bool) -> Vec<String> {
    let places = ["--world=", "--from-report=", "--from-run=", "--spot=", "--help"];
    if !args.iter().any(|a| !a.starts_with("--") || places.iter().any(|p| a.starts_with(p))) {
        args.push(WORLD.into());
        if !args.iter().any(|a| a.starts_with("--resume")) {
            args.push(if well { "--resume" } else { "--resume=new" }.into());
        }
    }
    args
}

/// What stopped it, said in a small window till it is closed: there is no console to read it in. One line at the most of what went wrong, the rest is in the logs.
pub fn stopped(why: &str, logs: &Path) {
    let text = words(why, logs);
    #[cfg(windows)]
    said(&text);
    #[cfg(not(windows))]
    eprintln!("{text}");
}
fn words(why: &str, logs: &Path) -> String {
    let first: String = why.lines().next().unwrap_or_default().chars().take(300).collect();
    format!("Stargate Galaxy had to stop.\n\n{first}\n\nWhat it knew when it stopped is in:\n{}", logs.display())
}
#[cfg(windows)]
#[allow(unsafe_code)] // (Windows' own small window, had by its call alone.)
fn said(text: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (text, title) = (wide(text), wide("Stargate Galaxy"));
    // SAFETY: both texts end with a zero and outlive the call; it is of no window.
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_OK | MB_ICONERROR) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn started_by_a_double_click_it_goes_on_where_the_player_was() {
        let of = |a: &str, well: bool| told(a.split_whitespace().map(String::from).collect(), well).join(" ");
        assert_eq!(of("", true), "--world=3000 --resume");
        assert_eq!(of("", false), "--world=3000 --resume=new", "a place that stopped it is not gone back to");
        assert_eq!(of("--vulkan", true), "--vulkan --world=3000 --resume");
        assert_eq!(of("--resume=new", true), "--resume=new --world=3000");
        for place in ["--world=12", "--spot=x", "--from-report=f.txt", "--help", "1km --time=5"] {
            assert_eq!(of(place, true), place, "as it was told");
        }
        let t = crate::told::Told::of(told(Vec::new(), true).into_iter()).expect("its options");
        assert!(t.window() && t.resume == Some(true) && t.world.is_some());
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

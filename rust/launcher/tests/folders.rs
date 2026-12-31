//! The two folders the player chooses: what is refused, what is moved, what is never touched.
use std::fs;
use std::path::{Path, PathBuf};

use launcher::brings::{Fault, Way};
use launcher::folders::{Which, copied, free, game_to, saved_to, saves, taken};
use launcher::home::{Home, LAUNCHER, OLD, OURS};
use launcher::list::Branch;
use launcher::work::alone;

struct Dir(PathBuf);
impl Dir {
    fn new(name: &str) -> Dir {
        let dir = std::env::temp_dir().join(format!("stargate-folders-{name}-{}", std::process::id()));
        fs::remove_dir_all(&dir).ok();
        fs::create_dir_all(&dir).expect("a folder");
        Dir(dir)
    }
    fn put(&self, file: &str, text: &str) -> PathBuf {
        let at = self.0.join(file);
        fs::create_dir_all(at.parent().expect("in a folder")).expect("made");
        fs::write(&at, text).expect("written");
        at
    }
    /// All that is in a folder of it, by name.
    fn all(&self, of: &str) -> Vec<String> {
        fn look(d: &Path, top: &Path, all: &mut Vec<String>) {
            for e in fs::read_dir(d).into_iter().flatten().flatten() {
                all.push(e.path().strip_prefix(top).expect("in it").to_string_lossy().replace('\\', "/"));
                look(&e.path(), top, all);
            }
        }
        let (mut all, top) = (Vec::new(), self.0.join(of));
        look(&top, &top, &mut all);
        all.sort();
        all
    }
    /// The launcher's folder, a game in it, the player's own files where `saved` says.
    fn home(&self, saved: &str) -> Home {
        for (f, t) in [(LAUNCHER, "MZ"), ("Live/release.json", "{}"), ("Live/game/3/Stargate Galaxy.exe", "MZ game"), ("Live/game/3/sounds/a.mp3", "a sound"), ("Dev/cache/x", "fast")] {
            self.put(&format!("old/{f}"), t);
        }
        let home = Home(self.0.join("old"));
        home.saves(&self.0.join(saved)).expect("said");
        for (f, t) in [("Live/settings.json", "{}"), ("Live/save/places.txt", "home"), ("Dev/logs/fault-1.txt", "why"), ("Live/save/tracks/3/4", "steps")] {
            self.put(&format!("{saved}/{f}"), t);
        }
        home
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}
const OWN: [&str; 10] = [
    "Dev", "Dev/logs", "Dev/logs/fault-1.txt", "Live", "Live/save", "Live/save/places.txt", "Live/save/tracks", "Live/save/tracks/3", "Live/save/tracks/3/4", "Live/settings.json",
];

#[test]
fn what_is_picked_gets_a_folder_of_our_name_and_nothing_is_left_of_the_look() {
    let d = Dir::new("picked");
    let (a, other) = (d.0.clone(), d.0.join("elsewhere"));
    let named = a.join("Stargate Galaxy");
    assert_eq!(taken(Which::Game, &a, &other), Ok(named.clone()));
    assert_eq!(taken(Which::Game, &a.join("stargate galaxy"), &other), Ok(a.join("stargate galaxy")), "of that name already");
    assert_eq!(taken(Which::Saved, &a.join("Mes jeux, été"), &other), Ok(a.join("Mes jeux, été").join("Stargate Galaxy")));
    assert_eq!(taken(Which::Saved, &a, &named), Ok(named.join("player")), "the same picked for both");
    assert!(d.all("").is_empty(), "nothing is made before it is asked");
    d.put("mine/Dev/settings.json", "{}");
    assert_eq!(taken(Which::Saved, &a.join("mine"), &other), Ok(a.join("mine")), "their own files are in it already");
    assert!(free(&a.join("not/yet/there")).is_some());
}

#[test]
fn what_would_mix_with_something_else_is_refused() {
    let d = Dir::new("refused");
    let (named, other) = (d.0.join("Stargate Galaxy"), d.0.join("elsewhere"));
    d.put("Stargate Galaxy/thesis.doc", "somebody's");
    assert!(taken(Which::Game, &d.0, &other).is_err(), "something else is there");
    assert_eq!(d.all("Stargate Galaxy"), ["thesis.doc"]);
    let home = d.0.join("g/Stargate Galaxy");
    for name in OURS {
        d.put(&format!("g/Stargate Galaxy/{name}/settings.json"), "{}");
        assert!(taken(Which::Saved, &home.join(name), &home).is_err(), "{name}");
    }
    assert!(taken(Which::Game, Path::new("a/b"), &other).is_err() && taken(Which::Game, &d.0.join("a/../b"), &other).is_err());
    assert!(taken(Which::Game, &named.join("player"), &named.join("player")).is_err(), "the game among the player's own");
    assert!(taken(Which::Saved, Path::new("?:/x"), &other).is_err(), "no such disk");
}

#[test]
fn the_players_files_move_whole_and_the_game_knows_where() {
    let d = Dir::new("saved");
    let home = d.home("s1");
    d.put("s1/not ours.txt", "theirs");
    let to = d.0.join("s2/Stargate Galaxy");
    saved_to(&home, &to, &Way::default()).expect("moved");
    assert_eq!((home.saved(), d.all("s2/Stargate Galaxy").len()), (to.clone(), OWN.len() + 1));
    assert!(!d.0.join("s1").exists());
    // Back, where others' files are by then: they stay, there and here.
    d.put("s1/other.txt", "theirs");
    d.put("s2/Stargate Galaxy/keep/me.txt", "new");
    saved_to(&home, &d.0.join("s1"), &Way::default()).expect("moved back");
    assert!(d.0.join("s1/other.txt").exists() && d.0.join("s1/keep/me.txt").exists() && !to.exists());
    // Some of another time are there: used, none of the two written over.
    d.put("s3/Live/settings.json", "another");
    let said = saved_to(&home, &d.0.join("s3"), &Way::default()).expect("turned to");
    assert!(said.contains("s1") && home.saved() == d.0.join("s3") && d.0.join("s1/Live/settings.json").exists());
    assert_eq!(fs::read_to_string(d.0.join("s3/Live/settings.json")).expect("there"), "another");
}

#[test]
fn a_move_that_fails_leaves_all_as_it_was() {
    let d = Dir::new("fails");
    let home = d.home("s1");
    d.put("s2/Dev/logs/fault-1.txt", "in the way");
    let e = saved_to(&home, &d.0.join("s2"), &Way::default());
    assert!(matches!(e, Err(Fault::Disk(_))), "{e:?}");
    assert_eq!((home.saved(), d.all("s1")), (d.0.join("s1"), OWN.map(String::from).to_vec()));
    assert_eq!((d.all("s2"), fs::read_to_string(d.0.join("s2/Dev/logs/fault-1.txt")).expect("there")), (["Dev", "Dev/logs", "Dev/logs/fault-1.txt"].map(String::from).to_vec(), "in the way".into()));
    let way = Way::default();
    way.stop.store(true, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(copied(&d.0.join("s1"), &d.0.join("new/deep"), |_| true, &way), Err(Fault::Stopped));
    assert!(!d.0.join("new").exists());
}

#[test]
fn the_game_moves_with_its_launcher_and_the_players_files_stay() {
    let d = Dir::new("game");
    let home = d.home("old/player");
    let was = d.all("old");
    let new = game_to(&home, &d.0.join("disk/Stargate Galaxy"), &Way::default()).expect("copied");
    assert_eq!(d.all("old"), was, "nothing goes before the new one is opened");
    assert_eq!((new.there(), new.saved()), (true, d.0.join("old/player")));
    assert!(home.left());
    assert_eq!(d.all("old").len(), OWN.len() + 1, "the player's own alone");
    assert!(new.0.join("Live/game/3/sounds/a.mp3").exists() && new.0.join("Dev/cache/x").exists());
    assert!(game_to(&new, &new.0, &Way::default()).is_err() && new.there(), "to where it is");
    // Its own again, over what a move cut on its way had left there.
    d.put("old/Live/game/3/half", "cut");
    let back = game_to(&new, &d.0.join("old"), &Way::default()).expect("copied");
    assert!(back.there() && !d.0.join("old/Live/game/3/half").exists() && d.0.join("old/player/Live/settings.json").exists());
}
#[test]
fn a_second_launcher_gives_way_at_once_and_one_that_closes_is_waited_for() {
    let d = Dir::new("alone");
    let home = Home(d.0.clone());
    let one = alone(&home, false).expect("the first");
    let asked = std::time::Instant::now();
    assert!(alone(&home, false).is_none());
    assert!(asked.elapsed().as_secs_f32() < 1.0, "the player waits for it");
    std::thread::scope(|s| {
        let next = s.spawn(|| alone(&home, true).is_some());
        std::thread::sleep(std::time::Duration::from_millis(600));
        drop(one);
        assert!(next.join().expect("it ended"));
    });
}

#[test]
fn what_is_still_held_is_waited_for_then_named() {
    use std::os::windows::fs::OpenOptionsExt;
    use std::time::Duration;
    let d = Dir::new("held");
    let home = d.home("old/player");
    d.put(&format!("old/{OLD}"), "it ran");
    let file = d.0.join("old/Live/game/3/sounds/a.mp3");
    // (Shared with nobody, as a program that runs, or one that looks through every file.)
    let hold = || fs::OpenOptions::new().read(true).share_mode(0).open(&file).expect("held");
    let held = hold();
    let said = home.cleared(Duration::from_millis(300)).expect_err("it is held").to_string();
    assert!(said.contains("a.mp3"), "{said}");
    std::thread::scope(|s| {
        s.spawn(move || {
            std::thread::sleep(Duration::from_millis(700));
            drop(held);
        });
        home.cleared(Duration::from_secs(20)).expect("let go of");
    });
    assert_eq!(d.all("old").len(), OWN.len() + 1, "the player's own alone");
}

#[test]
fn a_save_is_erased_whole_and_nothing_else_of_the_players() {
    let d = Dir::new("erased");
    let home = d.home("mine");
    d.put("mine/Dev/save/world.txt", "12");
    assert!(home.has_save(Branch::Live) && home.has_save(Branch::Dev));
    home.erases(Branch::Live).expect("erased");
    assert!(!home.has_save(Branch::Live) && home.has_save(Branch::Dev), "the other branch's is another game");
    assert_eq!(d.all("mine"), ["Dev", "Dev/logs", "Dev/logs/fault-1.txt", "Dev/save", "Dev/save/world.txt", "Live", "Live/settings.json"]);
    assert!(home.erases(Branch::Live).is_err(), "there is none left, and it is said");
}

/// A game put where saves are would take them with it as it goes (its folders have their names): refused, and nothing there touched.
#[test]
fn a_game_never_goes_where_saves_are_nor_inside_itself() {
    let d = Dir::new("over-saves");
    let home = d.home("mine");
    d.put("X/Stargate Galaxy/Live/save/world.txt", "12");
    assert!(taken(Which::Game, &d.0.join("X"), &home.saved()).is_err());
    let way = Way::default();
    assert!(game_to(&home, &d.0.join("X/Stargate Galaxy"), &way).is_err());
    assert_eq!(d.all("X/Stargate Galaxy"), ["Live", "Live/save", "Live/save/world.txt"]);
    // In its own folder of a branch: the one it leaves lets go of all of that.
    let before = d.all("old");
    assert!(game_to(&home, &d.0.join("old/Live/Stargate Galaxy"), &way).is_err());
    assert_eq!(d.all("old"), before);
}

/// A copy of the player's files cut short (the power) is no save: the whole of them is copied the next time.
#[test]
fn a_copy_cut_short_is_not_taken_for_their_files() {
    let d = Dir::new("cut-copy");
    let home = d.home("mine");
    d.put("new/moving.txt", "");
    d.put("new/Live/settings.json", "{ha");
    assert!(!saves(&d.0.join("new")));
    saved_to(&home, &d.0.join("new"), &Way::default()).expect("moved");
    assert_eq!((d.all("new"), home.saved()), (OWN.map(String::from).to_vec(), d.0.join("new")));
    assert_eq!(fs::read_to_string(d.0.join("new/Live/settings.json")).expect("there"), "{}");
}

/// A game that is open is known, whoever opened it: its save is not erased under it.
#[test]
fn a_game_that_is_open_is_known() {
    use std::os::windows::fs::OpenOptionsExt;
    let d = Dir::new("open");
    let home = d.home("mine");
    assert!(!home.played());
    let file = d.put("mine/Live/open.txt", "");
    assert!(!home.played(), "left there by a game that ended");
    let held = fs::File::options().write(true).share_mode(0).open(&file).expect("held");
    assert!(home.playing(Branch::Live) && !home.playing(Branch::Dev) && home.erases(Branch::Live).is_err() && home.has_save(Branch::Live));
    drop(held);
    assert!(!home.played() && home.erases(Branch::Live).is_ok());
}

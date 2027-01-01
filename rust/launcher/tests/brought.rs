//! A release brought to a player's: what is taken, what is refused, what a cut leaves.
#![allow(unsafe_code)] // (A key made and signed with for the tests, by Windows' own calls.)
use std::collections::HashMap;
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use launcher::brings::{Fault, Piece, Site, Way, asked, bring};
use launcher::home::{GAME, Game, Home, LAUNCHER};
use launcher::list::{Branch, Kind, Signed, Told, held, plain};
use launcher::sums;
use launcher::work::{At, Do, Say, State, Work, offered, removed};
use serde_json::{Value, json};
use windows::Win32::Security::Cryptography::*;

const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
fn base64(bytes: &[u8]) -> String {
    let four = |c: &[u8]| {
        let v = c.iter().chain([0, 0].iter()).take(3).fold(0u32, |v, b| v << 8 | u32::from(*b));
        (0..4).map(|k| if k <= c.len() { LETTERS[(v >> (18 - 6 * k) & 63) as usize] as char } else { '=' }).collect::<String>()
    };
    bytes.chunks(3).map(four).collect()
}
/// A key of a test's own.
struct Key(BCRYPT_KEY_HANDLE, String);
// SAFETY: Windows' keys may be used from any thread.
unsafe impl Sync for Key {}
// SAFETY: the same.
unsafe impl Send for Key {}
impl Key {
    fn new() -> Key {
        let (mut k, mut blob, mut long) = (BCRYPT_KEY_HANDLE::default(), [0u8; 72], 0);
        // SAFETY: what is written to outlives the calls.
        unsafe {
            BCryptGenerateKeyPair(BCRYPT_ECDSA_P256_ALG_HANDLE, &mut k, 256, 0).ok().expect("a key");
            BCryptFinalizeKeyPair(k, 0).ok().expect("whole");
            BCryptExportKey(k, None, BCRYPT_ECCPUBLIC_BLOB, Some(&mut blob), &mut long, 0).ok().expect("its public half");
        }
        // (What a P-256 key's file begins with, whoever writes it.)
        let mut der = vec![0x30, 0x59, 0x30, 0x13, 6, 7, 0x2a, 0x86, 0x48, 0xce, 0x3d, 2, 1, 6, 8, 0x2a, 0x86, 0x48, 0xce, 0x3d, 3, 1, 7, 3, 0x42, 0, 4];
        der.extend(&blob[8..]);
        Key(k, base64(&der))
    }
    fn signs(&self, what: &Value) -> Signed {
        let text = what.to_string();
        let sum: Vec<u8> = (0..32).map(|k| u8::from_str_radix(&sums::of(text.as_bytes())[2 * k..2 * k + 2], 16).expect("two digits")).collect();
        let (mut signature, mut long) = ([0u8; 64], 0);
        // SAFETY: what is written to outlives the call.
        unsafe { BCryptSignHash(self.0, None, &sum, Some(&mut signature), &mut long, BCRYPT_FLAGS(0)) }.ok().expect("signed");
        Signed { text, signature: base64(&signature) }
    }
}

/// The site, in memory.
struct Ours {
    told: Mutex<Option<Told>>,
    /// The other branch's.
    dev: Mutex<Option<Told>>,
    files: Mutex<HashMap<String, Vec<u8>>>,
    /// Cuts each answer after so many bytes, so many times.
    cuts: AtomicU32,
    /// How many bytes were given.
    gave: AtomicUsize,
    /// It has no idea of a file's middle.
    whole_only: bool,
}
const CUT: usize = 1000;
impl Ours {
    fn new() -> Ours {
        Ours { told: Mutex::new(None), dev: Mutex::new(None), files: Mutex::default(), cuts: AtomicU32::new(0), gave: AtomicUsize::new(0), whole_only: false }
    }
    fn file(&self, path: &str, raw: &[u8]) -> Value {
        let mut z = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        z.write_all(raw).expect("packed");
        let packed = z.finish().expect("packed");
        let sum = sums::of(&packed);
        let f = json!({ "path": path, "size": raw.len(), "sum": sums::of(raw), "packed": { "how": "gzip", "size": packed.len(), "sum": sum } });
        self.files.lock().expect("free").insert(sum, packed);
        f
    }
    fn gives(&self, key: &Key, number: u64, at: i64, game: Vec<Value>) {
        self.gives_with(key, Branch::Live, number, at, game, vec![]);
    }
    fn gives_with(&self, key: &Key, branch: Branch, number: u64, at: i64, game: Vec<Value>, launcher: Vec<Value>) {
        let release = json!({ "what": "release", "branch": branch, "number": number, "version": format!("{}0.{number}.0", if number == 1 { "" } else { "a" }), "commit": "a".repeat(40), "at": at, "news": [{ "name": "Clear ice", "says": "Clear." }], "parts": { "page": [], "game": game, "launcher": launcher } });
        let told = if branch == Branch::Live { &self.told } else { &self.dev };
        *told.lock().expect("free") = Some(Told { release: key.signs(&release), order: key.signs(&json!({ "what": "order", "branch": branch, "now": number, "at": at })) });
    }
    fn gave(&self) -> usize {
        self.gave.swap(0, Ordering::Relaxed)
    }
}
impl Site for Ours {
    fn now(&self, branch: Branch, _: usize) -> Result<Vec<u8>, Fault> {
        let told = if branch == Branch::Live { &self.told } else { &self.dev };
        told.lock().expect("free").as_ref().map(|t| serde_json::to_vec(t).expect("text")).ok_or(Fault::Nobody)
    }
    fn file(&self, _: Branch, sum: &str, from: u64, take: &mut dyn FnMut(Piece) -> io::Result<()>) -> Result<(), Fault> {
        let all = self.files.lock().expect("free").get(sum).cloned().ok_or(Fault::None)?;
        let mut rest = &all[from as usize..];
        if self.whole_only && from > 0 {
            take(Piece::Anew)?;
            rest = &all;
        }
        let cut = self.cuts.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |c| c.checked_sub(1)).is_ok();
        for p in if cut { &rest[..rest.len().min(CUT)] } else { rest }.chunks(400) {
            self.gave.fetch_add(p.len(), Ordering::Relaxed);
            take(Piece::Of(p))?;
        }
        if cut { Err(Fault::Nobody) } else { Ok(()) }
    }
}
/// The same, held by the thread that works while the test changes it.
struct Shared(Arc<Ours>);
impl Site for Shared {
    fn now(&self, branch: Branch, most: usize) -> Result<Vec<u8>, Fault> {
        self.0.now(branch, most)
    }
    fn file(&self, branch: Branch, sum: &str, from: u64, take: &mut dyn FnMut(Piece) -> io::Result<()>) -> Result<(), Fault> {
        Site::file(&*self.0, branch, sum, from, take)
    }
}

/// A player's folder, gone with this.
struct Place(Home);
impl Place {
    fn new(name: &str) -> Place {
        let dir = std::env::temp_dir().join(format!("stargate-launcher-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).expect("a folder");
        // (Never the player's own of this computer.)
        let home = Home(dir);
        home.saves(&home.0.join("player")).expect("said");
        Place(home)
    }
    fn game(&self) -> Game {
        self.0.game(Branch::Live)
    }
    fn read(&self, number: u64, path: &str) -> Vec<u8> {
        std::fs::read(self.game().folder(number).join(path)).unwrap_or_default()
    }
}
impl Drop for Place {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0.0).ok();
    }
}
fn hurried() -> Way {
    Way { hurried: true, ..Way::default() }
}
fn noise(seed: u32, long: usize) -> Vec<u8> {
    let mut v = seed.wrapping_mul(2_654_435_761) | 1;
    let next = |_| {
        v ^= v << 13;
        v ^= v >> 17;
        v ^= v << 5;
        v as u8
    };
    (0..long).map(next).collect()
}
fn brought(site: &dyn Site, home: &Game, key: &Key) -> Result<u64, Fault> {
    let here = home.here(&key.1);
    let (told, h) = asked(site, home.branch, &key.1, here.as_ref().map_or(0, |h| h.held.ordered))?;
    bring(site, home, &told, &h, here.as_slice(), &hurried(), None)?;
    assert!(home.here(&key.1).is_some_and(|h| h.whole()), "said to be here once it is");
    Ok(h.is.number)
}

#[test]
fn what_node_signs_is_known_here_and_nothing_else() {
    let v: Value = serde_json::from_str(include_str!("signed_by_node.json")).expect("a file of ours");
    let of = |n: &str| v[n].as_str().expect("a text").to_string();
    let (text, signature, key) = (of("text"), of("signature"), of("key"));
    assert!(sums::signed(&text, &signature, &key) && sums::signed(&text, &signature, &format!("{key}\n")));
    assert!(!sums::signed(&format!("{text} "), &signature, &key), "another text");
    assert!(!sums::signed(&text, &signature, &Key::new().1), "another key");
    assert!(!sums::signed(&text, &signature, launcher::list::KEY), "the true key");
    let other = signature.replacen(&signature[..1], if signature.starts_with('A') { "B" } else { "A" }, 1);
    assert!(!sums::signed(&text, &other, &key) && !sums::signed(&text, "", &key), "another signature");
}

#[test]
fn a_release_comes_whole_and_the_next_brings_only_what_changed() {
    let (key, site, place) = (Key::new(), Ours::new(), Place::new("next"));
    let (sound, other) = (noise(1, 60_000), noise(2, 9000));
    let game = |n: u8, more: Option<&[u8]>| {
        let mut all = vec![site.file(GAME, &[b'M', b'Z', n]), site.file("sounds/dhd/a.mp3", &sound)];
        all.extend(more.map(|m| site.file("sounds/b.mp3", m)));
        all
    };
    site.gives(&key, 1, 10, game(1, Some(&other)));
    assert_eq!(brought(&site, &place.game(), &key), Ok(1));
    assert_eq!((place.read(1, GAME), place.read(1, "sounds/dhd/a.mp3") == sound), (vec![b'M', b'Z', 1], true));
    assert!(site.gave() > 60_000);

    site.gives(&key, 2, 20, game(2, None));
    assert_eq!(brought(&site, &place.game(), &key), Ok(2));
    assert!(site.gave() < 200, "the sound was here already");
    assert_eq!((place.read(2, GAME), place.read(2, "sounds/dhd/a.mp3") == sound), (vec![b'M', b'Z', 2], true));
    assert!(!place.game().folder(2).join("sounds/b.mp3").exists(), "what is no more in it is no more here");
    assert!(!place.game().folder(1).exists() && !place.game().coming().exists(), "nothing of the one before stays");
    // Gone back to, by a newer order: a release before, on the owner's word.
    site.gives(&key, 1, 30, game(1, Some(&other)));
    assert_eq!(brought(&site, &place.game(), &key), Ok(1));
}

#[test]
fn a_cut_leaves_what_came_and_the_game_that_was() {
    let (key, mut site, place) = (Key::new(), Ours::new(), Place::new("cut"));
    site.gives(&key, 1, 10, vec![site.file(GAME, b"MZ one")]);
    brought(&site, &place.game(), &key).expect("the first");
    let big = noise(3, 20_000);
    site.gives(&key, 2, 20, vec![site.file(GAME, b"MZ two"), site.file("big", &big)]);
    site.gave();
    site.cuts.store(u32::MAX, Ordering::Relaxed);
    assert_eq!(brought(&site, &place.game(), &key), Err(Fault::Nobody));
    let here = place.game().here(&key.1).expect("still here");
    assert_eq!((here.held.is.number, here.whole(), place.read(1, GAME)), (1, true, b"MZ one".to_vec()));
    let came = site.gave();
    assert!(came > 3 * CUT, "each try went on from where the last was cut: {came}");
    site.cuts.store(0, Ordering::Relaxed);
    assert_eq!(brought(&site, &place.game(), &key), Ok(2));
    assert!(site.gave() < 20_100 - 3 * CUT, "nor is it asked for again the next time");
    assert!(place.read(2, "big") == big);
    // A site, or something before it, that gives no file from its middle.
    site.whole_only = true;
    let more = noise(4, 20_000);
    site.gives(&key, 3, 30, vec![site.file(GAME, b"MZ three"), site.file("big", &more)]);
    site.cuts.store(2, Ordering::Relaxed);
    assert_eq!(brought(&site, &place.game(), &key), Ok(3));
    assert!(place.read(3, "big") == more);
}

#[test]
fn what_was_changed_on_the_way_is_refused() {
    let (key, site, place) = (Key::new(), Ours::new(), Place::new("changed"));
    site.gives(&key, 1, 10, vec![site.file(GAME, b"MZ one")]);
    brought(&site, &place.game(), &key).expect("the first");
    let good = site.file(GAME, &noise(5, 5000));
    let sum = good["packed"]["sum"].as_str().expect("a sum").to_string();
    let changes: [fn(&mut Vec<u8>); 3] = [|f| f[2000] ^= 1, |f| f.extend([0; 900]), |f| f.truncate(3000)];
    for change in changes {
        site.gives(&key, 2, 20, vec![good.clone()]);
        let was = site.files.lock().expect("free").get(&sum).cloned().expect("there");
        change(site.files.lock().expect("free").get_mut(&sum).expect("there"));
        assert!(brought(&site, &place.game(), &key).is_err());
        let here = place.game().here(&key.1).expect("still here");
        assert_eq!((here.held.is.number, place.read(1, GAME)), (1, b"MZ one".to_vec()), "the one before is played on");
        site.files.lock().expect("free").insert(sum.clone(), was);
    }
    // Its list signed, but what is in the pack is another: a fault of who made it, refused too.
    let mut lies = good.clone();
    lies["sum"] = json!("0".repeat(64));
    site.gives(&key, 2, 20, vec![lies]);
    assert!(matches!(brought(&site, &place.game(), &key), Err(Fault::Wrong(_))));
    let mut short = good.clone();
    short["size"] = json!(10);
    site.gives(&key, 2, 20, vec![short]);
    assert!(matches!(brought(&site, &place.game(), &key), Err(Fault::Wrong(_))));
    site.gives(&key, 2, 20, vec![good]);
    assert_eq!(brought(&site, &place.game(), &key), Ok(2), "nothing of all that is in the way");
}

#[test]
fn only_what_the_key_signed_is_taken_and_never_an_older_order() {
    let (key, other, site, place) = (Key::new(), Key::new(), Ours::new(), Place::new("key"));
    let game = vec![site.file(GAME, b"MZ")];
    site.gives(&key, 5, 50, game.clone());
    let old = site.told.lock().expect("free").clone().expect("told");
    site.gives(&other, 6, 60, game.clone());
    assert!(matches!(brought(&site, &place.game(), &key), Err(Fault::Wrong(_))), "another's");
    let others = site.told.lock().expect("free").clone().expect("told");
    *site.told.lock().expect("free") = Some(Told { order: others.order, ..old.clone() });
    assert!(matches!(brought(&site, &place.game(), &key), Err(Fault::Wrong(_))), "another's order");
    site.gives(&key, 6, 60, game);
    let new = site.told.lock().expect("free").clone().expect("told");
    *site.told.lock().expect("free") = Some(Told { order: new.order.clone(), ..old.clone() });
    assert!(matches!(brought(&site, &place.game(), &key), Err(Fault::Wrong(_))), "both ours, of two releases");
    *site.told.lock().expect("free") = Some(new);
    assert_eq!(brought(&site, &place.game(), &key), Ok(6));
    *site.told.lock().expect("free") = Some(old);
    assert!(matches!(brought(&site, &place.game(), &key), Err(Fault::Wrong(_))), "an old one given again");
    assert_eq!(place.game().here(&key.1).map(|h| h.held.is.number), Some(6));
}

#[test]
fn no_name_leaves_its_folder() {
    let key = Key::new();
    let site = Ours::new();
    for bad in ["../a", "/a", "a/../../b", "C:/a", "a\\b", "con", "sub/NUL.txt", "com1.dll", "a.", "a ", ".hidden", "", "a//b", "a:b"] {
        assert!(!plain(bad), "{bad}");
        site.gives(&key, 1, 1, vec![site.file(GAME, b"MZ"), site.file(bad, b"x")]);
        assert!(held(site.told.lock().expect("free").as_ref().expect("told"), Branch::Live, &key.1).is_err(), "{bad}");
    }
    assert!([GAME, LAUNCHER, "sounds/dhd/a-1_b.mp3", "compiler/dxcompiler.dll", "console.txt"].into_iter().all(plain));
    site.gives(&key, 1, 1, vec![site.file(GAME, b"MZ"), site.file("a", b"x"), site.file("A", b"y")]);
    assert!(held(site.told.lock().expect("free").as_ref().expect("told"), Branch::Live, &key.1).is_err(), "Windows takes them for one");
    site.gives(&key, 1, 1, vec![site.file("a", b"x")]);
    assert!(held(site.told.lock().expect("free").as_ref().expect("told"), Branch::Live, &key.1).is_err(), "no game in it");
}

#[test]
fn it_says_so_where_there_is_no_room() {
    let (key, site, place) = (Key::new(), Ours::new(), Place::new("room"));
    site.gives(&key, 1, 1, vec![site.file(GAME, &noise(6, 5000))]);
    let (told, h) = asked(&site, Branch::Live, &key.1, 0).expect("it holds");
    assert!(matches!(bring(&site, &place.game(), &told, &h, &[], &hurried(), Some(1 << 20)), Err(Fault::Disk(_))));
    assert_eq!(site.gave(), 0, "nothing asked for");
}

#[test]
fn a_file_held_a_moment_by_another_is_waited_for() {
    let place = Place::new("held");
    let to = place.0.0.join("release.json");
    std::fs::write(&to, b"old").expect("written");
    // (Opened as few do, shared with nobody: what a look through a new file does for a moment.)
    let held = std::os::windows::fs::OpenOptionsExt::share_mode(std::fs::OpenOptions::new().read(true), 0).open(&to).expect("held");
    let gone = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(400));
        drop(held);
    });
    launcher::home::write_whole(&to, b"new").expect("written once it is let go of");
    gone.join().expect("done");
    assert_eq!(std::fs::read(&to).expect("there"), b"new");
}

/// The thread that does it all: what it told the window, its last state.
fn worked(site: &Arc<Ours>, key: &Key, home: &Home, own: PathBuf, does: &[Do]) -> (Vec<At>, State, bool) {
    let work = working(site, key, home, own);
    let (send, asked) = std::sync::mpsc::channel();
    does.iter().for_each(|d| send.send(d.clone()).expect("heard"));
    drop(send);
    let said = Mutex::new((Vec::new(), State::default(), false));
    work.run(&asked, &|s| {
        let mut said = said.lock().expect("free");
        match s {
            Say::State(s) => {
                said.0.push(s.at.clone());
                said.1 = s;
            }
            Say::Over => said.2 = true,
        }
    });
    said.into_inner().expect("free")
}
fn working(site: &Arc<Ours>, key: &Key, home: &Home, own: PathBuf) -> Work {
    Work {
        home: home.clone(),
        site: Arc::new(Shared(site.clone())),
        key: key.1.clone(),
        own,
        marked: false,
        renewed: None,
        updates: false,
        with: vec![],
        way: Arc::new(hurried()),
        able: true,
        state: State::default(),
    }
}

#[test]
fn with_no_network_the_game_here_is_played_and_a_missing_file_comes_back() {
    let (key, site, place) = (Key::new(), Arc::new(Ours::new()), Place::new("work"));
    let own = place.0.launcher();
    std::fs::write(&own, b"this launcher").expect("written");
    let (_, s, _) = worked(&site, &key, &place.0, own.clone(), &[]);
    assert!(matches!(s.at, At::Stuck(_)), "nothing here, nobody there");
    let sound = noise(7, 3000);
    site.gives(&key, 1, 10, vec![site.file(GAME, b"MZ no program"), site.file("s", &sound)]);
    let (went, s, _) = worked(&site, &key, &place.0, own.clone(), &[]);
    assert_eq!((went, s.word, s.release.map(|r| r.0)), (vec![At::Looking, At::Coming, At::Ready], None, Some("a0.1.0".into())));
    let told = site.told.lock().expect("free").take();
    let (_, s, _) = worked(&site, &key, &place.0, own.clone(), &[]);
    assert_eq!((s.at, s.word.is_some()), (At::Ready, true), "said that it may not be the last one");
    *site.told.lock().expect("free") = told;

    // One gone, one changed though as long: the first found by itself, the second as it is asked to look.
    std::fs::remove_file(place.game().folder(1).join("s")).expect("gone");
    worked(&site, &key, &place.0, own.clone(), &[]);
    assert!(place.read(1, "s") == sound);
    std::fs::write(place.game().folder(1).join("s"), vec![0; 3000]).expect("changed");
    let (_, s, _) = worked(&site, &key, &place.0, own.clone(), &[Do::Mend]);
    assert_eq!((s.at, place.read(1, "s") == sound), (At::Ready, true));
    assert!(s.word.is_some_and(|w| w.contains("One file")));
    // A game Windows will not start: said, and the launcher stays.
    let (_, s, over) = worked(&site, &key, &place.0, own, &[Do::Play(None)]);
    assert_eq!((s.at, over), (At::Ready, false));
    assert!(s.word.is_some_and(|w| w.contains("couldn't be started")));

    std::fs::create_dir_all(place.0.saved()).expect("the player's own");
    removed(&place.0, false).expect("removed");
    std::fs::remove_file(std::env::temp_dir().join(format!("stargate-galaxy-removed-{}.exe", std::process::id()))).ok();
    let left: Vec<_> = std::fs::read_dir(&place.0.0).expect("there").flatten().map(|d| d.file_name()).collect();
    assert_eq!(left, ["player"], "the player's own is never taken");
}

#[test]
fn a_new_launcher_that_cant_be_opened_leaves_the_old_one() {
    let (key, site, place) = (Key::new(), Arc::new(Ours::new()), Place::new("renewed"));
    let own = place.0.launcher();
    std::fs::write(&own, b"this launcher").expect("written");
    site.gives_with(&key, Branch::Live, 1, 10, vec![site.file(GAME, b"MZ")], vec![site.file(LAUNCHER, b"no program at all")]);
    let (_, s, over) = worked(&site, &key, &place.0, own.clone(), &[]);
    assert_eq!((s.at, over, std::fs::read(&own).expect("there")), (At::Ready, false, b"this launcher".to_vec()));
}

/// Told, and no more, till the player asks for it: the game here is played meanwhile, mended by itself as it is.
#[test]
fn an_update_is_told_and_waits_for_the_player() {
    let (key, site, place) = (Key::new(), Arc::new(Ours::new()), Place::new("told"));
    let own = place.0.launcher();
    std::fs::write(&own, b"this launcher").expect("written");
    let (sound, more) = (noise(9, 30_000), noise(10, 30_000));
    site.gives(&key, 1, 10, vec![site.file(GAME, b"MZ one"), site.file("s", &sound)]);
    let (_, s, _) = worked(&site, &key, &place.0, own.clone(), &[]);
    assert_eq!((s.at, s.next), (At::Ready, None), "the first one comes by itself: it was installed for that");
    site.gives_with(&key, Branch::Live, 2, 20, vec![site.file(GAME, b"MZ two"), site.file("s", &more)], vec![site.file(LAUNCHER, b"no program at all")]);
    site.gave();
    let versions = |s: &State| [&s.release, &s.next].map(|r| r.as_ref().map(|r| r.0.clone()));
    let (went, s, _) = worked(&site, &key, &place.0, own.clone(), &[Do::Look]);
    assert_eq!((went.contains(&At::Coming), site.gave()), (false, 0), "nothing of it is brought, the launcher's neither");
    assert_eq!((&s.at, &s.word, versions(&s)), (&At::Ready, &None, [Some("a0.1.0".into()), Some("a0.2.0".into())]));
    // Its changelog: of a list that has none, this one alone; of one that has, every version, a kind of later taken for new.
    assert_eq!(s.next.map(|n| n.2.iter().map(|v| (v.version.clone(), v.news.len())).collect::<Vec<_>>()), Some(vec![("a0.2.0".to_string(), 1)]));
    let kinds = serde_json::from_value::<Vec<Kind>>(json!(["new", "smoother", "fixed", "of later"])).expect("read");
    assert_eq!(kinds, [Kind::New, Kind::Smoother, Kind::Fixed, Kind::New]);
    // A file of the one here gone: it comes back, of the same release.
    std::fs::remove_file(place.game().folder(1).join("s")).expect("gone");
    let (_, s, _) = worked(&site, &key, &place.0, own.clone(), &[]);
    assert_eq!((&s.at, place.read(1, "s") == sound, versions(&s)[1].is_some()), (&At::Ready, true, true));
    // The site has it no more: only the update is left to take.
    std::fs::remove_file(place.game().folder(1).join("s")).expect("gone");
    let old = site.file("s", &sound)["packed"]["sum"].as_str().expect("a sum").to_string();
    site.files.lock().expect("free").remove(&old);
    let (_, s, _) = worked(&site, &key, &place.0, own.clone(), &[]);
    assert!(matches!(s.at, At::Stuck(_)) && s.next.is_some(), "{s:?}");
    let (_, s, over) = worked(&site, &key, &place.0, own.clone(), &[Do::Update]);
    assert_eq!((&s.at, versions(&s), over), (&At::Ready, [Some("a0.2.0".into()), None], false));
    assert!(place.read(2, "s") == more && !place.game().folder(1).exists());

    // Left open, it asks now and then, and says only what is new.
    let mut work = working(&site, &key, &place.0, own);
    work.state.at = At::Ready;
    let said = Mutex::new(Vec::new());
    let hears = |s: Say| said.lock().expect("free").push(s);
    work.glances(&hears);
    assert_eq!(said.lock().expect("free").len(), 0);
    site.gives(&key, 3, 30, vec![site.file(GAME, b"MZ three")]);
    work.glances(&hears);
    work.glances(&hears);
    assert_eq!((said.lock().expect("free").len(), versions(&work.state)[1].as_deref()), (1, Some("a0.3.0")));
    // The site lost in the middle of it: the one here is played, the update is still there to ask for.
    site.cuts.store(u32::MAX, Ordering::Relaxed);
    site.gives(&key, 3, 30, vec![site.file(GAME, &noise(11, 9000))]);
    let (_, s, _) = worked(&site, &key, &place.0, place.0.launcher(), &[Do::Update]);
    assert_eq!((&s.at, s.word.is_some(), versions(&s)), (&At::Ready, true, [Some("a0.2.0".into()), Some("a0.3.0".into())]));
}

/// The launcher stays, and looks for what came out meanwhile.
#[test]
fn a_game_that_ends_gives_the_launcher_back() {
    let (key, site, place) = (Key::new(), Arc::new(Ours::new()), Place::new("played"));
    let own = place.0.launcher();
    std::fs::write(&own, b"this launcher").expect("written");
    // (A program of Windows' that says a word and ends well.)
    let windows = PathBuf::from(std::env::var_os("SystemRoot").expect("Windows"));
    let game = std::fs::read(windows.join("System32/hostname.exe")).expect("there");
    site.gives_with(&key, Branch::Live, 1, 10, vec![site.file(GAME, &game)], vec![site.file(LAUNCHER, b"this launcher")]);
    let (went, s, over) = worked(&site, &key, &place.0, own, &[Do::Play(None)]);
    assert!(went.ends_with(&[At::Ready, At::Playing, At::Looking, At::Ready]), "{went:?}");
    assert_eq!((s.word, over), (None, false));
}

#[test]
fn live_and_dev_are_two_games_in_one_place() {
    let (key, site, place) = (Key::new(), Arc::new(Ours::new()), Place::new("branches"));
    let own = place.0.launcher();
    std::fs::write(&own, b"this launcher").expect("written");
    let sound = noise(8, 30_000);
    let mine = || vec![site.file(LAUNCHER, b"this launcher")];
    site.gives_with(&key, Branch::Live, 4, 40, vec![site.file(GAME, b"MZ live"), site.file("s", &sound)], mine());
    let offers = || offered(site.as_ref(), &place.0, &key.1).iter().map(|o| o.branch).collect::<Vec<_>>();
    assert_eq!(offers(), [Branch::Live], "what is not there is not offered");
    site.gives_with(&key, Branch::Dev, 9, 50, vec![site.file(GAME, b"MZ dev"), site.file("s", &sound)], mine());
    assert_eq!(offers(), Branch::ALL);
    worked(&site, &key, &place.0, own.clone(), &[]);
    site.gave();
    let (went, s, _) = worked(&site, &key, &place.0, own.clone(), &[Do::Turn(Branch::Dev)]);
    assert_eq!((went.last(), s.branch, s.word), (Some(&At::Ready), Branch::Dev, None));
    assert!(site.gave() < 200, "what both have the same is not asked for twice");
    let read = |b: Branch, n: u64| std::fs::read(place.0.game(b).folder(n).join(GAME)).expect("there");
    assert_eq!((read(Branch::Live, 4), read(Branch::Dev, 9)), (b"MZ live".to_vec(), b"MZ dev".to_vec()));
    assert_eq!(place.0.branch(), Branch::Dev, "the one played is the one opened the next time");
    // A new Dev lets go of the old Dev alone; with no network, Live is there still.
    site.gives_with(&key, Branch::Dev, 10, 60, vec![site.file(GAME, b"MZ newer")], vec![]);
    worked(&site, &key, &place.0, own.clone(), &[Do::Update]);
    assert!(!place.0.game(Branch::Dev).folder(9).exists() && place.0.game(Branch::Dev).folder(10).exists());
    site.told.lock().expect("free").take();
    let (_, s, _) = worked(&site, &key, &place.0, own.clone(), &[Do::Turn(Branch::Live)]);
    assert_eq!((s.at, s.release.map(|r| r.0), read(Branch::Live, 4)), (At::Ready, Some("a0.4.0".into()), b"MZ live".to_vec()));

    // Both ours, but of Dev: never taken for Live's.
    *site.told.lock().expect("free") = site.dev.lock().expect("free").clone();
    assert!(matches!(brought(site.as_ref(), &place.game(), &key), Err(Fault::Wrong(_))));
    // A launcher of before the one here, from the other branch: left alone.
    assert_eq!(place.0.launched(), 50);
    site.gives_with(&key, Branch::Live, 5, 45, vec![site.file(GAME, b"MZ live")], vec![site.file(LAUNCHER, b"an older one")]);
    worked(&site, &key, &place.0, own.clone(), &[]);
    assert_eq!(std::fs::read(&own).expect("there"), b"this launcher");
    removed(&place.0, false).expect("removed");
    std::fs::remove_file(std::env::temp_dir().join(format!("stargate-galaxy-removed-{}.exe", std::process::id()))).ok();
    assert!(Branch::ALL.iter().all(|b| !place.0.game(*b).at.exists()), "both go");
}

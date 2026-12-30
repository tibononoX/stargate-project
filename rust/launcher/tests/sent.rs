//! A player's runs: none goes without a yes, nor one begun before it; each goes whole, once, the game over; what they asked to be deleted is.
use std::collections::HashMap;
use std::io::{BufRead, Read, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::sync::Mutex;

use launcher::brings::Fault;
use launcher::home::Home;
use launcher::list::Branch;
use launcher::runs::{self, Answer, LETTERS, Takes, due, ended, forget, send};
use launcher::site::Web;

/// The site as it is to be (docs/rust-plan/17-in-the-browser/07-players-runs.md), in memory: the runs of each player, their names, what it was asked.
#[derive(Default)]
struct Ours {
    runs: Mutex<HashMap<(String, String), Vec<u8>>>,
    names: Mutex<HashMap<String, String>>,
    asked: Mutex<Vec<String>>,
    /// Answers so many times, then no more.
    left: Mutex<Option<usize>>,
    refuses: Mutex<Option<u32>>,
}
impl Ours {
    fn had(&self) -> Vec<(String, String)> {
        let mut all: Vec<_> = self.runs.lock().expect("free").iter().map(|(k, v)| (k.1.clone(), String::from_utf8_lossy(v).into_owned())).collect();
        all.sort();
        all
    }
    fn asked(&self) -> usize {
        std::mem::take(&mut *self.asked.lock().expect("free")).len()
    }
}
fn unpacked(b: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    flate2::read::GzDecoder::new(b).read_to_end(&mut out).expect("packed");
    out
}
impl Takes for Ours {
    fn asks(&self, verb: &str, path: &str, secret: &str, body: &[u8]) -> Result<(u32, Vec<u8>), Fault> {
        self.asked.lock().expect("free").push(format!("{verb} {path}"));
        assert!(secret.len() == 64 && !path.contains(secret), "who they are is never in the address");
        if let Some(n) = self.left.lock().expect("free").as_mut() {
            *n = n.checked_sub(1).ok_or(Fault::Nobody)?;
        }
        if let Some(n) = *self.refuses.lock().expect("free") {
            return Ok((n, vec![]));
        }
        let mut all = self.runs.lock().expect("free");
        if verb == "DELETE" {
            all.retain(|k, _| k.0 != secret);
            self.names.lock().expect("free").remove(secret);
            return Ok((204, vec![]));
        }
        if path == "/galaxy/runs/name" {
            let name = serde_json::from_slice::<serde_json::Value>(body).expect("text")["name"].as_str().expect("a name").to_string();
            self.names.lock().expect("free").insert(secret.into(), name);
            return Ok((200, vec![]));
        }
        assert!(body.len() <= 256 << 10, "a piece is no longer than the site takes");
        let (name, rest) = path.strip_prefix("/galaxy/runs/").expect("a run").split_once("?from=").expect("from where");
        let from: usize = rest.split_once("&of=").expect("of how much").0.parse().expect("a number");
        let run = all.entry((secret.into(), name.into())).or_default();
        let number = if from == run.len() { 200 } else { 409 };
        if number == 200 {
            run.extend(unpacked(body));
        }
        Ok((number, format!("{{\"has\":{}}}", run.len()).into_bytes()))
    }
}

struct Place(Home);
impl Place {
    fn new(name: &str) -> Place {
        let dir = std::env::temp_dir().join(format!("stargate-sent-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).expect("a folder");
        let home = Home(dir);
        home.saves(&home.0.join("player")).expect("said");
        Place(home)
    }
    fn wrote(&self, branch: Branch, began: i64, text: &str) -> PathBuf {
        let folder = runs::folder(&self.0, branch);
        std::fs::create_dir_all(&folder).expect("made");
        let file = folder.join(format!("{began:014}.jsonl"));
        std::fs::write(&file, text).expect("written");
        file
    }
    fn says(&self, yes: bool, at: i64) -> Answer {
        let mut a = Answer::of(&self.0);
        a.says(yes, at).expect("a secret");
        a.keep(&self.0).expect("kept");
        a
    }
}
impl Drop for Place {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0.0).ok();
    }
}
const RUN: &str = "{\"t\":0.0}\n{\"end\":true}\n";

#[test]
fn nothing_goes_without_a_yes_nor_what_was_before_it() {
    let (site, place) = (Ours::default(), Place::new("yes"));
    place.wrote(Branch::Live, 100, RUN);
    assert!(!due(&place.0), "nobody answered");
    assert_eq!((send(&place.0, &site).ok(), site.asked()), (Some(0), 0));
    place.says(false, 50);
    assert_eq!((due(&place.0), send(&place.0, &site).ok(), site.asked()), (false, Some(0), 0));
    place.says(true, 200);
    assert_eq!((due(&place.0), send(&place.0, &site).ok(), site.asked()), (false, Some(0), 0), "begun before the yes");

    place.wrote(Branch::Live, 300, RUN);
    place.wrote(Branch::Dev, 250, "of dev\n");
    assert!(due(&place.0));
    assert_eq!(send(&place.0, &site).ok(), Some(2));
    assert_eq!(site.had(), [("dev-250".into(), "of dev\n".into()), ("live-300".into(), RUN.into())], "the very files");
    site.asked();
    assert_eq!((due(&place.0), send(&place.0, &site).ok(), site.asked()), (false, Some(0), 0), "each once");
    // Off, then on again: what was played between the two is never sent.
    place.says(false, 400);
    place.wrote(Branch::Live, 500, RUN);
    place.says(true, 600);
    assert_eq!((due(&place.0), send(&place.0, &site).ok(), site.asked()), (false, Some(0), 0));
    // An answer that can't be read is none.
    std::fs::write(place.0.0.join("runs.json"), "{\"yes\":tr").expect("cut");
    place.wrote(Branch::Live, 700, RUN);
    assert!(!due(&place.0) && Answer::of(&place.0).open());
}

#[test]
fn a_long_run_goes_in_pieces_and_goes_on_from_where_it_was_cut() {
    let (site, place) = (Ours::default(), Place::new("long"));
    place.says(true, 0);
    // (Numbers with no order in them, which pack badly: the pieces are then shorter.)
    let mut v = 1u64;
    let line = |k: usize| {
        v = v.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        format!("{{\"t\":{k},\"v\":\"{v:016x}{:016x}\"}}\n", v.rotate_left(23).wrapping_mul(0x9e37_79b9_7f4a_7c15))
    };
    let all: String = (0..60_000).map(line).collect();
    place.wrote(Branch::Live, 1, &all);
    *site.left.lock().expect("free") = Some(3);
    assert!(send(&place.0, &site).is_err());
    let came = site.had()[0].1.clone();
    assert!(came.len() > 100_000 && all.starts_with(&came) && came.ends_with('\n') && came.len() < all.len(), "{} of {}", came.len(), all.len());
    assert!(due(&place.0), "what is left waits");
    *site.left.lock().expect("free") = None;
    assert_eq!(send(&place.0, &site).ok(), Some(1));
    assert!(site.had() == [("live-1".to_string(), all)], "whole, nothing twice");
}

#[test]
fn a_run_still_played_waits_and_one_the_site_refuses_is_not_asked_again() {
    let (site, place) = (Ours::default(), Place::new("played"));
    place.says(true, 0);
    let file = place.wrote(Branch::Live, 5, "{\"t\":0.0}\n{\"cut");
    // (As the game holds it: whoever else may read it, and it writes.)
    let held = std::fs::OpenOptions::new().append(true).share_mode(7).open(&file).expect("open");
    assert_eq!((send(&place.0, &site).ok(), site.asked()), (Some(0), 0));
    drop(held);
    ended(&place.0, Branch::Live, 4, Some(-1_073_741_819));
    assert_eq!(std::fs::read_to_string(&file).expect("there"), "{\"t\":0.0}\n{\"cut\n{\"closed\":3221225477}\n", "Windows' own number");
    ended(&place.0, Branch::Live, 6, Some(0));
    assert_eq!(std::fs::read_to_string(&file).expect("there").matches("closed").count(), 1, "never said of a run before it");
    for (number, again) in [(503, true), (429, true), (404, true), (413, false)] {
        *site.refuses.lock().expect("free") = Some(number);
        send(&place.0, &site).ok();
        assert_eq!(due(&place.0), again, "{number}");
    }
}

#[test]
fn the_nickname_goes_when_it_is_changed_and_all_is_deleted_when_it_is_asked() {
    let (site, place) = (Ours::default(), Place::new("name"));
    let name = |n: &str| {
        let mut a = Answer::of(&place.0);
        a.named(n);
        a.keep(&place.0).expect("kept");
        a
    };
    assert_eq!(place.says(true, 0).nickname, "", "none that they did not write");
    assert_eq!(name(&format!("  a\nb{}", "x".repeat(40))).nickname.chars().count(), LETTERS);
    name("Shol'va");
    assert!(!due(&place.0), "a name alone is of no use to anyone");
    place.wrote(Branch::Live, 5, RUN);
    send(&place.0, &site).expect("sent");
    let names = || site.names.lock().expect("free").values().cloned().collect::<Vec<_>>();
    assert_eq!((names(), due(&place.0)), (vec!["Shol'va".to_string()], false));
    name("");
    assert!(due(&place.0));
    send(&place.0, &site).expect("sent");
    assert_eq!(names(), [""], "emptied, it is so there too");

    assert!(runs::any(&place.0));
    *site.refuses.lock().expect("free") = Some(502);
    assert!(forget(&place.0, &site).is_err() && runs::any(&place.0), "not deleted, not said to be");
    *site.refuses.lock().expect("free") = None;
    let waits = place.wrote(Branch::Live, 6, RUN);
    forget(&place.0, &site).expect("deleted");
    assert_eq!((site.had().len(), names().len(), runs::any(&place.0), due(&place.0)), (0, 0, false, false), "nor is what waited sent");
    assert!(waits.exists(), "their own files are theirs");
    assert!(Answer::of(&place.0).yes(), "the next games go on being sent");
}

#[test]
fn it_is_asked_at_two_openings_and_no_more_and_the_code_is_of_the_secret_alone() {
    let place = Place::new("asked");
    let mut a = Answer::of(&place.0);
    assert_eq!((a.open(), a.code()), (true, None));
    a.seen();
    assert!(a.open(), "shut without a word: once more");
    a.seen();
    assert!(!a.open() && !a.yes(), "no word is a no");
    a.says(true, 9).expect("a secret");
    let code = a.code().expect("one");
    assert!(code.len() == 7 && code.as_bytes()[3] == b'-' && a.yes() && !a.open(), "{code}");
    a.keep(&place.0).expect("kept");
    a.says(false, 10);
    a.says(true, 11);
    assert_eq!((a.code(), Answer::of(&place.0).code()), (Some(code.clone()), Some(code)), "the same player");
    // (What the site is to work out the same way: the sum's first six bytes, five bits of each.)
    std::fs::write(place.0.0.join("runs.json"), format!("{{\"secret\":\"{}\"}}", "0".repeat(64))).expect("written");
    assert_eq!(Answer::of(&place.0).code().as_deref(), Some("00V-HHN"));
}

/// Over a real connection, by Windows' own way: the verb, whose it is, the bytes, the answer.
#[test]
fn what_is_sent_arrives_as_it_was() {
    let door = std::net::TcpListener::bind("127.0.0.1:0").expect("a door");
    let web = Web::to(&format!("http://127.0.0.1:{}", door.local_addr().expect("its number").port())).expect("an address");
    let site = std::thread::spawn(move || {
        let one = |s: std::net::TcpStream| {
            let mut from = std::io::BufReader::new(s.try_clone().expect("twice"));
            let (mut head, mut long) = (Vec::new(), 0);
            loop {
                let mut line = String::new();
                from.read_line(&mut line).expect("a line");
                if line.trim().is_empty() {
                    break;
                }
                let low = line.trim().to_lowercase();
                long = low.strip_prefix("content-length: ").map_or(long, |n| n.parse().expect("a number"));
                head.push(line.trim().to_string());
            }
            let mut body = vec![0; long];
            from.read_exact(&mut body).expect("the body");
            (&s).write_all(b"HTTP/1.1 409 Conflict\r\nContent-Length: 9\r\nConnection: close\r\n\r\n{\"has\":7}").expect("answered");
            (head, body)
        };
        (0..2).map(|_| one(door.accept().expect("asked").0)).collect::<Vec<_>>()
    });
    let body: Vec<u8> = (0..200_000u32).map(|k| (k * 7 % 251) as u8).collect();
    let answered = web.asks("PUT", "/galaxy/runs/live-5?from=0&of=9", "abc", &body).ok();
    assert_eq!(answered, Some((409, b"{\"has\":7}".to_vec())));
    assert_eq!(web.asks("DELETE", "/galaxy/runs", "abc", &[]).ok().map(|a| a.0), Some(409));
    let seen = site.join().expect("ended");
    assert!(seen[0].0[0].starts_with("PUT /galaxy/runs/live-5?from=0&of=9 ") && seen[0].0.iter().any(|l| l == "X-Player: abc"), "{:?}", seen[0].0);
    assert!(seen[0].1 == body && seen[1].0[0].starts_with("DELETE /galaxy/runs ") && seen[1].1.is_empty());
}

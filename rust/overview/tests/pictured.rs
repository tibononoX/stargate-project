//! The sessions' pictures kept small: those they showed the owner, by their records' lines; those handed over with a finished piece (scripts/turnPictures.mjs).
use std::path::{Path, PathBuf};

use overview::read::pictured::{ROOM, Reading, Sent, sent};
use overview::read::place::Place;
use serde_json::json;

struct Dir(PathBuf);
impl Dir {
    fn made(name: &str) -> Dir {
        let dir = std::env::temp_dir().join(format!("overview-{name}-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("turns/pictures")).expect("a folder");
        Dir(dir)
    }
    fn place(&self) -> Place {
        Place { turns: self.0.join("turns"), told: self.0.join("told"), ..Place::of(&self.0) }
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn draw(file: &Path, size: [u32; 2]) {
    image::RgbImage::from_fn(size[0], size[1], |x, y| image::Rgb([(x % 256) as u8, (y % 256) as u8, 90])).save(file).expect("a picture");
}
/// What stands in the folder of those kept, its list left out.
fn kept(d: &Dir) -> usize {
    std::fs::read_dir(d.0.join("told/pictures")).expect("kept").flatten().filter(|e| e.path().extension().is_some_and(|x| x == "jpg")).count()
}

#[test]
fn what_a_session_showed_is_read_from_its_record() {
    let line = |files: &[&str], more: serde_json::Value| {
        let mut v = json!({ "type": "assistant", "timestamp": "2026-12-25T10:00:00.000Z", "cwd": "x:/repo", "message": { "content": [
            { "type": "text", "text": "Here" },
            { "type": "tool_use", "name": "SendUserFile", "input": { "files": files, "caption": "The sea at dusk" } },
        ] } });
        v.as_object_mut().expect("a line").extend(more.as_object().expect("more").clone());
        serde_json::to_vec(&v).expect("a line")
    };
    let s = sent(&line(&["a.png", "notes.md", "y:/b.JPG"], json!({})), "id").expect("shown");
    assert_eq!((s.who.as_str(), s.words.as_str()), ("id", "The sea at dusk"));
    assert_eq!(s.files.iter().map(|f| f.0.clone()).collect::<Vec<_>>(), [Path::new("x:/repo").join("a.png"), "y:/b.JPG".into()]);
    assert_eq!(sent(&line(&["notes.md"], json!({})), "id"), None, "no picture");
    assert_eq!(sent(&line(&["a.png"], json!({ "isSidechain": true })), "id"), None, "a helper shows the owner nothing");
}

#[test]
fn pictures_are_kept_small_once_and_the_oldest_go() {
    let d = Dir::made("pictured");
    let place = d.place();
    let (wide, small) = (d.0.join("wide.png"), d.0.join("small.png"));
    draw(&wide, [3200, 1000]);
    draw(&small, [300, 200]);
    let shown =
        |at: i64, files: &[&PathBuf]| Sent { at, who: "a".into(), words: "The sea".into(), files: files.iter().map(|f| ((*f).clone(), [0; 2])).collect(), ..Sent::default() };
    let mut r = Reading::default();
    r.read(&place, vec![shown(20, &[&wide, &small, &d.0.join("gone.png")])], ROOM, true);
    let first = r.kept();
    assert_eq!(first[0].files.iter().map(|f| f.1).collect::<Vec<_>>(), [[1600, 500], [300, 200]], "made small, what is gone left out");
    // Handed over by the script: its copies are cleared away once they are kept.
    let inbox = place.turns.join("pictures");
    draw(&inbox.join("7-1.png"), [640, 360]);
    let told = json!({ "at": 30, "who": "plants", "words": "", "note": "Plants: abc1234", "files": ["7-1.png"] });
    std::fs::write(inbox.join("7-1.json"), told.to_string()).expect("handed over");
    r.read(&place, vec![shown(20, &[&wide])], ROOM, true);
    let both = r.kept();
    assert_eq!(both.iter().map(|s| (s.at, s.note.as_str(), s.files.len())).collect::<Vec<_>>(), [(20, "", 2), (30, "Plants: abc1234", 1)], "met again, it is not kept twice");
    assert_eq!((std::fs::read_dir(&inbox).expect("the inbox").count(), wide.exists(), kept(&d)), (0, true, 3), "what a session showed is its own");
    // Another start of the program reads them back as they were.
    let mut again = Reading::default();
    again.read(&place, Vec::new(), ROOM, true);
    assert_eq!(again.kept(), both);
    // The same one shown and handed over is one picture: told by the file of the first.
    let (mut same, dir) = (Reading::default(), Dir::made("pictured-same"));
    draw(&dir.0.join("turns/pictures/8-1.png"), [300, 200]);
    let told = json!({ "at": 50, "who": "plants", "words": "", "note": "Plants: abc1234", "files": ["8-1.png"] });
    std::fs::write(dir.0.join("turns/pictures/8-1.json"), told.to_string()).expect("handed over");
    same.read(&dir.place(), vec![shown(40, &[&wide, &small])], ROOM, true);
    let all = same.kept();
    assert_eq!((all.len(), &all[1].files[0]), (2, &all[0].files[1]), "one picture, by one name");
    assert_ne!(all[0].files[0].0, all[0].files[1].0);
    // With no room for all, the oldest go; the last stays, however large.
    again.read(&place, vec![shown(40, &[&small])], 1, true);
    assert_eq!((again.kept().iter().map(|s| s.at).collect::<Vec<_>>(), kept(&d)), (vec![40], 1));
}

/// A page made into a picture takes nothing from the window; what cannot be kept stays where it was handed over; and what another window kept meanwhile is not lost.
#[test]
fn nothing_handed_over_is_lost() {
    let d = Dir::made("handed");
    let place = d.place();
    let inbox = place.turns.join("pictures");
    let there = || std::fs::read_dir(&inbox).expect("the inbox").count();
    draw(&inbox.join("7-1.png"), [640, 360]);
    std::fs::write(inbox.join("7-1.json"), json!({ "at": 30, "who": "plants", "note": "abc1234", "files": ["7-1.png"] }).to_string()).expect("handed over");
    let mut r = Reading::default();
    r.read(&place, Vec::new(), ROOM, false);
    assert_eq!((r.kept().len(), there()), (0, 2), "only looked at");
    std::fs::create_dir_all(&place.told).expect("a folder");
    std::fs::write(place.told.join("pictures"), "in the way").expect("a file");
    r.read(&place, Vec::new(), ROOM, true);
    assert_eq!((r.kept().len(), there()), (0, 2), "not kept: still there");
    std::fs::remove_file(place.told.join("pictures")).expect("moved");
    r.read(&place, Vec::new(), ROOM, true);
    assert_eq!((r.kept().len(), there()), (1, 0));
    // Two windows, as one is renewed; and a conversation copied, whose two records have the same line.
    let mut other = Reading::default();
    other.read(&place, Vec::new(), ROOM, true);
    let small = d.0.join("small.png");
    draw(&small, [300, 200]);
    let shown = |who: &str| vec![Sent { at: 40, who: who.into(), words: "The sea".into(), files: vec![(small.clone(), [0; 2])], ..Sent::default() }];
    r.read(&place, shown("a"), ROOM, true);
    other.read(&place, shown("b"), ROOM, true);
    assert_eq!(other.kept().iter().map(|s| s.who.clone()).collect::<Vec<_>>(), ["plants", "a", "b"]);
    assert_eq!(kept(&d), 2, "the same picture, once");
    other.read(&place, shown("c"), 1, true);
    assert_eq!((other.kept().len(), kept(&d)), (1, 1), "the older go, not what the last has too");
}

//! The show's resources as the tool shows them: which pictures, by their tags and their video, and their tags changed at a click, undone.
use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use egui::{Event, Key, Modifiers, Rect, pos2, vec2};
use frames::gallery::{Gallery, Whence};
use frames::names::titled;
use frames::probe::Tools;
use frames::resources::{Files, INDEX, Kept, Of, Shelf, TAGS, change, load, pictures_in, read_shelf, tags_of};
use frames::{FrameTiles, Msg, Sent};
use serde_json::json;

fn folder(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("frames-shelf-{}-{test}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).ok();
    dir
}

fn channel() -> (Sent, mpsc::Receiver<Msg>) {
    let (tx, rx) = mpsc::channel();
    (Arc::new(move |m| drop(tx.send(m))), rx)
}

const VIDEO: &str = r"M:\Stargate SG-1\S05E17 - Impact (Fail Safe).mkv";

/// Three pictures: two frames of a video, tagged; one put in by hand, not.
fn three(root: &Path) {
    for f in ["pictures/a.png", "pictures/b.png", "pictures/c.png"] {
        std::fs::create_dir_all(root.join(f).with_file_name("")).ok();
        std::fs::write(root.join(f), b"x").ok();
    }
    let frame = |file: &str, n: u64, tags: &[&str]| json!({ "file": file, "tags": tags, "source": VIDEO, "video": "S05E17 - Impact (Fail Safe).mkv", "frame": n, "seconds": n as f64 / 25.0, "note": "seen from under" });
    std::fs::write(root.join(TAGS), json!([{ "tag": "Gate", "by": "owner" }, { "tag": "DHD", "by": "claude" }]).to_string()).ok();
    std::fs::write(root.join(INDEX), json!([frame("pictures/a.png", 50, &["gate"]), frame("pictures/b.png", 100, &["Gate", "DHD"])]).to_string()).ok();
}

#[test]
fn every_picture_of_the_resources_is_found_those_put_in_by_hand_too() {
    let root = folder("found");
    for f in ["pictures/b.png", "mine/art/A.JPG", "mine/notes.txt", ".hidden/c.png", "d.webp", "index.json"] {
        std::fs::create_dir_all(root.join(f).with_file_name("")).ok();
        std::fs::write(root.join(f), b"x").ok();
    }
    let files = pictures_in(&root);
    let (sent, got) = channel();
    let mut g = Gallery::new(&Tools::default(), root.clone(), &sent);
    let listed = match got.recv_timeout(Duration::from_secs(10)) {
        Ok(Msg::Listed(r, f)) if r == root => f,
        _ => Vec::new(),
    };
    g.listed(listed);
    let mut shelf = Shelf::new(root.clone());
    let of = Of { source: VIDEO.into(), name: titled("S05E17 - Impact (Fail Safe).mkv", VIDEO), frame: 3, seconds: 0.12 };
    shelf.put(vec![
        Kept { file: "mine/art/A.JPG".into(), tags: vec!["DHD".into(), "night".into()], ..Kept::default() },
        Kept { file: "d.webp".into(), tags: vec!["dhd".into()], of: Some(of.clone()), ..Kept::default() },
    ]);
    let all = g.shown(&shelf);
    g.filter.tags = ["DHD".to_string()].into();
    let with_dhd = g.shown(&shelf);
    g.filter.tags.insert("night".to_string());
    let with_both = g.shown(&shelf);
    g.filter.bare = true;
    let bare = g.shown(&shelf);
    (g.filter.bare, g.filter.tags) = (false, Default::default());
    g.filter.whence = Whence::Video(of.name.clone());
    let of_video = g.shown(&shelf);
    g.filter.whence = Whence::Elsewhere;
    let elsewhere = g.shown(&shelf);
    drop(g);
    std::fs::remove_dir_all(&root).ok();
    assert_eq!(files, ["d.webp", "mine/art/A.JPG", "pictures/b.png"]);
    assert_eq!(all, files);
    assert_eq!(with_dhd, ["d.webp", "mine/art/A.JPG"], "whatever its letters' case");
    assert_eq!(with_both, ["mine/art/A.JPG"]);
    assert_eq!(bare, ["pictures/b.png"]);
    assert_eq!(of.name, "SG1 S05E17 - Impact (Fail Safe)");
    assert_eq!((of_video, elsewhere), (vec!["d.webp".to_string()], vec!["mine/art/A.JPG".to_string(), "pictures/b.png".into()]));
}

#[test]
fn pictures_no_longer_shown_are_no_longer_chosen_and_the_figures_are_of_those_shown() {
    let root = folder("sifted");
    three(&root);
    let (sent, _got) = channel();
    let mut g = Gallery::new(&Tools::default(), root.clone(), &sent);
    g.listed(pictures_in(&root));
    let mut shelf = Shelf::new(root.clone());
    shelf.took(read_shelf(&root));
    g.sift(&shelf);
    let counts = (g.having("Gate"), g.having("DHD"), g.counts(), g.videos().values().copied().collect::<Vec<_>>());
    g.choose_all();
    let all = g.chosen.len();
    g.filter.tags.insert("DHD".into());
    g.sift(&shelf);
    let left: Vec<String> = g.chosen.iter().cloned().collect();
    let gate = g.having("Gate");
    std::fs::remove_dir_all(&root).ok();
    assert_eq!(counts, (2, 1, (1, 1), vec![2]), "one of elsewhere, with no tag; two of the video");
    assert_eq!((all, left, gate), (3, vec!["pictures/b.png".to_string()], 1));
}

#[test]
fn a_videos_frames_kept_and_the_last_sets_of_tags_are_known_by_the_index() {
    let root = folder("known");
    three(&root);
    let mut shelf = Shelf::new(root.clone());
    shelf.took(read_shelf(&root));
    std::fs::remove_dir_all(&root).ok();
    let frames = shelf.frames_of(Path::new(&VIDEO.to_uppercase().replace('\\', "/"))).map(|f| f.keys().copied().collect::<Vec<_>>());
    assert_eq!(frames, Some(vec![50, 100]), "whatever the path's letters' case and its slashes");
    assert!(shelf.frames_of(Path::new("M:/other.mkv")).is_none());
    assert_eq!(shelf.sets, [vec!["DHD".to_string(), "Gate".into()], vec!["Gate".into()]], "the newest first, as the list writes them");
    assert_eq!(shelf.of("pictures/a.png").map(|k| k.note.as_str()), Some("seen from under"));
}

#[test]
fn each_picture_is_given_its_own_tags_or_rid_of_them() {
    let root = folder("change");
    three(&root);
    let files = Files::new(root.clone());
    let what = vec![("pictures/a.png".to_string(), vec!["DHD".to_string()]), ("pictures/c.png".into(), vec!["DHD".into(), "Night".into()])];
    let all = || load(&root).map(|(_, i)| i.iter().map(tags_of).collect::<Vec<_>>()).unwrap_or_default();
    let before = all();
    let (given, after) = (change(&files, &what, false), all());
    let tags = load(&root).map(|(t, _)| t.len()).unwrap_or(0);
    let (taken, back) = (change(&files, &what, true), all());
    std::fs::remove_dir_all(&root).ok();
    assert!(given.is_ok() && taken.is_ok());
    assert_eq!((before.len(), after.len(), tags), (2, 3, 3), "a picture put in by hand joins the index, a new tag the list");
    assert_eq!(after[0], ["gate", "DHD"]);
    assert_eq!(after[2], ["DHD", "Night"]);
    assert_eq!(back[..2], before[..], "undone: as it was");
    assert!(back[2].is_empty());
}

/// Frames drawn at 1600 by 900 points, till `done` (20 s at most): whether it was.
fn drawn(ctx: &egui::Context, t: &mut FrameTiles, events: Vec<Event>, done: impl Fn() -> bool) -> bool {
    let until = Instant::now() + Duration::from_secs(20);
    let mut events = events;
    loop {
        let raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1600.0, 900.0))), events: std::mem::take(&mut events), ..Default::default() };
        ctx.run_ui(raw, |ui| t.ui(ui, true)).textures_delta.clear();
        if done() {
            return true;
        }
        if Instant::now() > until {
            return false;
        }
        std::thread::sleep(Duration::from_millis(15));
    }
}

fn key(key: Key, modifiers: Modifiers) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }
}

fn click(at: egui::Pos2) -> Vec<Vec<Event>> {
    let press = |pressed| Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    vec![vec![Event::PointerMoved(at)], vec![press(true)], vec![press(false)]]
}

#[test]
fn a_tag_typed_is_given_to_the_pictures_chosen_esc_then_leaves_them_chosen_and_the_change_is_undone() {
    let root = folder("typed");
    three(&root);
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let mut t = FrameTiles::kept_in(&ctx, Tools::default(), None, None);
    t.set_resources(root.clone());
    let index = || load(&root).map(|(_, i)| i.iter().map(tags_of).collect::<Vec<_>>()).unwrap_or_default();
    let dhd = |n: usize| index().iter().filter(|t| t.iter().any(|t| t == "DHD")).count() == n;
    // (The Resources, by their button in the header.)
    let start = Instant::now();
    for e in click(pos2(8.0 * ui::look::UNIT, 1.3 * ui::look::UNIT)) {
        drawn(&ctx, &mut t, e, || true);
    }
    while t.pictures_listed() < 3 && start.elapsed() < Duration::from_secs(20) {
        drawn(&ctx, &mut t, Vec::new(), || true);
        std::thread::sleep(Duration::from_millis(15));
    }
    drawn(&ctx, &mut t, vec![key(Key::A, Modifiers::CTRL)], || true);
    let chosen = t.pictures_chosen().len();
    // (T, the field; "dh", Enter: the first tag that begins so.)
    drawn(&ctx, &mut t, vec![key(Key::T, Modifiers::NONE), Event::Text("t".into())], || true);
    drawn(&ctx, &mut t, vec![Event::Text("dh".into())], || true);
    drawn(&ctx, &mut t, vec![key(Key::Enter, Modifiers::NONE)], || true);
    let given = drawn(&ctx, &mut t, Vec::new(), || dhd(3));
    // (Esc: the field's first, the pictures still chosen; again: none.)
    drawn(&ctx, &mut t, vec![key(Key::Escape, Modifiers::NONE)], || true);
    let after_one = t.pictures_chosen().len();
    drawn(&ctx, &mut t, Vec::new(), || true);
    drawn(&ctx, &mut t, vec![key(Key::Escape, Modifiers::NONE)], || true);
    let after_two = t.pictures_chosen().len();
    t.undo();
    let undone = drawn(&ctx, &mut t, Vec::new(), || dhd(1));
    let left = index();
    drop(t);
    std::fs::remove_dir_all(&root).ok();
    assert_eq!(chosen, 3, "Ctrl + A");
    assert!(given, "given to the two that had it not: {left:?}");
    assert_eq!((after_one, after_two), (3, 0));
    assert!(undone, "taken from those two alone: {left:?}");
    assert_eq!(left[1], ["Gate", "DHD"], "the one that had it before keeps it");
}

#[test]
fn its_keys_are_said_in_the_corner_or_behind_a_question_mark_where_asked() {
    fn said(s: &egui::Shape) -> bool {
        match s {
            egui::Shape::Text(t) => t.galley.text().contains("all between"),
            egui::Shape::Vec(v) => v.iter().any(said),
            _ => false,
        }
    }
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let mut t = FrameTiles::kept_in(&ctx, Tools::default(), None, None);
    let told = |t: &mut FrameTiles| {
        let raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1600.0, 900.0))), ..Default::default() };
        ctx.run_ui(raw, |ui| t.ui(ui, true)).shapes.iter().any(|s| said(&s.shape))
    };
    let in_sight = told(&mut t);
    t.hints_behind();
    assert!(in_sight && !told(&mut t));
}

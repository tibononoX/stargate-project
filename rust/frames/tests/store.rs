//! The speed of the tiles (the owner, 2026-12-22): every tile of a video made in the background, held while frames are kept, the tiles in
//! view spread over the decoders, kept on disk while the tool is open; the frames kept or saved made four at once; the chosen marked on
//! the scroll bar. On folders and a clip made here.
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use frames::decode::{Decoder, Run};
use frames::probe::{Tools, probe};
use frames::spacing::spread;
use frames::store::{Store, close_all, sweep};
use frames::{Msg, Sent};

fn folder(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("frames-test-{}-{test}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).ok();
    dir
}

/// A tile 4 pixels by 2, each pixel `v`.
fn tile(v: u8) -> Vec<u8> {
    [v, v, v, 255].repeat(8)
}

fn until(done: impl Fn() -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(30);
    while !done() {
        if Instant::now() > end {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    true
}

#[test]
fn tiles_are_kept_read_back_and_let_go_farthest_from_the_view_past_the_cap() {
    let under = folder("store");
    // (A tile of 4 by 2 is 24 bytes kept: three of them at most.)
    let s = Store::capped(&under, 1, 72);
    assert!(!s.root().exists(), "nothing made before a tile is");
    s.focus(10);
    for f in [10, 11, 40] {
        assert!(s.put(f, [4, 2], &tile(f as u8)));
    }
    assert!(!s.put(10, [4, 2], &tile(0)), "kept once");
    let first = (s.get(11, [4, 2]), s.has(40, [4, 2]), s.count([4, 2]), s.bytes(), s.full());
    s.focus(12);
    s.put(13, [4, 2], &tile(13));
    let after = (s.has(40, [4, 2]), s.has(10, [4, 2]), s.has(13, [4, 2]), s.get(40, [4, 2]));
    let on_disk = std::fs::read_dir(s.root().join("4x2")).map(|d| d.count()).unwrap_or(0);
    let short = s.put(14, [4, 2], &[0; 4]);
    s.close();
    let gone = !s.root().exists();
    std::fs::remove_dir_all(&under).ok();
    assert_eq!(first, (Some(tile(11)), true, 3, 72, true), "read back as given, alpha opaque");
    assert_eq!(after, (false, true, true, None), "the farthest from the view let go");
    assert_eq!(on_disk, 3);
    assert!(!short, "pixels of another size are not kept");
    assert!(gone, "shut: all removed");
}

#[test]
fn a_folder_in_use_is_left_one_no_copy_uses_is_swept_and_shut_all_is_removed() {
    let under = folder("sweep");
    let used = Store::new(&under, 1);
    used.put(0, [4, 2], &tile(1));
    // (A copy that stopped without shutting: its in-use file closed.)
    let left = under.join("999999-1-0");
    std::fs::create_dir_all(left.join("4x2")).ok();
    std::fs::write(left.join("in-use"), b"").ok();
    std::fs::write(left.join("4x2").join("0.rgb"), [0u8; 24]).ok();
    // (One just made, its in-use file not yet open.)
    let young = under.join("999999-2-0");
    std::fs::create_dir_all(&young).ok();
    sweep(&under);
    let after = (used.root().exists(), left.exists(), young.exists());
    let later = Store::new(&under, 2);
    later.put(0, [4, 2], &tile(1));
    later.close_later();
    let removed_later = until(|| !later.root().exists());
    // (A decoder before, whose thread had no time to remove its tiles: its in-use file closed.)
    let before = under.join(format!("{}-7-0", std::process::id()));
    std::fs::create_dir_all(before.join("4x2")).ok();
    std::fs::write(before.join("4x2").join("0.rgb"), [0u8; 24]).ok();
    used.close();
    close_all(&under);
    let all_gone = !used.root().exists() && !before.exists() && young.exists();
    std::fs::remove_dir_all(&under).ok();
    assert_eq!(after, (true, !cfg!(windows), true), "in use kept, left swept (on Windows; elsewhere a day after), just made kept");
    assert!(removed_later, "shut in a thread, removed");
    assert!(all_gone, "the window shut: every folder of the process removed, no other's");
}

/// A clip of 144 frames at 23.976 whose every frame's red says its number (three steps a frame), key frames 50 apart.
fn coded(tools: &Tools, dir: &Path) -> PathBuf {
    let out = dir.join("coded.mkv");
    let made = tools
        .command("ffmpeg")
        .args(["-v", "error", "-y", "-f", "lavfi", "-i"])
        .arg("color=c=black:s=64x36:r=24000/1001:d=6,geq=r='N*1.5':g=40:b=90")
        .args(["-c:v", "libx264", "-preset", "veryfast", "-g", "50", "-bf", "2", "-pix_fmt", "yuv444p", "-qp", "0"])
        .arg(&out)
        .status();
    assert!(made.is_ok_and(|s| s.success()), "the clip wasn't made");
    out
}

#[test]
fn every_tile_is_made_in_the_background_held_while_frames_are_kept_what_is_asked_first_and_dropped_its_tiles_go() {
    let tools = Tools::default();
    if !tools.command("ffmpeg").arg("-version").output().is_ok_and(|o| o.status.success()) {
        return eprintln!("no ffmpeg: not tried");
    }
    let dir = folder("background");
    let clip = coded(&tools, &dir);
    let v = probe(&tools, &clip).expect("probed");
    let got: Arc<Mutex<Vec<u64>>> = Arc::default();
    let shown = got.clone();
    let sent: Sent = Arc::new(move |m| {
        if let Msg::Picture(_, p) = m
            && let Ok(mut s) = shown.lock()
        {
            s.push(p.frame);
        }
    });
    let d = Decoder::kept_in(&tools, &v, &sent, 1, &dir.join("tiles"));
    // (Every other frame a tile; the view, far on, asked first.)
    let tiles: Vec<u64> = (0..72).map(|i| i * 2).collect();
    // (Held first, as while frames are kept: only what is asked made; then let go on.)
    d.hold(true);
    d.focus(100);
    d.want(vec![Run { frames: vec![100, 102], size: [32, 18], view: false }]);
    d.plan(Arc::new(tiles.clone()), [32, 18]);
    let asked = until(|| d.store().count([32, 18]) == 2);
    std::thread::sleep(Duration::from_millis(1500));
    let held = d.store().count([32, 18]);
    d.hold(false);
    let all = until(|| d.store().count([32, 18]) == tiles.len());
    let store = d.store().clone();
    let shown = got.lock().map(|s| s.clone()).unwrap_or_default();
    // (Each kept as its frame: its red, three steps a frame, halved.)
    let wrong: Vec<u64> = tiles.iter().copied().filter(|f| store.get(*f, [32, 18]).is_none_or(|p| (i64::from(p[0]) - (*f as i64 * 3 / 2)).abs() > 2)).collect();
    drop(d);
    let gone = until(|| !store.root().exists());
    std::fs::remove_dir_all(&dir).ok();
    assert!(asked && held == 2, "held: only what is asked made, {held}");
    assert!(all, "let go on: made {} of {}", store.count([32, 18]), tiles.len());
    assert!(shown.starts_with(&[100, 102]) || shown.iter().take(2).all(|f| [100, 102].contains(f)), "what is asked shown, first: {shown:?}");
    assert!(shown.len() <= 4, "the background's tiles not shown unless asked: {shown:?}");
    assert!(wrong.is_empty(), "kept as another frame: {wrong:?}");
    assert!(gone, "dropped: its tiles removed");
}

#[test]
fn the_tiles_in_view_are_spread_over_the_decoders_each_run_reading_on() {
    // (Two rows of six every 2 s at 23.976: 12 tiles 48 frames apart, over 4 processes; a run no shorter than 96 frames.)
    let view: Vec<u64> = (0..12).map(|i| i * 48).collect();
    let spread4 = spread(&view, 96, 4, 24);
    assert_eq!(spread4.len(), 4, "{spread4:?}");
    assert_eq!(spread4.concat(), view, "each once, in order");
    assert!(spread4.iter().all(|r| r.last().unwrap_or(&0) - r[0] <= 132), "{spread4:?}");
    // (Every frame: 60 in view, read on rather than sought again from one key frame, 24 a run at most; tiles far apart: a run each; none
    // in view, none.)
    assert_eq!(spread(&(0..60).collect::<Vec<_>>(), 96, 4, 24).iter().map(Vec::len).collect::<Vec<_>>(), [24, 24, 12]);
    assert_eq!(spread(&[0, 500, 1000], 96, 4, 24), [vec![0], vec![500], vec![1000]]);
    assert!(spread(&[], 96, 4, 24).is_empty());
}

#[test]
fn the_tiles_chosen_are_marked_on_the_scroll_bar_at_their_place_in_the_list() {
    use frames::bar::places;
    let (green, amber) = (ui::look::GREEN, ui::look::AMBER);
    let bar = egui::Rangef::new(100.0, 500.0);
    // (A list 4000 points tall on a bar of 400: a tenth; at 1.5 pixels a point, each on a whole pixel.)
    let at = places(bar, 4000.0, 1.5, [(0.0, green), (2000.0, green), (4000.0, green), (9000.0, green)].into_iter());
    assert_eq!(at, [(100.0, green), (300.0, green), (500.0, green)], "the top, the middle, the end; past it, on the end");
    let one = places(bar, 4000.0, 1.0, [(1000.0, green), (1003.0, amber), (1001.0, green)].into_iter());
    assert_eq!(one, [(200.0, amber)], "on one pixel: drawn once, the tile opened");
    assert!(places(bar, 0.0, 1.0, [(0.0, green)].into_iter()).is_empty(), "no list, no marks");
}

#[test]
fn frames_kept_or_saved_are_made_four_at_once_each_told_in_its_place() {
    let tools = Tools::default();
    if !tools.command("ffmpeg").arg("-version").output().is_ok_and(|o| o.status.success()) {
        return eprintln!("no ffmpeg: not tried");
    }
    let dir = folder("pngs");
    let clip = coded(&tools, &dir);
    let v = probe(&tools, &clip).expect("probed");
    // (Six frames, one to a folder that isn't there: not made, the others are.)
    let mut files: Vec<(u64, PathBuf)> = [0, 30, 60, 90, 120, 143].iter().map(|f| (*f, dir.join(format!("{f}.png")))).collect();
    files[2].1 = dir.join("nowhere").join("60.png");
    let steps = std::sync::Mutex::new(Vec::new());
    let made = frames::outside::pngs(&tools, &v, &files, &|i| steps.lock().map(|mut s| s.push(i)).unwrap_or_default());
    let on_disk: Vec<bool> = files.iter().map(|(_, p)| p.is_file()).collect();
    let mut steps = steps.into_inner().unwrap_or_default();
    steps.sort_unstable();
    std::fs::remove_dir_all(&dir).ok();
    assert_eq!(made, [true, true, false, true, true, true], "each said in its place");
    assert_eq!(on_disk, made);
    assert_eq!(steps, [1, 2, 3, 4, 5, 6], "each one done told once");
}

#[test]
fn the_bar_dragged_onto_a_mark_shows_its_tile_in_the_middle_and_keeps_it_there_once_let_go() {
    use egui::{Event, PointerButton, pos2};
    let ctx = egui::Context::default();
    let id = egui::Id::NULL.with("test bar");
    // (A bar 400 points tall for a list of 4000, a view of 600: a mark at 2000 in the list lies at 300 on the bar.)
    let bar = egui::Rect::from_min_max(pos2(990.0, 100.0), pos2(1000.0, 500.0));
    let frame = |events: Vec<Event>| {
        let mut got = None;
        let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1200.0, 800.0))), events, ..Default::default() };
        let mut out = ctx.run_ui(raw, |ui| {
            got = frames::bar::snapped(ui, id, 4000.0, &[1000.0, 2000.0]);
            frames::bar::remember(ui, id, bar, 600.0);
        });
        out.textures_delta.clear();
        got
    };
    let at = |y: f32| Event::PointerMoved(pos2(995.0, y));
    let button = |y: f32, pressed: bool| Event::PointerButton { pos: pos2(995.0, y), button: PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    let before = frame(vec![at(303.0)]);
    let pressed = frame(vec![button(303.0, true)]);
    let off = frame(vec![at(330.0)]);
    let back = frame(vec![at(298.0)]);
    let let_go = [frame(vec![button(298.0, false)]), frame(Vec::new()), frame(Vec::new())];
    let elsewhere = [frame(vec![at(150.0), button(150.0, true)]), frame(vec![at(120.0)]), frame(vec![button(120.0, false)])];
    assert_eq!(before, None, "not dragged: none");
    assert_eq!(pressed, Some((1700.0, 2000.0)), "on the mark: its place in the middle of the view");
    assert_eq!(off, None, "off it, as the bar goes");
    assert_eq!(back, Some((1700.0, 2000.0)));
    assert_eq!(let_go, [Some((1700.0, 2000.0)), Some((1700.0, 2000.0)), None], "let go on it: kept there");
    assert_eq!(elsewhere, [None, None, None], "no mark near: as the bar goes");
}

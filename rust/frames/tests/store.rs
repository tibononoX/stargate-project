//! The tiles made kept on disk while the tool is open, and every tile of a video made in the background: on folders and a clip made here.
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use frames::decode::{Decoder, Run};
use frames::probe::{Tools, probe};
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
fn every_tile_is_made_in_the_background_what_is_asked_first_and_dropped_its_tiles_go() {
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
    d.focus(100);
    d.want(vec![Run { frames: vec![100, 102], size: [32, 18], view: false }]);
    d.plan(Arc::new(tiles.clone()), [32, 18]);
    let all = until(|| d.store().count([32, 18]) == tiles.len());
    let store = d.store().clone();
    let shown = got.lock().map(|s| s.clone()).unwrap_or_default();
    // (Each kept as its frame: its red, three steps a frame, halved.)
    let wrong: Vec<u64> = tiles.iter().copied().filter(|f| store.get(*f, [32, 18]).is_none_or(|p| (i64::from(p[0]) - (*f as i64 * 3 / 2)).abs() > 2)).collect();
    drop(d);
    let gone = until(|| !store.root().exists());
    std::fs::remove_dir_all(&dir).ok();
    assert!(all, "made: {} of {}", store.count([32, 18]), tiles.len());
    assert!(shown.starts_with(&[100, 102]) || shown.iter().take(2).all(|f| [100, 102].contains(f)), "what is asked shown, first: {shown:?}");
    assert!(shown.len() <= 4, "the background's tiles not shown unless asked: {shown:?}");
    assert!(wrong.is_empty(), "kept as another frame: {wrong:?}");
    assert!(gone, "dropped: its tiles removed");
}

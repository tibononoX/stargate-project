//! The frames' short names, and the show's resources moved with their folder: on folders made here, of files that only say their names.
//! No picture of anyone's: the repository is public.
use std::path::{Path, PathBuf};

use frames::names::{MOST, episode_of, frame_name, free, show_of, slug, video_short};
use frames::resources::{Files, INDEX, TAGS, kept_line, load, pictures_in, tag_all, tags_of};
use frames::transfer::{Moved, same_folder, transfer};

fn shelf_folder(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("frames-test-{}-{test}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).ok();
    dir
}

#[test]
fn a_frame_is_named_short_with_no_space_by_its_show_episode_time_and_tags() {
    let atlantis = r"X:\Shows\Stargate Universe and more\Stargate Atlantis\Season 1\S01E01 & E02 - A title (Another title).mkv";
    assert_eq!(show_of(atlantis), Some("sga"), "the nearest folder, not the one above it");
    assert_eq!(show_of(r"X:\Shows\Stargate SG-1\S02\e.mkv"), Some("sg1"));
    assert_eq!(show_of(r"X:\The Stargate Universe\S01\e.mkv"), None, "the franchise's name is not the show's");
    assert_eq!(show_of(r"X:\Stargate Universe\S01\e.mkv"), Some("sgu"));
    assert_eq!(show_of(r"C:\Users\me\Temp\coded.mkv"), None);
    assert_eq!(episode_of("S01E01 & E02 - A title"), Some("s01e01".into()));
    assert_eq!((episode_of("show.s3e7.720p"), episode_of("Show 2x05 title"), episode_of("Season 3")), (Some("s03e07".into()), Some("s02e05".into()), None));
    assert_eq!(slug("  Gate Room, à l'aube! "), "gate-room-a-l-aube");
    assert_eq!(video_short("S01E01 & E02 - A title (Another title).mkv", atlantis), "sga-s01e01");
    assert_eq!(video_short("A test clip of mine.mp4", r"D:\clips\A test clip of mine.mp4"), "a-test-clip-of-m");
    let tags = |t: &[&str]| t.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    assert_eq!(frame_name("S01E01 & E02 - A title (Another title).mkv", atlantis, 83.457, &tags(&["Gate", "DHD"])), "sga-s01e01_01-23.457_gate-dhd.png");
    assert_eq!(frame_name("S01E01.mkv", atlantis, 3723.5, &[]), "sga-s01e01_1-02-03.500.png");
    let long = frame_name("S01E01.mkv", atlantis, 754.0, &tags(&["gate", "DHD", "the gate room at night", "x"]));
    assert_eq!(long, "sga-s01e01_12-34.000_gate-dhd.png", "whole tags while they fit");
    for name in [long, frame_name("A test clip of mine.mp4", "", 5999.999, &tags(&["a very long tag indeed"]))] {
        assert!(name.len() <= MOST && !name.contains(' '), "{name}");
    }
    assert_eq!(free("a.png", |n| n == "a.png" || n == "a-2.png"), "a-3.png");
}

/// A folder of resources as the tool kept them before short names: two frames (one tagged, one not), a picture put by hand and tagged,
/// one put by hand with no tag, one of `pictures/` with no line.
fn old_resources(root: &Path) {
    let line = |file: &str, frame: u64, seconds: f64, tags: &[&str]| {
        serde_json::json!({ "file": file, "source": r"X:\Stargate Atlantis\S01\S01E02 - A title.mkv", "video": "S01E02 - A title.mkv",
            "time": "", "seconds": seconds, "frame": frame, "size": [64, 36], "day": "2026-12-22", "tags": tags })
    };
    let index = vec![
        line("pictures/S01E02 - A title 01-23.457 f2001.png", 2001, 83.457, &["Wormhole", "Gate"]),
        line("pictures/S01E02 - A title 00-02.002 f48.png", 48, 2.002, &[]),
        serde_json::json!({ "file": "mine/drawing.png", "source": "by hand", "day": "2026-12-22", "tags": ["DHD"] }),
    ];
    for f in ["pictures/S01E02 - A title 01-23.457 f2001.png", "pictures/S01E02 - A title 00-02.002 f48.png", "mine/drawing.png", "mine/untagged.png", "pictures/pasted.png"] {
        std::fs::create_dir_all(root.join(f).with_file_name("")).ok();
        std::fs::write(root.join(f), f.as_bytes()).ok();
    }
    std::fs::write(root.join(TAGS), r#"[{"tag": "Wormhole", "by": "owner"}, {"tag": "DHD", "by": "claude", "about": "its glyphs"}, {"tag": "Gate", "by": "owner"}]"#).ok();
    std::fs::write(root.join(INDEX), serde_json::to_string(&index).unwrap_or_default()).ok();
}

#[test]
fn the_resources_move_with_their_folder_their_frames_renamed_nothing_written_over() {
    let from = shelf_folder("move-from");
    let to = shelf_folder("move-to");
    old_resources(&from);
    std::fs::write(to.join(TAGS), r#"[{"tag": "gate", "by": "owner", "about": "kept"}]"#).ok();
    std::fs::create_dir_all(to.join("mine")).ok();
    std::fs::write(to.join("mine/drawing.png"), b"theirs").ok();
    let moved = transfer(&Files::new(from.clone()), &to);
    let (tags, index) = load(&to).unwrap_or_default();
    let (_, left) = load(&from).unwrap_or_default();
    let there = pictures_in(&to);
    let stayed = pictures_in(&from);
    let theirs = std::fs::read(to.join("mine/drawing.png")).unwrap_or_default();
    let kept = std::fs::read(to.join("pictures/sga-s01e02_01-23.457_wormhole-gate.png")).unwrap_or_default();
    std::fs::remove_dir_all(&from).ok();
    std::fs::remove_dir_all(&to).ok();
    let m = moved.expect("moved");
    assert_eq!(m, Moved { pictures: 3, renamed: 2, tags: 2, refused: vec!["mine/drawing.png".into()], left: 1 }, "{}", m.said(Path::new("E:/refs"), false));
    assert_eq!(there, ["mine/drawing.png", "pictures/pasted.png", "pictures/sga-s01e02_00-02.002.png", "pictures/sga-s01e02_01-23.457_wormhole-gate.png"]);
    assert_eq!(stayed, ["mine/drawing.png", "mine/untagged.png"], "what was refused, and what is the owner's own, stay");
    assert_eq!((theirs.as_slice(), kept.as_slice()), (b"theirs".as_slice(), b"pictures/S01E02 - A title 01-23.457 f2001.png".as_slice()));
    let names: Vec<&str> = tags.iter().filter_map(|t| t["tag"].as_str()).collect();
    assert_eq!(names, ["gate", "Wormhole", "DHD"], "the tags joined, none twice, a session's asking kept");
    assert_eq!(tags[2]["by"], "claude");
    let lines: Vec<(&str, Vec<String>)> = index.iter().map(|l| (l["file"].as_str().unwrap_or(""), tags_of(l))).collect();
    let s = |a: &[&str]| a.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    assert_eq!(lines, [("pictures/sga-s01e02_01-23.457_wormhole-gate.png", s(&["Wormhole", "Gate"])), ("pictures/sga-s01e02_00-02.002.png", vec![])]);
    assert_eq!(left.iter().filter_map(|l| l["file"].as_str()).collect::<Vec<_>>(), ["mine/drawing.png"], "its line stays with it");
}

#[test]
fn the_same_folder_chosen_again_renames_its_frames_and_a_folder_whose_lists_cant_be_read_is_left() {
    let root = shelf_folder("rename");
    old_resources(&root);
    assert!(same_folder(&root, &root.join("")) && !same_folder(&root, &root.join("pictures")));
    let renamed = transfer(&Files::new(root.clone()), &root);
    let (_, index) = load(&root).unwrap_or_default();
    let files = pictures_in(&root);
    let to = shelf_folder("rename-to");
    std::fs::write(to.join(INDEX), "[{ broken").ok();
    let refused = transfer(&Files::new(root.clone()), &to);
    let still = pictures_in(&root);
    std::fs::remove_dir_all(&root).ok();
    std::fs::remove_dir_all(&to).ok();
    assert_eq!(renamed, Ok(Moved { renamed: 2, left: 1, ..Moved::default() }));
    assert_eq!(
        index.iter().filter_map(|l| l["file"].as_str()).collect::<Vec<_>>(),
        ["pictures/sga-s01e02_01-23.457_wormhole-gate.png", "pictures/sga-s01e02_00-02.002.png", "mine/drawing.png"]
    );
    assert!(files.contains(&"pictures/sga-s01e02_00-02.002.png".to_string()) && !files.iter().any(|f| f.contains(' ')));
    assert!(refused.is_err_and(|e| e.contains("index.json")));
    assert_eq!(still, files, "nothing moved");
}

/// A video a session kept there (`scripts/showRef.mjs`) is no picture: not shown, its line left whole, who kept it with it, as pictures are tagged; it moves with
/// the folder, under its own name.
#[test]
fn a_session_s_clip_keeps_its_line_and_moves_with_the_folder() {
    let (from, to) = (shelf_folder("clip-from"), shelf_folder("clip-to"));
    old_resources(&from);
    let clip = serde_json::json!({ "file": "clips/through-the-water_wormhole.mkv", "source": "the owner", "day": "2026-12-25", "by": "wormhole", "tags": ["Wormhole"] });
    std::fs::create_dir_all(from.join("clips")).ok();
    std::fs::write(from.join("clips/through-the-water_wormhole.mkv"), b"a clip").ok();
    let (_, mut index) = load(&from).unwrap_or_default();
    index.push(clip.clone());
    std::fs::write(from.join(INDEX), serde_json::to_string(&index).unwrap_or_default()).ok();
    let shown = pictures_in(&from);
    let tagged = tag_all(&Files::new(from.clone()), vec![kept_line("mine/untagged.png", "by hand", "2026-12-25")], &["DHD".to_string()], "");
    let after = load(&from).unwrap_or_default().1;
    let moved = transfer(&Files::new(from.clone()), &to);
    let (there, is) = (load(&to).unwrap_or_default().1, to.join("clips/through-the-water_wormhole.mkv").is_file());
    std::fs::remove_dir_all(&from).ok();
    std::fs::remove_dir_all(&to).ok();
    assert!(tagged.is_ok() && moved.is_ok_and(|m| m.refused.is_empty()));
    assert!(shown.iter().all(|f| !f.starts_with("clips/")), "{shown:?}");
    assert!(after.contains(&clip) && there.contains(&clip) && is, "whole, before and after: {there:?}");
}

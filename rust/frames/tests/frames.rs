//! The frame tiles' rules, and with ffmpeg (where it is installed) what it decodes and finds: on a clip made here whose every frame's colour
//! says its number. No video of anyone's: the repository is public.
use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use frames::decode::{Decoder, Run, arguments, step_of};
use frames::gallery::{Gallery, THUMB, thumb_arguments};
use frames::outside::png_arguments;
use frames::probe::{Tools, Video, fraction, probe, read};
use frames::resources::{
    Files, HOME, INDEX, PICTURES, README, Shelf, TAGS, Tag, add_tag, added, beside_checkout, day_written, first_of, frame_line, kept_line, load, moment_written, pictures_in,
    shown, tag, tag_all, tag_frames, tags_of, untag,
};
use frames::scan::{Line, Scan, read_line};
use frames::settings::{self, Settings};
use frames::spacing::{Rate, Score, Spacing, Tiles, cuts_of, run_of, runs, spread, time_written, times_text};
use frames::{BUDGET, Choice, FrameTiles, HELP, Msg, Sent, TILE, TILE_KEYS, VIDEOS, VIEW_KEYS, is_video};
use ui::help::Verb;

const NTSC: Rate = Rate { num: 24000, den: 1001 };
const PAL: Rate = Rate { num: 25, den: 1 };

/// A frame's time as Matroska keeps it: to the millisecond.
fn kept_ms(rate: Rate, n: u64) -> f64 {
    (rate.time_of(n) * 1000.0).round() / 1000.0
}

#[test]
fn a_frame_is_found_again_from_its_time_and_from_its_seek() {
    for rate in [NTSC, PAL, Rate { num: 30000, den: 1001 }, Rate { num: 60, den: 1 }] {
        for n in (0..200_000).step_by(997) {
            assert_eq!(rate.frame_at(kept_ms(rate, n)), n, "{rate:?} {n}");
            assert_eq!(rate.frame_at(rate.time_of(n)), n);
            // (A seek half a frame before it: the first frame at or after the seek is it.)
            let seek = rate.seek_to(n);
            assert!(seek <= rate.time_of(n) && (n == 0 || seek > rate.time_of(n - 1)));
        }
    }
    assert_eq!(NTSC.frames_in(12.012), 288);
    assert_eq!(NTSC.frames_in(12.034), 288);
    assert_eq!(PAL.frames_in(2640.0), 66_000);
    assert_eq!((NTSC.written(), PAL.written(), Rate { num: 30000, den: 1001 }.written()), ("23.976".into(), "25".into(), "29.97".into()));
}

#[test]
fn each_spacing_gives_its_tiles_in_order() {
    let frames = NTSC.frames_in(60.0);
    let all = |t: &Tiles| (0..t.count()).map(|i| t.frame_of(i)).collect::<Vec<_>>();
    let every = Tiles::new(Spacing::Frames(1), frames, NTSC, &[]);
    assert_eq!((every.count(), every.frame_of(1234)), (frames, 1234));
    let twelve = Tiles::new(Spacing::Frames(12), frames, NTSC, &[]);
    assert_eq!(twelve.count(), frames.div_ceil(12));
    assert_eq!(all(&twelve)[..3], [0, 12, 24]);
    let two = Tiles::new(Spacing::Seconds(2.0), frames, NTSC, &[]);
    assert_eq!(two.count(), 30);
    assert_eq!(all(&two)[..3], [0, NTSC.frame_at(2.0), NTSC.frame_at(4.0)]);
    assert!(all(&Tiles::new(Spacing::Seconds(0.01), 25, PAL, &[])).iter().all(|f| *f < 25));
    let shots = Tiles::new(Spacing::Shots, frames, NTSC, &[300, 72, 72, frames + 5]);
    assert_eq!(all(&shots), [0, 72, 300]);
    assert_eq!(Tiles::new(Spacing::Shots, frames, NTSC, &[]).count(), 1);
    let tens = Tiles::new(Spacing::Frames(10), frames, NTSC, &[]);
    assert_eq!((tens.from(0), tens.from(10), tens.from(11), tens.from(u64::MAX)), (0, 1, 2, tens.count()));
}

#[test]
fn a_time_is_written_to_the_millisecond() {
    assert_eq!(time_written(0.0, ':'), "00:00.000");
    assert_eq!(time_written(83.4567, ':'), "01:23.457");
    assert_eq!(time_written(3723.5, ':'), "1:02:03.500");
    assert_eq!(time_written(3723.5, '-'), "1-02-03.500");
    assert_eq!(times_text("v.mkv", &[48, 0], Rate { num: 24, den: 1 }), "v.mkv  00:00.000  frame 0\nv.mkv  00:02.000  frame 48");
}

#[test]
fn a_cut_is_a_score_over_the_threshold_one_in_a_flash() {
    let mut scores: Vec<Score> = (0..600).map(|frame| Score { frame, score: 0.02 }).collect();
    for (f, s) in [(100, 0.8), (103, 0.7), (300, 0.45), (500, 0.25)] {
        scores[f].score = s;
    }
    // (103 is the flash after 100: under MIN_SHOT; 500 is under 0.3.)
    assert_eq!(cuts_of(&scores, 0.3, NTSC), [100, 300]);
    assert_eq!(cuts_of(&scores, 0.6, NTSC), [100]);
    assert_eq!(cuts_of(&scores, 0.2, NTSC), [100, 300, 500]);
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
fn frames_near_each_other_are_read_in_one_run() {
    assert_eq!(runs(&[0, 48, 96, 400, 401, 2000], 96, 24), [vec![0, 48, 96], vec![400, 401], vec![2000]]);
    assert_eq!(runs(&[5, 3], 96, 24), [vec![5], vec![3]]);
    assert_eq!(runs(&(0..30).collect::<Vec<_>>(), 96, 24).iter().map(Vec::len).collect::<Vec<_>>(), [24, 6]);
}

fn video(path: &str) -> Video {
    Video { path: PathBuf::from(path), size: [854, 480], rate: NTSC, duration: 60.0, codec: "h264".into(), offset: 0.0 }
}

#[test]
fn a_run_seeks_before_its_first_frame_and_keeps_its_frames_at_its_size() {
    let a = arguments(&video("D:/v.mkv"), &Run { frames: vec![48, 50, 96], size: [320, 180], view: false }).join(" ");
    assert!(a.contains(&format!("-ss {:.6} -i D:/v.mkv", NTSC.seek_to(48))), "{a}");
    assert!(a.contains("select='eq(n,0)+eq(n,2)+eq(n,48)',scale=320:180"), "{a}");
    assert!(a.contains("-frames:v 3 -f rawvideo -pix_fmt rgba -"), "{a}");
    assert!(a.contains("-skip_loop_filter all -ss"), "a tile's without the deblocking: {a}");
    let one = arguments(&video("v.mkv"), &Run { frames: vec![7], size: [64, 36], view: true }).join(" ");
    assert!(one.contains("-vf scale=64:36") && !one.contains("select") && !one.contains("skip_loop_filter"), "{one}");
    let every = |frames: Vec<u64>| arguments(&video("v.mkv"), &Run { frames, size: [64, 36], view: false }).join(" ");
    assert!(every((10..250).collect()).contains("-vf scale=64:36"), "frames that follow each other: none picked");
    assert!(every((0..240).map(|i| 5 + i * 48).collect()).contains("select='not(mod(n,48))'"), "evenly spaced: one term, however many");
    assert_eq!((step_of(&[3]), step_of(&[3, 5, 7]), step_of(&[3, 5, 8])), (Some(1), Some(2), None));
    let png = png_arguments(&video("v.mkv"), 48, Path::new("o.png")).join(" ");
    assert!(png.contains("-frames:v 1 -vf scale=854:480 o.png"), "{png}");
}

#[test]
fn ffprobe_is_read_with_the_picture_as_it_is_shown() {
    let dvd = r#"{"streams":[{"codec_name":"mpeg2video","width":720,"height":480,"sample_aspect_ratio":"32:27","r_frame_rate":"30000/1001","start_time":"0.067"}],
                  "format":{"duration":"2640.5","start_time":"0.000"}}"#;
    let v = read(Path::new("x.vob"), dvd).expect("read");
    assert_eq!((v.size, v.rate, v.codec.as_str()), ([854, 480], Rate { num: 30000, den: 1001 }, "mpeg2video"));
    assert!((v.duration - 2640.5).abs() < 1e-9 && (v.offset - 0.067).abs() < 1e-9);
    let plain = r#"{"streams":[{"codec_name":"hevc","width":1920,"height":1080,"sample_aspect_ratio":"0:1","r_frame_rate":"24000/1001"}],"format":{"duration":"12.0"}}"#;
    assert_eq!(read(Path::new("x.mkv"), plain).expect("read").size, [1920, 1080]);
    assert!(read(Path::new("x.mp3"), r#"{"streams":[],"format":{"duration":"3"}}"#).is_err());
    assert_eq!(fraction(Some("25")), Some(Rate { num: 25000, den: 1000 }));
}

#[test]
fn ffmpegs_scene_lines_are_read() {
    assert_eq!(read_line("[Parsed_metadata_2 @ 0000017ccd1aae40] frame:72   pts:3003    pts_time:3.003"), Some(Line::Frame(72)));
    assert_eq!(read_line("[Parsed_metadata_2 @ 0000017ccd1aae40] lavfi.scene_score=0.635634"), Some(Line::Score(0.635_634)));
    assert_eq!(read_line("frame=  288 fps=0.0 q=-0.0 size=N/A"), None);
}

/// ffmpeg is there, or the tests that need it say so and pass.
fn ffmpeg() -> Option<Tools> {
    let t = Tools::default();
    t.command("ffmpeg").arg("-version").output().ok().filter(|o| o.status.success()).map(|_| t)
}

/// A clip of 144 frames at 23.976 (6 s and a bit) whose every frame's colour says its number, three steps a frame (its red for the first 85,
/// then its green), a cut at 85; key frames 50 apart with B frames between; in a folder of its own.
const CUT: u64 = 85;
fn coded(tools: &Tools, test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("frames-test-{}-{test}", std::process::id()));
    std::fs::create_dir_all(&dir).ok();
    let out = dir.join("coded.mkv");
    {
        let made = tools
            .command("ffmpeg")
            .args(["-v", "error", "-y", "-f", "lavfi", "-i"])
            .arg("color=c=black:s=64x36:r=24000/1001:d=6,geq=r='if(lt(N,85),N*3,30)':g='if(lt(N,85),40,(N-85)*3)':b='if(lt(N,85),90,220)'")
            .args(["-c:v", "libx264", "-preset", "veryfast", "-g", "50", "-bf", "2", "-pix_fmt", "yuv444p", "-qp", "0"])
            .arg(&out)
            .status();
        assert!(made.is_ok_and(|s| s.success()), "the clip wasn't made");
    }
    out
}

fn channel() -> (Sent, mpsc::Receiver<Msg>) {
    let (tx, rx) = mpsc::channel();
    (Arc::new(move |m| drop(tx.send(m))), rx)
}

#[test]
fn the_frames_decoded_are_those_asked() {
    let Some(tools) = ffmpeg() else { return eprintln!("no ffmpeg: not tried") };
    let clip = coded(&tools, "decoded");
    let v = probe(&tools, &clip).expect("probed");
    assert_eq!((v.rate, v.size, v.frames()), (NTSC, [64, 36], 144));
    let (sent, got) = channel();
    let d = Decoder::kept_in(&tools, &v, &sent, 1, &clip.with_file_name("tiles"));
    let asked = [vec![0], vec![59, 60, 61], vec![82, 83, 84, 85, 86, 87], vec![3, 48], vec![143]];
    d.want(asked.iter().map(|f| Run { frames: f.clone(), size: [32, 18], view: false }).collect());
    let mut left: Vec<u64> = asked.concat();
    let until = Instant::now() + Duration::from_secs(60);
    while !left.is_empty() && Instant::now() < until {
        let Ok(Msg::Picture(1, p)) = got.recv_timeout(Duration::from_secs(5)) else { continue };
        let [r, g] = [p.rgba[0], p.rgba[1]];
        let (said, meant) = if p.frame < CUT { (r, p.frame * 3) } else { (g, (p.frame - CUT) * 3) };
        assert!((i64::from(said) - meant as i64).abs() <= 1, "frame {} came as {:?}", p.frame, &p.rgba[..4]);
        assert_eq!((p.size, p.rgba.len()), ([32, 18], 32 * 18 * 4));
        left.retain(|f| *f != p.frame);
    }
    drop(d);
    std::fs::remove_dir_all(clip.with_file_name("")).ok();
    assert!(left.is_empty(), "never came: {left:?}");
}

#[test]
fn the_scan_finds_the_cut() {
    let Some(tools) = ffmpeg() else { return eprintln!("no ffmpeg: not tried") };
    let clip = coded(&tools, "scanned");
    let v = probe(&tools, &clip).expect("probed");
    let (sent, got) = channel();
    let scan = Scan::start(&tools, &v, &sent, 7).expect("started");
    let mut scores = Vec::new();
    let until = Instant::now() + Duration::from_secs(60);
    while Instant::now() < until {
        match got.recv_timeout(Duration::from_secs(5)) {
            Ok(Msg::Scores(7, s)) => scores.extend(s),
            Ok(Msg::Scanned(7, done)) if done >= 1.0 => break,
            _ => {}
        }
    }
    drop(scan);
    std::fs::remove_dir_all(clip.with_file_name("")).ok();
    assert_eq!(scores.len(), 144);
    assert_eq!(cuts_of(&scores, 0.3, v.rate), [CUT]);
}

#[test]
fn shift_click_chooses_the_tiles_between_either_way_a_thousand_at_most() {
    assert_eq!(run_of(3, 7), 3..=7);
    assert_eq!(run_of(7, 3), 3..=7);
    assert_eq!(run_of(5, 5), 5..=5);
    assert_eq!(run_of(0, 5000), 4001..=5000);
    assert_eq!(run_of(5000, 0), 0..=999);
}

#[test]
fn the_resources_lie_beside_the_main_checkout_from_a_worktree_too() {
    let main = Path::new("F:/dev/repo");
    let is_main = |git: &Path| git == main.join(".git");
    let want = Some(PathBuf::from("F:/dev/show-resources"));
    assert_eq!(beside_checkout(&main.join("rust/target/release"), is_main), want);
    assert_eq!(beside_checkout(&main.join(".claude/worktrees/w/rust/target/release"), is_main), want);
    assert_eq!(beside_checkout(Path::new("C:/elsewhere/bin"), is_main), None);
}

#[test]
fn the_resources_go_to_the_owners_database_where_its_drive_is() {
    let home = Path::new(r"D:\Stargate\ShowRefs");
    assert_eq!(HOME, r"D:\Stargate\ShowRefs");
    let (beside, documents) = (Some(PathBuf::from("F:/dev/show-resources")), PathBuf::from("C:/me/Documents/show-resources"));
    assert_eq!(first_of(None, home, |d| d == Path::new(r"D:\"), beside.clone(), documents.clone()), home);
    assert_eq!(first_of(None, home, |_| false, beside.clone(), documents.clone()), PathBuf::from("F:/dev/show-resources"));
    assert_eq!(first_of(None, home, |_| false, None, documents.clone()), documents);
    let chosen = Some(PathBuf::from("E:/refs"));
    assert_eq!(first_of(chosen, home, |_| true, beside, documents), PathBuf::from("E:/refs"), "the folder chosen first");
}

#[test]
fn the_settings_are_read_in_their_ranges_and_written_keeping_the_others_keys() {
    let dir = shelf_folder("settings");
    let file = dir.join("Stargate").join("frame-tiles.json");
    let none = settings::read(&file);
    let mut keys = serde_json::Map::new();
    keys.insert("resources".into(), "E:/refs".into());
    let first = settings::write(&file, &keys);
    let after = settings::read(&file).resources;
    std::fs::write(&file, r#"{"other": 3, "resources": "E:/refs", "tile": 9000, "spacing": "Each Shot", "every_frames": 24, "frames": " "}"#).ok();
    let read = settings::read(&file);
    let was = read.clone();
    let now = Settings { tile: Some(300.0), video: Some(PathBuf::from("D:/v.mkv")), frame: Some(48), resources: Some(PathBuf::from("X:/never")), ..was.clone() };
    let keys = settings::changes(&was, &now);
    let again = settings::write(&file, &keys);
    let written = settings::read(&file);
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let gone = settings::write(&file, &settings::changes(&now, &Settings { frame: None, ..now.clone() }));
    let left = settings::read(&file).frame;
    std::fs::write(&file, "{ broken").ok();
    let refused = settings::write(&file, &keys);
    let kept = std::fs::read_to_string(&file).unwrap_or_default();
    std::fs::remove_dir_all(&dir).ok();
    assert_eq!((none, first, after), (Settings::default(), Ok(()), Some(PathBuf::from("E:/refs"))));
    assert_eq!((read.tile, read.spacing, read.every_frames, read.frames), (None, Some(Choice::Shots), Some(24), None), "out of range, or empty: none");
    assert_eq!(keys.keys().map(String::as_str).collect::<Vec<_>>(), ["frame", "tile", "video"], "the changed only, never the resources' folder");
    assert!(again.is_ok() && text.contains("\"other\": 3") && text.contains("E:/refs"), "{text}");
    assert_eq!((written.tile, written.frame, written.video), (Some(300.0), Some(48), Some(PathBuf::from("D:/v.mkv"))));
    assert_eq!((gone, left), (Ok(()), None), "a key none is taken out");
    assert!(refused.is_err() && kept == "{ broken", "a file that can't be read is never written over");
}

#[test]
fn a_video_is_known_by_its_kind() {
    for v in ["D:/e.mkv", "D:/e.MP4", "e.avi", "e.vob", "e.ts"] {
        assert!(is_video(Path::new(v)), "{v}");
    }
    for v in ["D:/e.png", "D:/e", "D:/mkv", "e.srt"] {
        assert!(!is_video(Path::new(v)), "{v}");
    }
    assert_eq!(VIDEOS.len(), 10);
}

#[test]
fn the_help_page_says_every_part_and_every_key_of_the_large_view_and_of_the_tiles() {
    for part in ["Spacing", "Shots", "Tiles", "Chosen", "Tags", "Pictures", "Chosen pictures", "Folder", "Large view"] {
        assert!(!HELP.part(part).is_empty(), "{part} has its words");
    }
    let keys = |k: &[ui::help::Key]| k.iter().map(|k| k.key).collect::<Vec<_>>();
    assert_eq!(keys(VIEW_KEYS), ["Left, Right", "Shift + Left, Right", "Up, Down", "K", "F", "S", "C", "Esc"]);
    assert_eq!(keys(TILE_KEYS), ["Click, Ctrl + Click", "Shift + Click", "Ctrl + Shift + Click", "Double click", "Esc"]);
    assert_eq!(HELP.keys.len(), VIEW_KEYS.len() + TILE_KEYS.len(), "the Helpbook says them all");
    assert!(HELP.keys.iter().all(|k| k.verb == Verb::Press && !k.does.is_empty()));
    assert!(HELP.about.len() < 200, "two lines at most, as the Ascended Editor's Helpbook holds them");
    assert!(HELP.part("Folder").contains(r"D:\Stargate\ShowRefs"), "where the resources are");
}

#[test]
fn tags_are_kept_once_whatever_their_case_and_a_session_asks_for_some() {
    let mut tags = vec![serde_json::json!({ "tag": "DHD", "about": "every side of it", "by": "claude", "day": "2026-12-22" })];
    assert_eq!(add_tag(&mut tags, " dhd ", "", "owner", "d"), "DHD");
    assert_eq!(add_tag(&mut tags, "gate room", "", "owner", "d"), "gate room");
    assert_eq!(add_tag(&mut tags, "Gate Room", "the ramp's side", "owner", "d"), "gate room");
    assert_eq!(tags.len(), 2);
    assert_eq!((tags[0]["by"].as_str(), tags[1]["about"].as_str()), (Some("claude"), Some("the ramp's side")));
    assert!(tags[1].get("about").is_some() && tags[0]["about"] == "every side of it");
    let index = vec![
        serde_json::json!({ "file": "pictures/a.png", "tags": ["gate room", "night"] }),
        serde_json::json!({ "file": "mine/b.jpg", "tags": ["Gate room"] }),
        serde_json::json!({ "file": "pictures/c.png" }),
    ];
    let seen = shown(&tags, &index);
    let t = |name: &str, about: &str, asked, count| Tag { name: name.into(), about: about.into(), asked, count };
    assert_eq!(seen, [t("DHD", "every side of it", true, 0), t("gate room", "the ramp's side", false, 2), t("night", "", false, 1)]);
}

#[test]
fn a_picture_is_tagged_once_a_tag_and_untagged_keeping_its_line() {
    let (mut tags, mut index) = (Vec::new(), Vec::new());
    let p = kept_line("mine/b.jpg", "by hand", "2026-12-22");
    tag(&mut tags, &mut index, p.clone(), &["DHD".into()], "", "2026-12-22");
    tag(&mut tags, &mut index, p, &["dhd".into(), "night".into()], " its glow ", "2026-12-22");
    assert_eq!(index.len(), 1);
    assert_eq!(tags_of(&index[0]), ["DHD", "night"]);
    assert_eq!((index[0]["note"].as_str(), index[0]["source"].as_str()), (Some("its glow"), Some("by hand")));
    assert_eq!(tags.iter().map(|t| t["tag"].as_str().unwrap_or("")).collect::<Vec<_>>(), ["DHD", "night"], "tags given are added to the list");
    untag(&mut index, "mine/b.jpg", &["DHD".into()]);
    assert_eq!((tags_of(&index[0]), index.len()), (vec!["night".to_string()], 1));
}

#[test]
fn a_frame_line_says_what_where_and_when() {
    assert_eq!(day_written(0), "1970-01-01");
    assert_eq!(day_written(11016), "2000-02-29");
    assert_eq!(day_written(20809), "2026-12-22");
    assert_eq!(moment_written(20809 * 86_400 + 14 * 3600 + 3 * 60 + 5), "2026-12-22 14-03-05");
    let v = Video { path: PathBuf::from("D:/videos/an episode.mkv"), size: [720, 540], rate: NTSC, duration: 60.0, codec: "h264".into(), offset: 0.0 };
    let j = frame_line("pictures/an episode 00-02.002 f48.png", &v, 48, "2026-12-22");
    assert_eq!(j["file"], "pictures/an episode 00-02.002 f48.png");
    assert_eq!((j["video"].as_str(), j["source"].as_str()), (Some("an episode.mkv"), Some("D:/videos/an episode.mkv")));
    assert_eq!((j["time"].as_str(), j["seconds"].as_f64(), j["frame"].as_u64()), (Some("00:02.002"), Some(2.002), Some(48)));
    assert_eq!((j["size"][0].as_u64(), j["size"][1].as_u64(), j["day"].as_str()), (Some(720), Some(540), Some("2026-12-22")));
    let k = kept_line("pictures/pasted 2026-12-22 14-03-05.png", "clipboard", "2026-12-22");
    assert_eq!((k["source"].as_str(), k.get("frame")), (Some("clipboard"), None));
}

/// A folder of resources of its own for a test, empty.
fn shelf_folder(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("frames-test-{}-{test}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).ok();
    dir
}

#[test]
fn files_that_cant_be_read_are_never_written_over() {
    let root = shelf_folder("unread");
    std::fs::write(root.join(TAGS), "[{\"tag\": \"DHD\",").ok();
    let tried = tag_all(&Files::new(root.clone()), vec![kept_line("a.png", "by hand", "d")], &["DHD".into()], "");
    let tags = std::fs::read_to_string(root.join(TAGS)).unwrap_or_default();
    let index = root.join(INDEX).exists();
    std::fs::remove_dir_all(&root).ok();
    assert!(tried.is_err_and(|e| e.contains("tags.json")));
    assert_eq!((tags.as_str(), index), ("[{\"tag\": \"DHD\",", false));
}

#[test]
fn every_picture_of_the_resources_is_found_those_put_in_by_hand_too() {
    let root = shelf_folder("found");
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
    shelf.tagged = vec![("mine/art/A.JPG".into(), vec!["DHD".into(), "night".into()]), ("d.webp".into(), vec!["dhd".into()])];
    shelf.picked = ["DHD".to_string()].into();
    let all = g.shown(&shelf);
    g.only_picked = true;
    let with_dhd = g.shown(&shelf);
    shelf.picked = ["DHD".to_string(), "night".to_string()].into();
    let with_both = g.shown(&shelf);
    g.bare = true;
    let bare = g.shown(&shelf);
    drop(g);
    std::fs::remove_dir_all(&root).ok();
    assert_eq!(files, ["d.webp", "mine/art/A.JPG", "pictures/b.png"]);
    assert_eq!(all, files, "a tag picked shows only its pictures when asked");
    assert_eq!(with_dhd, ["d.webp", "mine/art/A.JPG"]);
    assert_eq!(with_both, ["mine/art/A.JPG"]);
    assert_eq!(bare, ["pictures/b.png"]);
}

#[test]
fn frames_tagged_are_kept_in_pictures_and_indexed_once() {
    let Some(tools) = ffmpeg() else { return eprintln!("no ffmpeg: not tried") };
    let clip = coded(&tools, "tagged");
    let v = probe(&tools, &clip).expect("probed");
    let root = clip.with_file_name("show-resources");
    let (sent, got) = channel();
    let kept = |frames: Vec<u64>, with: &[&str], note: &str| {
        tag_frames(&tools, &v, frames, with.iter().map(|w| w.to_string()).collect(), note.into(), Files::new(root.clone()), &sent);
        match got.recv_timeout(Duration::from_secs(60)) {
            Ok(Msg::Kept(r)) => r,
            _ => Err("no answer".into()),
        }
    };
    let first = kept(vec![3, 90], &["colours"], "the colour");
    let again = kept(vec![90, 100], &["Colours", "a cut near"], "");
    let (tags, index) = load(&root).unwrap_or_default();
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap_or_default();
    let files = pictures_in(&root);
    std::fs::remove_dir_all(clip.with_file_name("")).ok();
    assert_eq!(first.as_deref(), Ok("Tagged 2 frames: colours"));
    assert_eq!(again.as_deref(), Ok("Tagged 2 frames: Colours, a cut near"));
    assert_eq!(readme, README);
    let named = ["coded_00-00.125_colours.png", "coded_00-03.754_colours.png", "coded_00-04.171_colours-a-cut-near.png"];
    assert_eq!(files, named.map(|n| format!("{PICTURES}/{n}")), "named short, each frame once (90 kept again is the same picture)");
    let got: Vec<(u64, Vec<String>)> = index.iter().map(|p| (p["frame"].as_u64().unwrap_or(0), tags_of(p))).collect();
    let s = |a: &[&str]| a.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    assert_eq!(got, [(3, s(&["colours"])), (90, s(&["colours", "a cut near"])), (100, s(&["colours", "a cut near"]))]);
    assert_eq!(index[1]["note"], "the colour");
    assert_eq!(tags.iter().map(|t| (t["tag"].as_str().unwrap_or(""), t["by"].as_str().unwrap_or(""))).collect::<Vec<_>>(), [("colours", "owner"), ("a cut near", "owner")]);
}

#[test]
fn a_picture_is_read_for_its_tile_at_one_size() {
    let Some(tools) = ffmpeg() else { return eprintln!("no ffmpeg: not tried") };
    let root = shelf_folder("thumb");
    let tall = root.join("tall.png");
    let made = tools.command("ffmpeg").args(["-v", "error", "-y", "-f", "lavfi", "-i", "color=c=red:s=90x160", "-frames:v", "1"]).arg(&tall).status();
    let out = tools.command("ffmpeg").args(thumb_arguments(&tall)).output();
    std::fs::remove_dir_all(&root).ok();
    assert!(made.is_ok_and(|s| s.success()));
    let rgba = out.map(|o| o.stdout).unwrap_or_default();
    let [w, h] = THUMB;
    assert_eq!(rgba.len(), (w * h * 4) as usize);
    // (Fitted: red, opaque, in the middle; clear at the sides.)
    let at = |x: u32, y: u32| &rgba[((y * w + x) * 4) as usize..((y * w + x) * 4 + 4) as usize];
    assert!(at(w / 2, h / 2)[0] > 200 && at(w / 2, h / 2)[3] == 255);
    assert_eq!(at(2, h / 2)[3], 0);
}

/// A sender as slow as a window that takes two seconds to take each message: a thread sending is held that long.
fn slow() -> (Sent, mpsc::Receiver<Msg>) {
    let (tx, rx) = mpsc::channel();
    (
        Arc::new(move |m| {
            drop(tx.send(m));
            std::thread::sleep(Duration::from_secs(2));
        }),
        rx,
    )
}

#[test]
fn dropped_its_decoder_its_pictures_reader_and_its_scan_wait_for_nothing() {
    let Some(tools) = ffmpeg() else { return eprintln!("no ffmpeg: not tried") };
    let clip = coded(&tools, "dropped");
    let v = probe(&tools, &clip).expect("probed");
    let (sent, got) = slow();
    let d = Decoder::kept_in(&tools, &v, &sent, 1, &clip.with_file_name("tiles"));
    d.want(vec![Run { frames: vec![0, 1, 2, 3], size: [32, 18], view: false }]);
    let decoding = matches!(got.recv_timeout(Duration::from_secs(30)), Ok(Msg::Picture(..)));
    let at = Instant::now();
    drop(d);
    let decoder = at.elapsed();
    let scan = Scan::start(&tools, &v, &sent, 3).expect("started");
    let scanning = got.recv_timeout(Duration::from_secs(30)).is_ok();
    let at = Instant::now();
    drop(scan);
    let scanned = at.elapsed();
    let root = clip.with_file_name("pictures");
    std::fs::create_dir_all(&root).ok();
    let made = tools.command("ffmpeg").args(["-v", "error", "-y", "-f", "lavfi", "-i", "color=c=red:s=90x160", "-frames:v", "1"]).arg(root.join("a.png")).status();
    let mut g = Gallery::new(&tools, root.clone(), &sent);
    g.listed(pictures_in(&root));
    // (Its reader asked for the picture in view by a frame drawn; then held by the slow sender.)
    let ctx = egui::Context::default();
    let shelf = Shelf::new(root.clone());
    let all = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
    ctx.run_ui(egui::RawInput::default(), |ui| drop(g.ui(ui, all, 220.0, &shelf))).textures_delta.clear();
    let (mut read, until) = (false, Instant::now() + Duration::from_secs(60));
    while !read && Instant::now() < until {
        read = matches!(got.recv_timeout(Duration::from_secs(5)), Ok(Msg::Thumb(..)));
    }
    let at = Instant::now();
    drop(g);
    let reader = at.elapsed();
    std::fs::remove_dir_all(clip.with_file_name("")).ok();
    assert!(made.is_ok_and(|s| s.success()) && decoding && scanning && read);
    let quick = Duration::from_millis(500);
    assert!(decoder < quick && scanned < quick && reader < quick, "dropped in {decoder:?}, {scanned:?}, {reader:?}, a thread held two seconds");
}

/// Frames drawn of the tool over `r`, in a screen of 2000 by 1200 points, until `done` (30 s at most); the last frame's shapes.
fn drawn(ctx: &egui::Context, t: &mut FrameTiles, r: egui::Rect, events: Vec<egui::Event>, done: impl Fn(&FrameTiles) -> bool) -> Vec<egui::epaint::ClippedShape> {
    let until = Instant::now() + Duration::from_secs(30);
    let mut events = events;
    loop {
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(2000.0, 1200.0))),
            events: std::mem::take(&mut events),
            // (The time, so two clicks close together are a double click.)
            time: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_secs_f64()),
            ..Default::default()
        };
        let mut out = ctx.run_ui(raw, |ui| drop(ui.scope_builder(egui::UiBuilder::new().max_rect(r), |ui| t.ui(ui, true))));
        // (The pictures given to the card, here to none.)
        out.textures_delta.clear();
        if done(t) || Instant::now() > until {
            return out.shapes;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// What was drawn outside `r` (shapes, as clipped), if anything.
fn outside(shapes: &[egui::epaint::ClippedShape], r: egui::Rect) -> Vec<String> {
    shapes
        .iter()
        .filter_map(|c| {
            let seen = c.shape.visual_bounding_rect().intersect(c.clip_rect);
            (seen.is_positive() && !r.expand(1.0).contains_rect(seen)).then(|| format!("{seen:?}"))
        })
        .collect()
}

/// The words drawn.
fn words(shapes: &[egui::epaint::ClippedShape]) -> String {
    let mut all = String::new();
    for c in shapes {
        if let egui::Shape::Text(t) = &c.shape {
            all.push_str(t.galley.text());
            all.push('\n');
        }
    }
    all
}

#[test]
fn it_opens_at_once_then_reads_its_settings_and_keeps_them_as_they_change() {
    let dir = shelf_folder("kept");
    let file = dir.join("frame-tiles.json");
    std::fs::write(&file, r#"{"other": 1, "tile": 300, "spacing": "every N frames", "every_frames": 24, "frames": "E:/frames", "video": "E:/gone.mkv", "frame": 7}"#).ok();
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let mut t = FrameTiles::kept_in(&ctx, Tools::default(), None, Some(file.clone()));
    t.set_resources(dir.clone());
    let r = egui::Rect::from_min_size(egui::pos2(100.0, 50.0), egui::vec2(1600.0, 900.0));
    drawn(&ctx, &mut t, r, Vec::new(), |t| t.settings().tile == Some(300.0));
    let k = t.settings();
    let written = |t: &mut FrameTiles| {
        drawn(&ctx, t, r, Vec::new(), |_| std::fs::read_to_string(&file).is_ok_and(|s| s.contains("every_seconds")));
        std::fs::read_to_string(&file).unwrap_or_default()
    };
    let text = written(&mut t);
    drop(t);
    std::fs::remove_dir_all(&dir).ok();
    assert_eq!((k.tile, k.spacing, k.every_frames, k.frames), (Some(300.0), Some(Choice::EveryFrames), Some(24), Some(PathBuf::from("E:/frames"))));
    assert_eq!((k.video, k.frame), (None, None), "a video no longer there isn't opened again");
    assert!(text.contains("\"other\": 1") && text.contains("\"tile\": 300") && text.contains("every_seconds"), "{text}");
    assert!(text.contains("E:/gone.mkv"), "the last video is kept till another is read: {text}");
}

#[test]
fn it_draws_only_inside_the_rect_it_is_given_however_small() {
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let dir = shelf_folder("rect");
    let mut t = FrameTiles::kept_in(&ctx, Tools::default(), None, None);
    t.set_resources(dir.clone());
    let wide = egui::Rect::from_min_size(egui::pos2(100.0, 50.0), egui::vec2(1600.0, 900.0));
    let narrow = egui::Rect::from_min_size(egui::pos2(100.0, 50.0), egui::vec2(320.0, 600.0));
    let shapes = drawn(&ctx, &mut t, wide, Vec::new(), |t| t.settings().spacing.is_some());
    assert_eq!(outside(&shapes, wide), Vec::<String>::new());
    let shapes = drawn(&ctx, &mut t, narrow, Vec::new(), |_| true);
    assert_eq!(outside(&shapes, narrow), Vec::<String>::new());
    assert!(words(&shapes).contains("No video yet"));
    let Some(tools) = ffmpeg() else { return eprintln!("no ffmpeg: the video not tried") };
    let clip = coded(&tools, "rect");
    let mut t = FrameTiles::kept_in(&ctx, tools, Some(clip.clone()), None);
    t.set_resources(dir.clone());
    drawn(&ctx, &mut t, wide, Vec::new(), |t| t.held().1 > 0);
    let shapes = drawn(&ctx, &mut t, wide, Vec::new(), |_| true);
    assert_eq!(outside(&shapes, wide), Vec::<String>::new());
    // (The first tile double-clicked, seen large.)
    for e in clicks(tile_at(wide, 0), egui::Modifiers::NONE, 2) {
        drawn(&ctx, &mut t, wide, e, |_| true);
    }
    let large = drawn(&ctx, &mut t, wide, Vec::new(), |t| t.held().1 > 8);
    let small = drawn(&ctx, &mut t, narrow, Vec::new(), |_| true);
    drop(t);
    std::fs::remove_dir_all(&dir).ok();
    std::fs::remove_dir_all(clip.with_file_name("")).ok();
    assert!(words(&large).contains("frame 0") && words(&small).contains("frame 0"), "seen large: {}", words(&small));
    assert_eq!((outside(&large, wide), outside(&small, narrow)), (Vec::new(), Vec::new()));
}

#[test]
fn its_pictures_are_held_under_the_budget_it_is_given() {
    assert_eq!(BUDGET, 128_000_000);
    assert!(TILE.0 < TILE.2 && TILE.2 < TILE.1);
    let (tiles, view, pictures) = frames::shares(16_000_000);
    assert!(tiles + view + pictures <= 16_000_000 && tiles >= view && view > 0 && pictures > 0);
    assert_eq!(frames::gallery::held(pictures), 48);
    let Some(tools) = ffmpeg() else { return eprintln!("no ffmpeg: not tried") };
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let clip = coded(&tools, "budget");
    let dir = shelf_folder("budget-shelf");
    let file = dir.join("frame-tiles.json");
    std::fs::write(&file, r#"{"spacing": "every frame", "tile": 80}"#).ok();
    let mut t = FrameTiles::kept_in(&ctx, tools, Some(clip.clone()), Some(file));
    t.set_resources(dir.clone());
    let r = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1600.0, 900.0));
    // (Tiles of every frame, small: more than the budget holds.)
    let shown = drawn(&ctx, &mut t, r, Vec::new(), |t| t.held().1 > 20);
    let before = t.held();
    let budget = 20 * 64 * 36;
    t.set_budget(budget);
    let at_once = t.held();
    let frames = std::cell::Cell::new(0);
    drawn(&ctx, &mut t, r, Vec::new(), |_| {
        frames.set(frames.get() + 1);
        frames.get() > 20
    });
    let after = t.held();
    drop(t);
    std::fs::remove_dir_all(&dir).ok();
    std::fs::remove_dir_all(clip.with_file_name("")).ok();
    assert!(before.1 > 20, "{before:?} {}", words(&shown));
    assert!(at_once.0 <= budget && after.0 <= budget, "held {at_once:?}, then {after:?}, under {budget}");
}

#[test]
fn a_tag_is_added_and_the_tags_read_in_threads() {
    let root = shelf_folder("added");
    let files = Files::new(root.clone());
    let none = added(&files, "  ", "");
    let (sent, got) = channel();
    frames::resources::add(files.clone(), " DHD ".into(), "every side".into(), &sent);
    let first = got.recv_timeout(Duration::from_secs(10));
    let then = got.recv_timeout(Duration::from_secs(10));
    std::fs::remove_dir_all(&root).ok();
    assert!(none.is_err());
    assert!(matches!(first, Ok(Msg::Added(Ok(ref n))) if n == "DHD"));
    let Ok(Msg::Shelf(at, Ok(read))) = then else { panic!("the tags read again") };
    assert_eq!((at, read.tags.len(), read.tags[0].about.as_str()), (root, 1, "every side"));
}

#[test]
fn the_runners_keys_reach_egui_by_their_names() {
    use winit::keyboard::KeyCode as C;
    for (code, key) in [
        (C::ArrowLeft, egui::Key::ArrowLeft),
        (C::ArrowDown, egui::Key::ArrowDown),
        (C::PageUp, egui::Key::PageUp),
        (C::Escape, egui::Key::Escape),
        (C::KeyK, egui::Key::K),
        (C::KeyF, egui::Key::F),
        (C::KeyS, egui::Key::S),
        (C::KeyC, egui::Key::C),
        (C::Enter, egui::Key::Enter),
        (C::Backspace, egui::Key::Backspace),
    ] {
        assert_eq!(ui::input::key_of(&format!("{code:?}")), Some(key), "{code:?}");
    }
}

/// Where the tile `i` of the first row lies, in `r` at 1600 by 900 points, tiles 220 points wide, five in a row, beside the settings.
fn tile_at(r: egui::Rect, i: u32) -> egui::Pos2 {
    egui::pos2(r.left() + 18.5 * ui::look::UNIT + 2.0 + 80.0 + 110.0 + i as f32 * 230.0, r.top() + 3.6 * ui::look::UNIT + 2.0 + 10.0 + 60.0)
}

/// `n` clicks at a place, keys held, a frame's events each, then the pointer gone.
fn clicks(at: egui::Pos2, modifiers: egui::Modifiers, n: usize) -> Vec<Vec<egui::Event>> {
    let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers };
    let mut frames = vec![vec![egui::Event::PointerMoved(at)]];
    for _ in 0..n {
        frames.push(vec![press(true)]);
        frames.push(vec![press(false)]);
    }
    frames.push(vec![egui::Event::PointerGone]);
    frames
}

#[test]
fn a_click_anywhere_on_a_tile_chooses_it_again_lets_it_go_and_a_double_click_opens_it() {
    let Some(tools) = ffmpeg() else { return eprintln!("no ffmpeg: not tried") };
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let clip = coded(&tools, "clicks");
    let dir = shelf_folder("clicks-shelf");
    let mut t = FrameTiles::kept_in(&ctx, tools, Some(clip.clone()), None);
    t.set_resources(dir.clone());
    let r = egui::Rect::from_min_size(egui::pos2(100.0, 50.0), egui::vec2(1600.0, 900.0));
    drawn(&ctx, &mut t, r, Vec::new(), |t| t.held().1 > 0);
    let made = words(&drawn(&ctx, &mut t, r, Vec::new(), |t| t.made() == (4, 4)));
    let made = (t.made(), made.contains("4 / 4"));
    let click = |t: &mut FrameTiles, i: u32, modifiers: egui::Modifiers, n: usize| {
        let mut shapes = Vec::new();
        for e in clicks(tile_at(r, i), modifiers, n) {
            shapes = drawn(&ctx, t, r, e, |_| true);
        }
        std::thread::sleep(Duration::from_millis(400));
        shapes
    };
    click(&mut t, 0, egui::Modifiers::NONE, 1);
    let one = t.chosen();
    click(&mut t, 0, egui::Modifiers::NONE, 1);
    let none = t.chosen();
    let (ctrl, shift) = (egui::Modifiers::CTRL, egui::Modifiers::SHIFT);
    click(&mut t, 0, egui::Modifiers::NONE, 1);
    click(&mut t, 2, shift, 1);
    let run = t.chosen();
    click(&mut t, 2, shift, 1);
    let run_again = t.chosen();
    click(&mut t, 3, ctrl, 1);
    click(&mut t, 0, ctrl, 1);
    click(&mut t, 2, ctrl | shift, 1);
    let added = t.chosen();
    click(&mut t, 2, ctrl, 1);
    click(&mut t, 3, shift, 1);
    let in_place = t.chosen();
    let esc = vec![egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }];
    let hinted = words(&drawn(&ctx, &mut t, r, esc.clone(), |_| true));
    let cleared = t.chosen();
    let opened = click(&mut t, 2, egui::Modifiers::NONE, 2);
    let after_double = t.chosen();
    drop(t);
    std::fs::remove_dir_all(&dir).ok();
    std::fs::remove_dir_all(clip.with_file_name("")).ok();
    // (Every 2 s of a clip of 6 s at 23.976 frames a second: the tiles are frames 0, 48, 95, 143.)
    assert_eq!(made, ((4, 4), true), "every tile made, and said so");
    assert_eq!((one, none), (vec![0], vec![]), "a click chooses, a click again lets go");
    assert_eq!(run, [0, 48, 95], "Shift+click: from the one last clicked");
    assert_eq!(run_again, Vec::<u64>::new(), "Shift+click on a run all chosen: let go");
    assert_eq!(added, [0, 48, 95, 143], "Ctrl+click: one more, the others kept; Ctrl+Shift+click: the run from it added");
    assert_eq!(in_place, [95, 143], "Shift+click: the run from the last clicked without Shift, in place of the others");
    assert_eq!(cleared, Vec::<u64>::new(), "Esc lets all go");
    for k in TILE_KEYS {
        assert!(hinted.contains(k.key) && hinted.contains(k.does), "{} hinted: {hinted}", k.key);
    }
    assert!(words(&opened).contains("frame 95") && after_double.is_empty(), "a double click opens it, choosing nothing: {after_double:?}");
}

//! The Audio Tuner's second phase (docs/ascended-editor-plan/10-the-audio-tuner.md): today's sound beside another way of hearing the same place, brought to
//! one loudness; what a file proposes, heard again as it is saved; a place written to files with no window.
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ascended::sounds::Sounds;
use ascended::sounds::file::alone;
use ascended::sounds::look::RANGES;
use ascended::sounds::there::{By, Kept};
use ascended::sounds::ways::matched;
use base::jobs::Pool;
use sound::RATE;
use sound::clips::Clips;
use sound::ears::{Ears, HEADS};
use sound::layers::{Layer, Layers};
use sound::meter::Meter;
use sound::own::Own;

/// A `rust/` of its own, with nothing but the propositions put there.
struct Root(PathBuf);
impl Root {
    fn new(name: &str) -> Root {
        let to = std::env::temp_dir().join(format!("ascended sounds {name} {}", std::process::id()));
        std::fs::create_dir_all(to.join("ascended/sounds/leaves")).unwrap_or_else(|e| panic!("{e}"));
        Root(to)
    }
    fn put(&self, letter: char, text: &str) {
        std::fs::write(self.0.join(format!("ascended/sounds/leaves/{letter}.json")), text).unwrap_or_else(|e| panic!("{e}"));
    }
}
impl Drop for Root {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}
fn asked(words: &[&str]) -> Sounds {
    let mut s = Sounds::unplayed(Clips::default());
    s.ask(&words.iter().map(|w| w.to_string()).collect::<Vec<_>>()).unwrap_or_else(|e| panic!("{e}"));
    s
}
/// Beaten as the editor beats it, `then` looked at after each; how long till it was so.
fn till(s: &mut Sounds, (pool, root): (&Pool, &Path), mut then: impl FnMut(&Sounds) -> bool) -> Duration {
    let since = Instant::now();
    while !then(s) {
        assert!(since.elapsed().as_secs() < 60, "{}", s.said());
        s.ways.files(&s.look, (pool, root));
        s.frames(None, pool, 0.02);
        std::thread::sleep(Duration::from_millis(5));
    }
    since.elapsed()
}
fn loud(pcm: &[f32], ears: Ears) -> f32 {
    let mut m = Meter::new(ears, RATE);
    m.hear(pcm);
    m.all().whole
}

/// A proposition 9 dB louder in the world is told to be louder, and what comes out of the two is as loud: the louder of them as it was, the softer brought up.
#[test]
fn the_two_ways_come_out_at_one_loudness() {
    let (root, pool) = (Root::new("loudness"), Pool::for_this_computer());
    root.put('a', r#"{"about": "Louder needles", "wind-voices": {"needles": {}, "broad leaves": {"level": 3.0}}}"#);
    let mut s = asked(&["Woods", "A wind", "only leaves", "A"]);
    till(&mut s, (&pool, &root.0), |s| s.settled() && s.other);
    let m = s.ways.matched(&s.look).unwrap_or_else(|| panic!("not measured"));
    assert!((m.lufs[0] - m.lufs[1]).abs() > 0.5, "{m:?}: these two are not as loud by themselves");
    let kept = s.kept(None).unwrap_or_else(|e| panic!("{e}"));
    let ways: Vec<_> = kept.ways.iter().map(|w| w.1.clone()).collect();
    let all = kept.kept.heard(&ways, kept.by, 16.0);
    let [a, b] = [0, 1].map(|k| loud(&all[k], kept.by.ears));
    assert!((a - b).abs() < 0.4, "{a} and {b} LUFS, from {m:?}");
    assert!((a.max(b) - m.lufs[0].max(m.lufs[1])).abs() < 0.4, "{a} and {b}, from {m:?}: at the louder's");
    // (Each at its own again.)
    s.look.matched = false;
    s.frames(None, &pool, 0.02);
    assert!(s.hearing_other().is_some_and(|o| o.brought.is_none()));
}

/// The plan's own words: "a proposition's file saved is heard within a second or two".
#[test]
fn a_file_saved_is_heard_within_two_seconds_and_a_wrong_one_stays_as_it_was() {
    let (root, pool) = (Root::new("saved"), Pool::for_this_computer());
    root.put('a', r#"{"about": "One", "sounds": {"leaves": {"level": 20}}}"#);
    let mut s = asked(&["Woods", "A", "own loudness"]);
    let level = |s: &Sounds| s.hearing_other().map(|o| o.named("leaves").spl);
    till(&mut s, (&pool, &root.0), |s| level(s) == Some(20.0) && s.other);
    root.put('a', r#"{"about": "Two", "sounds": {"leaves": {"level": 31.5}}}"#);
    let took = till(&mut s, (&pool, &root.0), |s| level(s) == Some(31.5));
    assert!(took < Duration::from_secs(2), "{took:?}");
    root.put('a', r#"{"about": "Three", "sounds": {"leaves": {"level": "loud"}}}"#);
    till(&mut s, (&pool, &root.0), |s| s.ways.proposed.iter().any(|p| p.wrong.as_ref().is_some_and(|w| w.contains("level"))));
    assert_eq!(level(&s), Some(31.5), "as it last was");
    root.put('b', r#"{"about": "Another", "sounds": {}}"#);
    till(&mut s, (&pool, &root.0), |s| s.ways.proposed.len() == 2);
}

/// Today's way is as the game has it, whatever is proposed or tried beside it.
#[test]
fn what_is_tried_is_the_other_ways_alone() {
    let (root, pool) = (Root::new("tried"), Pool::for_this_computer());
    let mut s = asked(&["Woods"]);
    let wind = sound::own::place_of(sound::table::row("wind").unwrap_or(&sound::table::TABLE[0]));
    let mut f = Own::default().rows[wind];
    f.spl += 12.0;
    s.ways.tried.push((wind, f));
    till(&mut s, (&pool, &root.0), |s| s.settled());
    assert!(!s.other && s.hearing().is_some_and(|h| *h.own() == Own::default()));
    assert_eq!(s.hearing_other().map(|o| o.rows[wind]), Some(f));
    s.look.other = true;
    s.frames(None, &pool, 0.02);
    assert!(s.other && s.hearing().is_some_and(|h| h.own().rows[wind] == f));
    assert_eq!(s.kept(None).map(|k| k.ways.iter().map(|w| w.0.clone()).collect::<Vec<_>>()), Ok(vec!["today's".to_string(), "as tried".into()]));
}

/// The eleven voices the wind may have: each of the covers that has one is heard by it, and measured beside today's hiss.
#[test]
fn the_winds_voices_are_each_heard_on_a_cover_of_their_own_at_todays_loudness() {
    let clips = Arc::new(Clips::default());
    let by = By { ears: Ears::Headphones(HEADS[1]), range: RANGES[1].1, layers: Layers::ALL, one_ear: false };
    let ways = [(Own::default(), clips.clone()), (Own::voiced(), clips)];
    for cover in [4, 5] {
        let mut l = ascended::sounds::look::Look::default();
        l.placed(cover);
        let m = matched(&Kept::Cover(l, 1), Layer::Leaves, &ways, by);
        assert!(m.by().is_some(), "{cover}: {m:?}");
        assert!((m.lufs[0] - m.lufs[1]).abs() > 0.1, "{cover}: {m:?}: another sound than today's");
    }
}

/// "A session reads a cover's figures and picture with no window."
#[test]
fn a_cover_is_written_with_no_window() {
    let to = std::env::temp_dir().join(format!("ascended heard {}", std::process::id()));
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let said = alone(&root, &to.join("woods.png"), &["Woods", "Dawn", "A wind", "A", "4 s"].map(String::from)).unwrap_or_else(|e| panic!("{e}"));
    for file in ["woods.png", "woods.txt", "woods, today's.wav", "woods, A.wav"] {
        let long = std::fs::metadata(to.join(file)).map(|m| m.len()).unwrap_or(0);
        assert!(long > 200, "{file}: {long}");
    }
    assert!(["today's: ", "A: ", "LUFS", "by octave", "longest gap"].iter().all(|w| said.contains(w)), "{said}");
    std::fs::remove_dir_all(&to).ok();
    assert!(alone(&root, &to.join("no.png"), &["Woods".into(), "Q".into(), "1 s".into()]).is_err());
}

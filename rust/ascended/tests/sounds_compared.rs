//! The Audio Tuner's second phase (docs/ascended-editor-plan/10-the-audio-tuner.md): today's sound beside another way of hearing the same place, brought to
//! one loudness; what a file proposes, heard again as it is saved; a place written to files with no window.
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ascended::sounds::Sounds;
use ascended::sounds::file::alone;
use ascended::sounds::look::{Look, RANGES, Whose};
use ascended::sounds::scenes::{self, SCENES};
use ascended::sounds::there::{By, Doing, Kept, placed};
use ascended::sounds::ways::matched;
use base::jobs::Pool;
use sound::RATE;
use sound::clips::Clips;
use sound::ears::{Ears, HEADS};
use sound::layers::{Layer, Layers, Place};
use sound::meter::Meter;
use sound::own::{HIDES, NIGHT, Own, VOICED, WATER};
use sound::render::Between;

/// A `rust/` of its own, with nothing but the propositions put there.
struct Root(PathBuf);
impl Root {
    fn new(name: &str) -> Root {
        let to = std::env::temp_dir().join(format!("ascended sounds {name} {}", std::process::id()));
        for of in ["leaves", "hides"] {
            std::fs::create_dir_all(to.join("ascended/sounds").join(of)).unwrap_or_else(|e| panic!("{e}"));
        }
        Root(to)
    }
    fn put(&self, letter: char, text: &str) {
        self.of("leaves", letter, text);
    }
    fn of(&self, folder: &str, letter: char, text: &str) {
        std::fs::write(self.0.join(format!("ascended/sounds/{folder}/{letter}.json")), text).unwrap_or_else(|e| panic!("{e}"));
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
        let mut l = Look::default();
        l.placed(cover);
        let m = matched(&Kept::Cover(l, 1), Layers::alone(Layer::Leaves), &ways, by);
        assert!(m.by().is_some(), "{cover}: {m:?}");
        assert!((m.lufs[0] - m.lufs[1]).abs() > 0.1, "{cover}: {m:?}: another sound than today's");
    }
}

/// Today's, and the other with all of a family's voices as Game - Sound made them.
fn with(family: &str) -> [(Own, Arc<Clips>); 2] {
    let clips = Arc::new(Clips::default());
    [(Own::default(), clips.clone()), (Own::whole(family), clips)]
}
fn all_heard(layers: Layers) -> By {
    By { ears: Ears::Headphones(HEADS[1]), range: RANGES[1].1, layers, one_ear: true }
}
fn scene(name: &str) -> Look {
    SCENES.iter().find(|s| s.name == name).unwrap_or_else(|| panic!("no {name}")).look()
}

/// Water behind a thing is softer in what is proposed than today, and as loud once one is past it; an open gate takes more than one at rest, a DHD next to nothing.
#[test]
fn what_stands_between_takes_some_of_the_water_behind_it() {
    let loses = |name: &str, east: f32| {
        let l = Look { walks: false, stands: [east, 0.0], ..scene(name) };
        let all = Kept::Cover(l, 1).heard(&with(HIDES), all_heard(Layers::alone(Layer::Water)), 4.0);
        let [today, other] = [0, 1].map(|k| loud(&all[k], Ears::Headphones(HEADS[1])));
        today - other
    };
    for (name, least, most) in [
        ("Past an open gate", 6.0, 25.0),
        ("Past a gate at rest", -0.5, 5.0),
        ("Past a jumper", 5.0, 25.0),
        ("Past a great boulder", 3.0, 25.0),
        ("Past a small boulder", 0.2, 15.0),
        ("Past a DHD", -0.5, 5.0),
    ] {
        let (behind, clear) = (loses(name, 0.0), loses(name, 10.0));
        println!("{name}: {behind:.1} dB behind it, {clear:.1} dB past it");
        assert!((least..most).contains(&behind), "{name}: {behind:.1} dB behind it");
        assert!(clear.abs() < 1.0, "{name}: {clear:.1} dB past it");
    }
}

/// What hides is never brought to today's loudness: it would undo itself. It is let out at once, with nothing to measure.
#[test]
fn what_hides_is_heard_at_its_own_loudness() {
    let (root, pool) = (Root::new("hides"), Pool::for_this_computer());
    root.of("hides", 'a', r#"{"about": "Things hide", "what-hides": {"things": {}, "woods": {}}}"#);
    let mut s = asked(&["Past a jumper", "A"]);
    assert!(s.look.matched && s.look.family == Whose::Hides);
    till(&mut s, (&pool, &root.0), |s| s.settled() && s.other);
    assert!(s.ways.matched(&s.look).is_none() && s.ways.brings(&s.look).is_none());
    assert!(s.hearing_other().is_some_and(|o| o.brought.is_none() && *o == Own { brought: None, ..Own::whole(HIDES) }));
    assert!(s.said().contains("how much it takes"), "{}", s.said());
}

/// Every place a family is to be heard in lets it out: the other way is another sound there than today's.
#[test]
fn every_place_lets_out_what_it_is_for() {
    let family = |w: Whose| match w {
        Whose::Of(Layer::Water) => WATER,
        Whose::Of(_) => VOICED,
        Whose::Hides => HIDES,
        Whose::Night => NIGHT,
    };
    for whose in [Whose::Of(Layer::Leaves), Whose::Of(Layer::Water), Whose::Hides, Whose::Night] {
        assert!(scenes::of(whose).count() > 4, "{whose:?}");
    }
    for s in &SCENES {
        // (What hides is judged where it hides: the walk begins in the clear.)
        let l = Look { walks: false, ..s.look() };
        let all = Kept::Cover(l, 1).heard(&with(family(s.whose)), all_heard(s.whose.layers().unwrap_or(if l.sings.is_some() { Layers::alone(Layer::Birds) } else { Layers::alone(Layer::Water) })), 10.0);
        let power = |of: &mut dyn Iterator<Item = f32>| of.map(|v| f64::from(v * v)).sum::<f64>();
        let own = power(&mut all[0].iter().copied()).max(power(&mut all[1].iter().copied()));
        let apart = power(&mut all[0].iter().zip(&all[1]).map(|(a, b)| a - b));
        println!("{}: {:.1} dB apart of what is heard", s.name, 10.0 * (apart / own.max(1e-30)).log10());
        // (Through a gate at rest and over a DHD hardly anything is lost, which is what they are there to show: `what_stands_between_takes_some_of_the_water_behind_it`.)
        let least = if s.whose == Whose::Hides { 1e-5 } else { 1e-3 };
        assert!(own > 1e-9 && apart > least * own, "{}: {own:e}, {apart:e} apart", s.name);
    }
}

/// All that sounds in a place in its first seconds, heard by a family.
fn marks(l: &Look, family: &str) -> Vec<sound::layers::Told> {
    let mut b = Between::new(Ears::Headphones(HEADS[1]), RANGES[1].1, Arc::new(Clips::default()), RATE);
    b.hearing.heard_by(&Own::whole(family));
    let (mut doing, mut last, mut all) = (Doing::default(), None, Vec::<sound::layers::Told>::new());
    b.render(6.0, |h, now| {
        placed(l, 1, h.wind.speed, |p, _| {
            if last.is_none() {
                h.world(&p.world);
            }
            doing.beat(h, (now, now - last.unwrap_or(now), now < 1.0), p, l);
        });
        last = Some(now);
        for t in h.told() {
            all.retain(|o| o.id != t.id);
            all.push(t);
        }
    });
    all
}

/// The brook proposed is heard from its own bank, where the map draws it: five steps north of the ear, not from all round.
#[test]
fn the_brook_is_heard_from_its_bank() {
    let told = marks(&scene("A brook, five steps off"), WATER);
    let banks: Vec<_> = told.iter().filter(|t| t.row.name == "bank").collect();
    assert!(!banks.is_empty(), "{told:?}");
    let nearest = banks.iter().filter_map(|t| if let Place::At(at) = t.place { Some(at) } else { None }).min_by(|a, b| a.length().total_cmp(&b.length()));
    let at = nearest.unwrap_or_else(|| panic!("{banks:?}"));
    assert!((3.0..10.0).contains(&at.z), "{at}: its edge is 4 m north, its middle 6");
}

/// A lake wide enough for the wind: its lapping is heard by its edge over the light wind that makes it, not under it (as its pond's was).
#[test]
fn a_lake_laps_loud_enough_to_judge() {
    let told = marks(&scene("A lake's edge, in a breeze"), WATER);
    let most = |of: fn(&sound::layers::Told) -> bool| told.iter().filter(|t| of(t)).map(|t| t.spl).fold(f32::MIN, f32::max);
    let (laps, wind) = (most(|t| t.row.name == "lapping"), most(|t| t.layer == Layer::Wind));
    println!("lapping {laps:.0} dB, the wind {wind:.0}");
    assert!(laps > wind, "{laps} dB, the wind {wind}: {told:?}");
}

/// The night's callers stand somewhere, each of the kind its place is for.
#[test]
fn the_nights_callers_have_places_of_their_own() {
    for (name, layer) in [("A meadow's crickets", Layer::Insects), ("A pond's frogs", Layer::Frogs), ("A jungle's bush crickets", Layer::Insects), ("An owl, in a wood", Layer::Birds)] {
        let told = marks(&scene(name), NIGHT);
        let near = told.iter().filter(|t| t.layer == layer && matches!(t.place, Place::At(_))).count();
        println!("{name}: {near} with a place");
        assert!(near > 0, "{name}: {told:?}");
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

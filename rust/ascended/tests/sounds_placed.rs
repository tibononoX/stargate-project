//! The Audio Tuner's places (docs/ascended-editor-plan/10-the-audio-tuner.md): each lets out what it is there for; a sound's figures tried are heard as they
//! are moved; a place written to files with no window.
use std::path::Path;
use std::sync::Arc;

use ascended::sounds::Sounds;
use ascended::sounds::file::alone;
use ascended::sounds::look::{Look, RANGES};
use ascended::sounds::scenes::SCENES;
use ascended::sounds::there::{By, Doing, Kept, placed};
use base::jobs::Pool;
use sound::RATE;
use sound::clips::Clips;
use sound::ears::{Ears, HEADS};
use sound::layers::{Layer, Layers, Place, Told};
use sound::own::{HIDES, NIGHT, Own, VOICED, WATER, place_of};
use sound::render::Between;
use sound::table::row;

/// A figure moved is heard from the next beat on, so many dB louder at the ear; what comes out is measured as it goes, its loudness told anew; let go of, it is
/// the game's again. Nothing is written by it.
#[test]
fn what_is_tried_is_heard_at_once_and_let_go_of() {
    let (mut s, pool) = (Sounds::unplayed(Clips::default()), Pool::for_this_computer());
    s.ask(&["Meadows".to_string(), "Noon".into(), "a brook".into(), "life None".into()]).unwrap_or_else(|e| panic!("{e}"));
    let k = place_of(row("wind").unwrap_or_else(|| panic!("no wind")));
    let wind = |s: &Sounds| s.hearing().map(|h| h.told()).into_iter().flatten().find(|t| t.row.name == "wind").map_or(0.0, |t| t.spl);
    let on = |s: &mut Sounds, beats: usize| (0..beats).for_each(|_| s.frames(None, &pool, 0.05));
    on(&mut s, 80);
    assert!(s.settled() && s.hearing().is_some_and(|h| *h.own() == Own::game()), "as the game has it");
    let was = wind(&s);
    let mut f = s.tried.own().rows[k];
    f.spl += 9.0;
    s.tried.tries(k, f);
    on(&mut s, 1);
    // (Its gusts go on: a beat of them is less than a decibel or two.)
    assert!((wind(&s) - was - 9.0).abs() < 2.0, "{was} then {}", wind(&s));
    assert!(s.hearing().is_some_and(|h| h.own().rows[k] == f));
    on(&mut s, 80);
    assert!(s.measured.as_ref().is_some_and(|m| m.loud.is_some() && m.drawn > 100), "{}", s.said());
    s.tried.lets_go(k);
    on(&mut s, 1);
    assert!(s.hearing().is_some_and(|h| *h.own() == Own::game()));
}

/// A place's first seconds by a family's voices, and by none, as the bare table has it.
fn by_and_without(l: &Look, family: &str, layers: Layers, seconds: f32) -> [Vec<f32>; 2] {
    let (kept, by) = (Kept::Cover(*l, 1), By { ears: Ears::Headphones(HEADS[1]), range: RANGES[1].1, layers });
    [Own::whole(family), Own::default()].map(|own| kept.heard(&own, Arc::new(Clips::default()), by, seconds))
}
fn scene(name: &str) -> Look {
    SCENES.iter().find(|s| s.name == name).unwrap_or_else(|| panic!("no {name}")).look()
}

/// Water behind a thing is softer at the ear than with nothing hiding it, and as loud once one is past it; an open gate takes more than one at rest, a DHD next
/// to nothing.
#[test]
fn what_stands_between_takes_some_of_the_water_behind_it() {
    let level = |l: &Look, own: Own| marks(l, own).iter().filter(|t| t.row.name == "bank").map(|t| t.spl).fold(f32::MIN, f32::max);
    let loses = |name: &str, east: f32| {
        let l = Look { walks: false, stands: [east, 0.0], ..scene(name) };
        level(&l, Own::default()) - level(&l, Own::whole(HIDES))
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
        // (The jumper is long: from 10 m to its side it still stands a little before the farther water.)
        assert!(clear.abs() < 2.0 && clear <= behind, "{name}: {clear:.1} dB past it");
    }
}

/// Every place lets out what it is for: without its family's voices it is another sound. (Where a thing hides water, by its level at the ear: above. The ear gets
/// used to what is left.)
#[test]
fn every_place_lets_out_what_it_is_for() {
    for family in [VOICED, WATER, HIDES, NIGHT] {
        assert!(SCENES.iter().filter(|s| s.family == family).count() > 4, "{family}");
    }
    let layers = |s: &ascended::sounds::scenes::Scene, l: &Look| match s.family {
        VOICED => Layers::alone(Layer::Leaves),
        NIGHT => {
            let mut all = Layers::alone(Layer::Birds);
            [Layer::Insects, Layer::Frogs].into_iter().for_each(|l| all.set(l, true));
            all
        }
        _ if l.sings.is_some() => Layers::alone(Layer::Birds),
        _ => Layers::alone(Layer::Water),
    };
    for (s, l) in SCENES.iter().map(|s| (s, s.look())).filter(|(_, l)| l.between.is_none()) {
        let [with, without] = by_and_without(&l, s.family, layers(s, &l), 10.0);
        let power = |of: &mut dyn Iterator<Item = f32>| of.map(|v| f64::from(v * v)).sum::<f64>();
        let own = power(&mut with.iter().copied()).max(power(&mut without.iter().copied()));
        let apart = power(&mut with.iter().zip(&without).map(|(a, b)| a - b));
        println!("{}: {:.1} dB apart of what is heard", s.name, 10.0 * (apart / own.max(1e-30)).log10());
        assert!(own > 1e-9 && apart > 1e-3 * own, "{}: {own:e}, {apart:e} apart", s.name);
    }
}

/// All that sounds in a place in its first seconds.
fn marks(l: &Look, own: Own) -> Vec<Told> {
    let mut b = Between::new(Ears::Headphones(HEADS[1]), RANGES[1].1, Arc::new(Clips::default()), RATE);
    b.hearing.heard_by(&own);
    let (mut doing, mut last, mut all) = (Doing::default(), None, Vec::<Told>::new());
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

/// The brook is heard from its own bank, where the map draws it: five steps north of the ear, not from all round.
#[test]
fn the_brook_is_heard_from_its_bank() {
    let told = marks(&scene("A brook, five steps off"), Own::game());
    let banks: Vec<_> = told.iter().filter(|t| t.row.name == "bank").collect();
    assert!(!banks.is_empty(), "{told:?}");
    let nearest = banks.iter().filter_map(|t| if let Place::At(at) = t.place { Some(at) } else { None }).min_by(|a, b| a.length().total_cmp(&b.length()));
    let at = nearest.unwrap_or_else(|| panic!("{banks:?}"));
    assert!((3.0..10.0).contains(&at.z), "{at}: its edge is 4 m north, its middle 6");
}

/// A lake wide enough for the wind: its lapping is heard by its edge over the light wind that makes it, not under it (as its pond's was).
#[test]
fn a_lake_laps_loud_enough_to_judge() {
    let told = marks(&scene("A lake's edge, in a breeze"), Own::game());
    let most = |of: fn(&Told) -> bool| told.iter().filter(|t| of(t)).map(|t| t.spl).fold(f32::MIN, f32::max);
    let (laps, wind) = (most(|t| t.row.name == "lapping"), most(|t| t.layer == Layer::Wind));
    println!("lapping {laps:.0} dB, the wind {wind:.0}");
    assert!(laps > wind, "{laps} dB, the wind {wind}: {told:?}");
}

/// The night's callers stand somewhere, each of the kind its place is for.
#[test]
fn the_nights_callers_have_places_of_their_own() {
    for (name, layer) in [("A meadow's crickets", Layer::Insects), ("A pond's frogs", Layer::Frogs), ("A jungle's bush crickets", Layer::Insects), ("An owl, in a wood", Layer::Birds)] {
        let told = marks(&scene(name), Own::game());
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
    let said = alone(&root, &to.join("woods.png"), &["Woods", "Dawn", "A wind", "4 s"].map(String::from)).unwrap_or_else(|e| panic!("{e}"));
    for file in ["woods.png", "woods.txt", "woods.wav"] {
        let long = std::fs::metadata(to.join(file)).map(|m| m.len()).unwrap_or(0);
        assert!(long > 200, "{file}: {long}");
    }
    assert!(["Woods, ", "LUFS", "by octave", "longest gap"].iter().all(|w| said.contains(w)), "{said}");
    std::fs::remove_dir_all(&to).ok();
    assert!(alone(&root, &to.join("no.png"), &["Woods".into(), "Q".into(), "1 s".into()]).is_err());
}

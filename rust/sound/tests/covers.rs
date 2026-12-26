//! The sound reads the land (docs/systems/what-is-heard.md): each cover's own voices, heard from where the land is of it; a river on its side.
use std::sync::Arc;

use base::glam::Vec3;
use base::stream::Stream;
use rules::environment::Biome;
use rules::system::Life as Lives;
use sound::RATE;
use sound::beds::{BARE, Land, Of, Patch, Water, ring};
use sound::calls::{ChorusKind, SongKind};
use sound::clips::Clips;
use sound::covers::{COVERS, lot_of};
use sound::ears::{Ears, HEADS};
use sound::foley::Ground;
use sound::layers::{Layer, Layers, Place, Told, Voice};
use sound::life::{Class, Moment};
use sound::living::Living;
use sound::loudness::Range;
use sound::place::{EARTH, Nothing};
use sound::render::{Between, band, channel};
use sound::score::{Listener, World};
use sound::wind::{BREEZE, Spot};

const WOODS: u8 = 4;
const MEADOWS: u8 = 5;
const MARSH: u8 = 24;

fn of(cover: u8) -> Patch {
    let c = &COVERS[usize::from(cover)];
    Patch { trees: c.trees, grass: c.grass, of: Of::Cover(cover), ..BARE }
}
/// A land told by where a place is, east and north of a mark, m; how far the ear is from that mark.
struct Lies<F: Fn(f32, f32) -> Patch>(F, [f32; 2]);
impl<F: Fn(f32, f32) -> Patch> Land for Lies<F> {
    fn at(&self, east: f32, north: f32) -> Patch {
        (self.0)(self.1[0] + east, self.1[1] + north)
    }
}
fn world(biome: Biome) -> World {
    of_seed(biome, 11)
}
fn of_seed(biome: Biome, seed: u32) -> World {
    World { biome, variant: None, lives: Lives::Complex, habitability: 0.8, seed }
}
/// Looking north, so far east and north of the mark (the planet's x is east, its z south, as the game's chart).
fn ear([east, north]: [f32; 2]) -> Listener {
    Listener { at: [f64::from(east), 1.7, -f64::from(north)], ahead: [0.0, 0.0, -1.0], top: [0.0, 1.0, 0.0], up: [0.0, 1.0, 0.0], air: EARTH }
}
const MORNING: Moment = Moment { sun: 18.0, rising: Some(true), season: None, celsius: 20.0, wind: 3.0 };
const STILL: Spot = Spot { breeze: BREEZE, high: 1.7, rough: 0.03, rise: 0.0, from: Vec3::ZERO };

/// So many seconds of a land, walked east at `pace` m/s from the mark: what was heard, each beat, with where the ear was.
fn walked(land: impl Fn(f32, f32) -> Patch + Copy, m: &Moment, (seconds, pace): (f32, f32), mut each: impl FnMut(f32, &[Told])) {
    let mut b = Between::new(Ears::Headphones(HEADS[1]), Range::Normal, Arc::new(Clips::default()), RATE);
    b.hearing.world(&world(Biome::Forest));
    b.render(seconds, |h, t| {
        let at = [t as f32 * pace, 0.0];
        h.beat(t, &ear(at), &Nothing, &Lies(land, at), m, &STILL);
        each(at[0], &h.told());
    });
}

#[test]
fn a_river_on_the_left_is_heard_on_the_left_and_a_dry_land_has_no_water() {
    // (A stream running north and south, 20 m to the west, in a wood.)
    let by = |west: f32| move |east: f32, _: f32| Patch { water: if (east + west).abs() < 6.0 { Water::River(0.2) } else { Water::Dry }, ..of(WOODS) };
    let beside = |west: f32| {
        let mut b = Between::new(Ears::Headphones(HEADS[1]), Range::Normal, Arc::new(Clips::default()), RATE);
        b.hearing.layers = Layers::alone(Layer::Water);
        b.hearing.world(&world(Biome::Forest));
        let land = Lies(by(west), [0.0; 2]);
        let pcm = b.render(3.0, |h, t| h.beat(t, &ear([0.0; 2]), &Nothing, &land, &MORNING, &STILL));
        let from = 2 * RATE as usize;
        let of = |c: usize| band(&channel(&pcm, 2, c)[from..], 2000.0, 8000.0, RATE);
        (of(0) - of(1), of(0).max(of(1)))
    };
    let ((left, loud), (right, _)) = (beside(20.0), beside(-20.0));
    assert!(left > 3.0 && right < -3.0 && loud > -70.0, "to the west {left:.1} dB louder in the left ear, to the east {right:.1}; {loud:.0}");
    let mut water = 0;
    walked(|_, _| of(WOODS), &MORNING, (3.0, 0.0), |_, told| water += told.iter().filter(|t| t.layer == Layer::Water).count());
    assert_eq!(water, 0, "no water, no water's sound");
}

#[test]
fn a_great_river_is_louder_and_lower_than_a_brook() {
    let flow = |f: f32| ring(&Lies(move |east, _| Patch { water: if east.abs() < 9.0 { Water::River(f) } else { Water::Dry }, ..of(MEADOWS) }, [0.0; 2])).flow();
    assert!([0.1, 0.9].iter().all(|f| flow(*f).is_some_and(|had| (had - f).abs() < 1e-4)), "{:?} {:?}", flow(0.1), flow(0.9));
    assert_eq!(ring(&Lies(|_, _| of(MEADOWS), [0.0; 2])).flow(), None);
    // As it is heard: how loud at the ear, and how much more of it is below 500 Hz than above 2000. (What comes out is less apart: the ear is used to each.)
    let heard = |f: f32| {
        let mut b = Between::new(Ears::Headphones(HEADS[1]), Range::Normal, Arc::new(Clips::default()), RATE);
        b.hearing.layers = Layers::alone(Layer::Water);
        b.hearing.world(&world(Biome::Forest));
        let land = Lies(move |east, _| Patch { water: if (east - 20.0).abs() < 6.0 { Water::River(f) } else { Water::Dry }, ..of(MEADOWS) }, [0.0; 2]);
        let mut loud = 0.0f32;
        let pcm = b.render(4.0, |h, t| {
            h.beat(t, &ear([0.0; 2]), &Nothing, &land, &MORNING, &STILL);
            loud = h.told().iter().filter(|t| t.layer == Layer::Water).map(|t| t.spl).fold(0.0, f32::max);
        });
        let right = &channel(&pcm, 2, 1)[2 * RATE as usize..];
        let [low, high] = [(60.0, 500.0), (2000.0, 8000.0)].map(|(a, b)| band(right, a, b, RATE));
        (loud, low - high)
    };
    let (brook, great) = (heard(0.1), heard(0.9));
    println!("a brook {brook:?}, a great river {great:?}");
    assert!(great.0 > brook.0 + 3.0 && great.1 > brook.1 + 2.0, "a brook {brook:?}, a great river {great:?}");
}

#[test]
fn from_a_wood_onto_a_meadow_each_is_heard_where_it_is() {
    let land = |east: f32, _: f32| of(if east < 0.0 { WOODS } else { MEADOWS });
    let only = |k: SongKind, of: &[SongKind], not: &[SongKind]| of.contains(&k) && !not.contains(&k);
    let (mut of_wood, mut of_meadow) = (Vec::new(), Vec::new());
    // (Twenty worlds, five minutes each of who calls at their edge and from where, nothing rendered.)
    for seed in 11..31 {
        let w = of_seed(Biome::Forest, seed);
        let [woods, meadow] = [WOODS, MEADOWS].map(|c| lot_of(usize::from(c), &w).singers.iter().map(|s| s.kind).collect::<Vec<_>>());
        let (mut living, mut stream, mut due) = (Living::default(), Stream::new(seed, 3), Vec::new());
        living.world(&w);
        let r = ring(&Lies(land, [0.0; 2]));
        for k in 0..3000 {
            if k % 5 == 0 {
                living.round(&r, (Vec3::ZERO, 0.1 * f64::from(k)), &Nothing, &mut stream);
            }
            living.calls(0.1, &mut stream, |_| 0.2, &mut due);
        }
        for (s, at) in due.iter().filter(|(s, _)| s.class == Class::Bird) {
            if only(s.kind, &woods, &meadow) {
                of_wood.push(at.x);
            } else if only(s.kind, &meadow, &woods) {
                of_meadow.push(at.x);
            }
        }
    }
    assert!(of_wood.len() > 100 && of_meadow.len() > 100, "{} of the wood's, {} of the meadow's", of_wood.len(), of_meadow.len());
    // (The land is asked in sixteen ways: an edge is known to some fifth of how far off it is.)
    let far = |all: &[f32], side: f32| all.iter().map(|e| e * side).fold(f32::MIN, f32::max);
    assert!(
        far(&of_wood, 1.0) < 40.0 && far(&of_meadow, -1.0) < 40.0,
        "the wood's as far as {:.0} m in the meadow, the meadow's {:.0} m in the wood",
        far(&of_wood, 1.0),
        far(&of_meadow, -1.0)
    );
    // Far out on the meadow the wood is no longer heard.
    let w = world(Biome::Forest);
    let [woods, meadow] = [WOODS, MEADOWS].map(|c| lot_of(usize::from(c), &w).singers.iter().map(|s| s.kind).collect::<Vec<_>>());
    let mut late = 0;
    walked(land, &MORNING, (60.0, 7.0), |at, told| {
        for t in told.iter().filter(|t| at > 250.0 && t.layer == Layer::Birds) {
            let Voice::Song(k) = t.voice else { continue };
            assert!(!only(k, &woods, &meadow), "{k:?}, the wood's, {at:.0} m out on the meadow");
            late += 1;
        }
    });
    assert!(late > 0, "none sang on the meadow");
}

#[test]
fn a_marsh_s_pools_do_not_break_as_a_shore_does() {
    // (A pool ten metres across, 15 m to the east.)
    let surf = |water: Water, cover: u8| {
        let mut loud = 0.0f32;
        let land = move |east: f32, north: f32| Patch { water: if (east - 15.0).hypot(north) < 10.0 { water } else { Water::Dry }, ..of(cover) };
        walked(land, &MORNING, (2.0, 0.0), |_, told| loud = told.iter().filter(|t| t.row.name == "surf").map(|t| t.spl).fold(loud, f32::max));
        loud
    };
    assert_eq!(surf(Water::Lake, MARSH), 0.0);
    assert!(surf(Water::Lake, MEADOWS) > 40.0 && surf(Water::Sea, MEADOWS) > surf(Water::Lake, MEADOWS) + 6.0);
}

#[test]
fn the_meadow_s_insects_come_from_the_meadow_and_the_frogs_from_the_marsh() {
    let lean = |land: fn(f32, f32) -> Patch, m: Moment, kind: ChorusKind| {
        let mut at = None;
        walked(land, &m, (3.0, 0.0), |_, told| {
            if let Some(Place::Round(sides, ..)) = told.iter().find(|t| t.voice == Voice::Chorus(kind)).map(|t| t.place) {
                at = Some(sides.iter().map(|s| s.0 * s.1).sum::<Vec3>().x);
            }
        });
        at
    };
    let noon = Moment { sun: 50.0, ..MORNING };
    let night = Moment { sun: -30.0, rising: Some(false), ..MORNING };
    let meadow = lean(|e, _| of(if e < 10.0 { WOODS } else { MEADOWS }), noon, ChorusKind::Grasshoppers);
    assert!(meadow.is_some_and(|x| x > 0.4), "{meadow:?}");
    let marsh = lean(|e, _| of(if e > -10.0 { MEADOWS } else { MARSH }), night, ChorusKind::Frogs);
    assert!(marsh.is_some_and(|x| x < -0.4), "{marsh:?}");
    assert_eq!(lean(|_, _| of(MEADOWS), night, ChorusKind::Frogs), None, "no frog on dry ground");
}

#[test]
fn each_cover_has_its_own_and_none_what_would_be_false_there() {
    let still = ["ice", "dried sea bed", "sand sea", "fresh lava"];
    for (c, cover) in COVERS.iter().enumerate() {
        let (mut some, mut songs, mut crowds) = (0, Vec::new(), Vec::new());
        for seed in 0..60 {
            let w = World { seed, ..world(Biome::Plains) };
            let lot = lot_of(c, &w);
            some += usize::from(!lot.singers.is_empty() || lot.crowds.iter().any(Option::is_some));
            songs.extend(lot.singers.iter().map(|s| s.kind));
            crowds.extend(lot.crowds.iter().flatten().map(|k| k.0.kind));
            let none = lot_of(c, &World { lives: Lives::Microbial, ..w });
            assert!(none.singers.is_empty() && none.crowds.iter().all(Option::is_none) && none.bees.is_none(), "{} without complex life", cover.name);
        }
        assert_eq!(some == 0, still.contains(&cover.name), "{}: {some} worlds of 60", cover.name);
        // (What gives each away as false: docs/rust-plan/21-the-sound/04-the-covers.md.)
        let (has, sings) = (|k: ChorusKind| crowds.contains(&k), |k: SongKind| songs.contains(&k));
        match cover.name {
            "tundra" | "bare rock" | "high ground" | "polar desert" | "taiga" => assert!(crowds.is_empty(), "{}: insects or frogs", cover.name),
            "cold desert" => assert!(!has(ChorusKind::Cicadas) && !has(ChorusKind::Crickets)),
            "tussock moor" => assert!(!sings(SongKind::Whistle) && !has(ChorusKind::Crickets)),
            "meadows" => assert!(!sings(SongKind::Whistle)),
            "jungle" => assert!(!sings(SongKind::Trill)),
            "mangrove" | "salt marsh" | "beach" | "desert" => assert!(!has(ChorusKind::Frogs), "{}: frogs", cover.name),
            "Mediterranean scrub" => assert!(has(ChorusKind::Cicadas)),
            "marsh" | "swamp forest" => assert!(has(ChorusKind::Frogs)),
            _ => {}
        }
        assert!(cover.ground != Ground::Metal && cover.ground != Ground::Wood);
    }
}

#[test]
fn a_world_s_covers_share_their_kinds_and_two_worlds_do_not() {
    let kinds = |seed: u32| (0..COVERS.len()).flat_map(|c| lot_of(c, &World { seed, ..world(Biome::Forest) }).singers).map(|s| (s.kind as u32, s.seed)).collect::<Vec<_>>();
    let (a, b) = (kinds(3000), kinds(3001));
    let of = |all: &[(u32, u32)]| all.iter().copied().collect::<std::collections::BTreeSet<_>>();
    // (Some three kinds of whistler on the whole world, wherever they whistle.)
    for k in 0..25 {
        assert!(of(&a).iter().filter(|s| s.0 == k).count() <= 3);
    }
    assert!(of(&a).len() * 2 < a.len() && of(&a).is_disjoint(&of(&b)));
}

#[test]
fn a_made_life_stays_its_world_s_whatever_covers_its_land_has() {
    let mut b = Between::new(Ears::Headphones(HEADS[1]), Range::Normal, Arc::new(Clips::default()), RATE);
    b.hearing.world(&world(Biome::Lantern));
    let mut told = Vec::new();
    b.render(3.0, |h, t| {
        h.beat(t, &ear([0.0; 2]), &Nothing, &Lies(|_, _| of(MEADOWS), [0.0; 2]), &Moment { sun: -30.0, ..MORNING }, &STILL);
        told = h.told();
    });
    assert!(told.iter().any(|t| t.voice == Voice::Chorus(ChorusKind::Glass)) && !told.iter().any(|t| matches!(t.layer, Layer::Birds | Layer::Insects)), "{told:?}");
}

/// Flies and midges over the bog and the tundra, in a mild calm hour, not in the cold nor in a wind; none over a meadow.
#[test]
fn flies_are_over_the_bog_and_the_tundra_when_it_is_mild_and_calm() {
    let named = |name: &str| COVERS.iter().position(|c| c.name == name).unwrap_or_default() as u8;
    let flies = |cover: u8, celsius: f32, wind: f32| {
        let mut heard = false;
        walked(|_, _| of(cover), &Moment { celsius, wind, ..MORNING }, (3.0, 0.0), |_, told| heard |= told.iter().any(|t| t.voice == Voice::Flies));
        heard
    };
    for cover in [named("bog"), named("tundra")] {
        assert!(flies(cover, 13.0, 2.0) && !flies(cover, 3.0, 2.0) && !flies(cover, 13.0, 11.0), "{cover}");
    }
    assert!(!flies(MEADOWS, 20.0, 2.0));
}

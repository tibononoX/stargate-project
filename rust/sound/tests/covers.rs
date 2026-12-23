//! The sound reads the land (docs/systems/what-is-heard.md): each cover's own voices, heard from where the land is of it; a river on its side.
use std::sync::Arc;

use base::glam::Vec3;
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
use sound::life::Moment;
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
    World { biome, variant: None, lives: Lives::Complex, habitability: 0.8, seed: 11 }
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
    assert_eq!((flow(0.1), flow(0.9)), (Some(0.1), Some(0.9)));
    assert_eq!(ring(&Lies(|_, _| of(MEADOWS), [0.0; 2])).flow(), None);
}

/// Where each kind called from, east of the mark, on a land woods to the west of it and meadow to the east.
fn edge(land: impl Fn(f32, f32) -> Patch + Copy, how: (f32, f32)) -> Vec<(SongKind, f32)> {
    let (mut calls, mut seen) = (Vec::new(), std::collections::BTreeSet::new());
    walked(land, &MORNING, how, |at, told| {
        for t in told.iter().filter(|t| t.layer == Layer::Birds) {
            if let (Voice::Song(k), Place::At(p)) = (t.voice, t.place)
                && seen.insert(t.id)
            {
                calls.push((k, at + p.x));
            }
        }
    });
    calls
}
#[test]
fn from_a_wood_onto_a_meadow_each_is_heard_where_it_is() {
    let land = |east: f32, _: f32| of(if east < 0.0 { WOODS } else { MEADOWS });
    let w = world(Biome::Forest);
    // (Those that live in the one and not in the other, on this world.)
    let kinds = |c: u8| lot_of(usize::from(c), &w).singers.iter().map(|s| (s.kind, s.seed)).collect::<Vec<_>>();
    let (woods, meadow) = (kinds(WOODS), kinds(MEADOWS));
    let only = |k: SongKind, of: &[(SongKind, u32)], not: &[(SongKind, u32)]| of.iter().any(|s| s.0 == k) && !not.iter().any(|s| s.0 == k);
    let calls = edge(land, (180.0, 0.0));
    let of_wood: Vec<f32> = calls.iter().filter(|c| only(c.0, &woods, &meadow)).map(|c| c.1).collect();
    let of_meadow: Vec<f32> = calls.iter().filter(|c| only(c.0, &meadow, &woods)).map(|c| c.1).collect();
    assert!(of_wood.len() > 5 && of_meadow.len() > 5, "{calls:?}, the wood's {woods:?}, the meadow's {meadow:?}");
    // (The land is asked in sixteen ways: an edge is known to some fifth of how far off it is.)
    assert!(of_wood.iter().all(|e| *e < 25.0) && of_meadow.iter().all(|e| *e > -25.0), "the wood's from {of_wood:?}, the meadow's from {of_meadow:?}");
    // Far out on the meadow the wood is no longer heard, nor the meadow deep in the wood.
    let mut late = Vec::new();
    walked(land, &MORNING, (240.0, 2.0), |at, told| {
        late.extend(told.iter().filter(|t| at > 300.0 && t.layer == Layer::Birds).filter_map(|t| if let Voice::Song(k) = t.voice { Some(k) } else { None }));
    });
    assert!(!late.is_empty() && !late.iter().any(|k| only(*k, &woods, &meadow)), "{late:?}");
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

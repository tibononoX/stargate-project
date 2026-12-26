use std::sync::Arc;

use base::glam::Vec3;
use rules::environment::{BIOMES, Biome};
use rules::system::Life as Lives;
use sound::RATE;
use sound::beds::{BARE, Land, Patch, Water};
use sound::clips::Clips;
use sound::ears::{Ears, HEADS};
use sound::frame::Frame;
use sound::life::{Active, Moment, activity, life_of};
use sound::loudness::Range;
use sound::mixer::{Mixer, Order};
use sound::place::{EARTH, Nothing};
use sound::render::{band, channel, level, render};
use sound::score::{Hearing, Listener, World};
use sound::wind::{BREEZE, Spot, rough_of, wind};

/// Sea everywhere east of 40 m, grass on the land.
struct Coast;
impl Land for Coast {
    fn at(&self, east: f32, _north: f32) -> Patch {
        if east > 40.0 { Patch { water: Water::Sea, ..BARE } } else { Patch { grass: 0.8, ..BARE } }
    }
}
const NOON: Moment = Moment { sun: 40.0, rising: Some(false), season: None, celsius: 18.0, wind: 3.0 };
const STILL: Spot = Spot { breeze: BREEZE, high: 1.7, rough: 0.03, rise: 0.0, from: Vec3::ZERO };

/// Three waves on the coast looking `ahead` (in the ear's frame), the first seconds left out: its highs (2 to 8 kHz, where a head shadows), (left, right) dB.
fn on_the_coast(ahead: Vec3) -> (f32, f32) {
    let (tx, mut rx) = rtrb::RingBuffer::<Order>::new(1024);
    let clips = Arc::new(Clips::default());
    let ears = Ears::Headphones(HEADS[1]);
    let mut h = Hearing::new(tx, ears, Range::Normal, clips.clone());
    let mut m = Mixer::new(ears, RATE, clips);
    let at = [6.4e6, 0.0, 0.0];
    let f = Frame::at(at, [1.0, 0.0, 0.0]);
    let l = Listener { at, ahead: f.planet_way(ahead), top: f.planet_way(Vec3::Y), up: [1.0, 0.0, 0.0], air: EARTH };
    let mut next = 0.0;
    let pcm = render(&mut m, 30.0, |m, t| {
        if t >= next {
            next += 0.1;
            h.beat(f64::from(t), &l, &Nothing, &Coast, &NOON, &STILL);
            while let Ok(o) = rx.pop() {
                m.order(o);
            }
        }
    });
    let from = 2 * RATE as usize;
    let (left, right) = (channel(&pcm, 2, 0), channel(&pcm, 2, 1));
    (band(&left[from..], 2000.0, 8000.0, RATE), band(&right[from..], 2000.0, 8000.0, RATE))
}

#[test]
fn the_sea_is_heard_on_its_side_and_stays_there_as_the_head_turns() {
    // (The frame's x is east, z north: looking north the sea is on the right, looking south on the left.)
    let (l, r) = on_the_coast(Vec3::Z);
    assert!(r - l > 4.0, "looking north: left {l:.1} right {r:.1}");
    assert!(r > -54.0, "the sea is heard: {r:.1}");
    let (l, r) = on_the_coast(-Vec3::Z);
    assert!(l - r > 4.0, "looking south: left {l:.1} right {r:.1}");
}

#[test]
fn the_wind_is_stronger_high_on_a_crest_and_over_open_ground_and_never_past_the_free_air() {
    let open = wind(&Spot { breeze: BREEZE, high: 1.7, rough: rough_of(0.0, 0.8, false), rise: 0.0, from: Vec3::X }, 0.0);
    let wood = wind(&Spot { breeze: BREEZE, high: 1.7, rough: rough_of(1.0, 0.0, false), rise: 0.0, from: Vec3::X }, 0.0);
    let crest = wind(&Spot { breeze: BREEZE, high: 1.7, rough: rough_of(0.0, 0.8, false), rise: 60.0, from: Vec3::X }, 0.0);
    let aloft = wind(&Spot { breeze: BREEZE, high: 3000.0, rough: 0.03, rise: 0.0, from: Vec3::X }, 0.0);
    assert!(open.speed > 2.0 * wood.speed, "open {:.2} wood {:.2}", open.speed, wood.speed);
    assert!(crest.speed > open.speed * 1.2, "crest {:.2} open {:.2}", crest.speed, open.speed);
    assert!(aloft.speed <= 2.5 * BREEZE + 1e-3 && aloft.speed > BREEZE, "aloft {:.2}", aloft.speed);
    assert_eq!(open.from, Vec3::X);
    assert_eq!(wind(&STILL, 0.0).from, Vec3::ZERO);
}

#[test]
fn every_biome_with_complex_life_is_heard_none_without_and_its_birds_sing_by_day() {
    for b in BIOMES {
        let none = life_of(b, None, Lives::Microbial, 0.8, 7);
        assert!(none.singers.is_empty() && none.choruses.is_empty() && none.drones.is_empty(), "{b:?} without complex life");
        let life = life_of(b, None, Lives::Complex, 0.8, 7);
        let heard = life.singers.len() + life.choruses.len() + life.drones.len();
        // (As today: the bare and burnt lands, the ice and the caves have none.)
        if matches!(b, Biome::Desert | Biome::Ice | Biome::Volcanic | Biome::Rocky | Biome::Crystal | Biome::Saltflat | Biome::Cavern | Biome::Icecave) {
            assert_eq!(heard, 0, "{b:?}");
        } else {
            assert!(heard > 0, "{b:?} is still");
        }
    }
    let forest = life_of(Biome::Forest, None, Lives::Complex, 0.8, 7);
    let night = Moment { sun: -30.0, ..NOON };
    let by_day = |m: &Moment| forest.singers.iter().filter(|s| matches!(s.active, Active::Day | Active::Dawn)).map(|s| activity(s.class, s.active, m)).sum::<f32>();
    assert!(by_day(&NOON) > 0.3, "the forest's birds by day {}", by_day(&NOON));
    assert!(by_day(&night) < 0.05, "and at night {}", by_day(&night));
}

/// Calls begun in a minute in a forest at a moment, and how far the farthest came from (m).
fn calls(m: &Moment) -> (usize, f32) {
    let (tx, mut rx) = rtrb::RingBuffer::<Order>::new(4096);
    let mut h = Hearing::new(tx, Ears::Headphones(HEADS[1]), Range::Normal, Arc::new(Clips::default()));
    h.world(&World { biome: Biome::Forest, variant: None, lives: Lives::Complex, habitability: 0.8, seed: 11 });
    let at = [6.4e6, 0.0, 0.0];
    let f = Frame::at(at, [1.0, 0.0, 0.0]);
    let l = Listener { at, ahead: f.planet_way(Vec3::Z), top: f.planet_way(Vec3::Y), up: [1.0, 0.0, 0.0], air: EARTH };
    let (mut n, mut far) = (0, 0.0f32);
    for k in 0..600 {
        h.beat(f64::from(k) * 0.1, &l, &Nothing, &Coast, m, &STILL);
        while let Ok(o) = rx.pop() {
            if let Order::Start(_, _, p) = o {
                n += 1;
                far = far.max(p.late * 343.0);
            }
        }
    }
    (n, far)
}

#[test]
fn a_forests_birds_call_from_round_the_ear_by_day_and_hush_at_night() {
    let (day, far) = calls(&NOON);
    let (night, _) = calls(&Moment { sun: -30.0, celsius: 12.0, ..NOON });
    assert!(day >= 10, "{day} calls in a minute by day");
    assert!(far > 10.0, "the farthest from {far:.0} m");
    assert!(night * 2 < day, "{night} at night, {day} by day");
}

/// The gain a sound of the interface starts with, the player's volumes as `levels`.
fn screen_gain(levels: sound::score::Levels) -> f32 {
    let (tx, mut rx) = rtrb::RingBuffer::<Order>::new(64);
    let mut h = Hearing::new(tx, Ears::Headphones(HEADS[1]), Range::Normal, Arc::new(Clips::default()));
    h.levels = levels;
    h.screen("chat", sound::made::Gen::Silent);
    while let Ok(o) = rx.pop() {
        if let Order::Start(_, _, at) = o {
            return at.gain;
        }
    }
    panic!("no sound started");
}

#[test]
fn the_players_volumes_reach_the_mixer_all_of_it_times_its_kind() {
    use sound::score::Levels;
    let full = screen_gain(Levels::default());
    assert!(full > 0.0);
    let half = screen_gain(Levels { whole: 0.5, kinds: [1.0; 5] });
    assert!((half / full - 0.5).abs() < 1e-4, "all of it at half: {half} of {full}");
    // (The screens' own volume, the fifth; the gate's has no say over them.)
    let quarter = screen_gain(Levels { whole: 0.5, kinds: [0.0, 1.0, 1.0, 1.0, 0.5] });
    assert!((quarter / full - 0.25).abs() < 1e-4, "{quarter} of {full}");
    assert_eq!(screen_gain(Levels { whole: 1.0, kinds: [1.0, 1.0, 1.0, 1.0, 0.0] }), 0.0);
}

/// What is sent to the mixer in some seconds on the coast by day in a forest's life, `layers` alone heard: each voice's and each wide sound's loudest gain, by
/// its number; what plays at the end.
fn sent(layers: sound::layers::Layers) -> (std::collections::BTreeMap<(bool, usize), f32>, Vec<sound::layers::Told>) {
    let (tx, mut rx) = rtrb::RingBuffer::<Order>::new(4096);
    let mut h = Hearing::new(tx, Ears::Headphones(HEADS[1]), Range::Normal, Arc::new(Clips::default()));
    h.layers = layers;
    h.world(&World { biome: Biome::Forest, variant: None, lives: Lives::Complex, habitability: 0.8, seed: 11 });
    let at = [6.4e6, 0.0, 0.0];
    let f = Frame::at(at, [1.0, 0.0, 0.0]);
    let l = Listener { at, ahead: f.planet_way(Vec3::Z), top: f.planet_way(Vec3::Y), up: [1.0, 0.0, 0.0], air: EARTH };
    let mut gains = std::collections::BTreeMap::new();
    for k in 0..200 {
        h.beat(f64::from(k) * 0.1, &l, &Nothing, &Coast, &NOON, &STILL);
        while let Ok(o) = rx.pop() {
            let (what, gain) = match o {
                Order::Start(v, _, p) | Order::Place(v, p) => ((false, v), p.gain.max(p.send).max(p.body)),
                Order::Bed(b, s) | Order::BedSides(b, s) => ((true, b), s.gain.max(s.send).max(s.lfe)),
                _ => continue,
            };
            let g = gains.entry(what).or_insert(0.0f32);
            *g = g.max(gain);
        }
    }
    (gains, h.told())
}

#[test]
fn one_layer_alone_is_as_loud_as_among_the_others_and_they_are_silent() {
    use sound::layers::{Layer, Layers, Place};
    let (all, told) = sent(Layers::ALL);
    let (birds, alone) = sent(Layers::alone(Layer::Birds));
    let (beasts, _) = sent(Layers::alone(Layer::Beasts));
    let (water, _) = sent(Layers::alone(Layer::Water));
    // (The points of a coast's day are its birds and its far beasts; its wide sounds its wind, its leaves, its water, its insects.)
    assert!(all.keys().filter(|k| k.0).count() >= 4 && all.keys().any(|k| !k.0), "{all:?}");
    for (what, gain) in &all {
        assert_eq!(birds[what].max(beasts[what]), if what.0 { 0.0 } else { *gain }, "{what:?}");
        // (The surf and the sea, by the mixer's own places.)
        assert_eq!(water[what], if what.0 && (2..=4).contains(&what.1) { *gain } else { 0.0 }, "{what:?}");
    }
    assert!(birds.values().any(|g| *g > 0.0));
    // What plays is told the same, but for what is played of it: the sea to the east, at the right as one looks north.
    assert_eq!(told.len(), alone.len());
    assert!(told.iter().zip(&alone).all(|(a, b)| (a.id, a.layer, a.spl, a.place) == (b.id, b.layer, b.spl, b.place) && b.played == (a.played && a.layer == Layer::Birds)));
    let surf = told.iter().find(|t| t.row.name == "surf").unwrap_or_else(|| panic!("no surf in {told:?}"));
    let Place::Round(sides, _, far) = surf.place else { panic!("the surf is wide") };
    // (A shore runs from side to side: its sides are shared, but most of it is on the sea's.)
    let lean = sides.iter().map(|s| s.0 * s.1).sum::<Vec3>();
    assert!(lean.x > 0.5 && lean.x > 2.0 * lean.z.abs() && far > 10.0 && far < 80.0 && surf.spl > 40.0, "{surf:?}");
    // (A tool draws them against the first, its strongest: the east here, not the first the mixer has, the north.)
    assert!(sides[0].0.x > 0.9 && sides.iter().all(|s| s.1 <= sides[0].1), "{surf:?}");
}

#[test]
fn a_call_is_told_as_near_and_as_loud_as_it_is() {
    use sound::layers::{Layer, Place};
    let (_, told) = sent(sound::layers::Layers::ALL);
    for t in told.iter().filter(|t| t.layer == Layer::Birds) {
        let Place::At(at) = t.place else { panic!("a bird is somewhere: {t:?}") };
        assert!((4.0..=130.0).contains(&at.length()) && t.spl <= t.open + 0.5 && t.spl > 0.0, "{t:?}");
    }
}

/// From high over a beach the surf is as far off as one is high, not at one's feet: flown over, it is no roar.
#[test]
fn the_surf_is_as_far_off_as_one_is_high_over_it() {
    struct Beach;
    impl Land for Beach {
        fn at(&self, _: f32, _: f32) -> Patch {
            Patch { water: Water::Sea, ..BARE }
        }
    }
    let of = |high: f32| {
        let (tx, _rx) = rtrb::RingBuffer::<Order>::new(4096);
        let mut h = Hearing::new(tx, Ears::Headphones(HEADS[1]), Range::Normal, Arc::new(Clips::default()));
        let at = [6.4e6 + f64::from(high), 0.0, 0.0];
        let f = Frame::at(at, [1.0, 0.0, 0.0]);
        let l = Listener { at, ahead: f.planet_way(Vec3::Z), top: f.planet_way(Vec3::Y), up: [1.0, 0.0, 0.0], air: EARTH };
        (0..20).for_each(|k| h.beat(0.1 * f64::from(k), &l, &Nothing, &Beach, &NOON, &Spot { high, ..STILL }));
        h.bed_db[2]
    };
    let (stood, over) = (of(1.7), of(55.0));
    println!("the surf: stood in it {stood:.1} dB, 55 m over it {over:.1}");
    assert!(stood > 60.0 && (15.0..20.0).contains(&(stood - over)), "{stood} {over}");
}

/// A world opened: nothing is heard till it is in, then it comes little by little to the level it stays at, never over it. (The ear was used to a quiet room's as
/// it began: a windy meadow was heard 10 dB too loud for a second or two; the owner, 2026-12-25.)
#[test]
fn a_world_is_heard_once_it_is_in_and_never_louder_than_it_stays() {
    struct Meadow;
    impl Land for Meadow {
        fn at(&self, _: f32, _: f32) -> Patch {
            Patch { grass: 0.8, ..BARE }
        }
    }
    let of = |waits: bool| {
        let (tx, mut rx) = rtrb::RingBuffer::<Order>::new(4096);
        let (ears, clips) = (Ears::Headphones(HEADS[1]), Arc::new(Clips::default()));
        let mut h = Hearing::new(tx, ears, Range::Normal, clips.clone());
        let mut m = Mixer::new(ears, RATE, clips);
        let at = [6.4e6, 0.0, 0.0];
        let f = Frame::at(at, [1.0, 0.0, 0.0]);
        let l = Listener { at, ahead: f.planet_way(Vec3::Z), top: f.planet_way(Vec3::Y), up: [1.0, 0.0, 0.0], air: EARTH };
        let mut next = 0.0;
        let pcm = render(&mut m, 12.0, |m, t| {
            if t >= next {
                next += 1.0 / 60.0;
                if waits && t < 2.0 {
                    h.waits();
                } else if t >= 2.0 {
                    h.beat(f64::from(t), &l, &Nothing, &Meadow, &NOON, &Spot { breeze: 3.0 * BREEZE, ..STILL });
                }
                while let Ok(o) = rx.pop() {
                    m.order(o);
                }
            }
        });
        channel(&pcm, 2, 0).chunks((0.25 * RATE) as usize).map(level).collect::<Vec<_>>()
    };
    let (was, is) = (of(false), of(true));
    let stays = |x: &[f32]| x[24..].iter().sum::<f32>() / x[24..].len() as f32;
    println!("each quarter of a second from when it is in; the ear unused to it {:.0?}; now {:.0?}; it stays at {:.1}", &was[8..24], &is[8..24], stays(&is));
    assert!(is[..8].iter().all(|l| *l < -100.0), "heard before it is in: {:.0?}", &is[..8]);
    let most = |x: &[f32]| x[8..24].iter().fold(-200.0f32, |a, v| a.max(*v));
    assert!(most(&was) > stays(&was) + 5.0, "too loud as it began, without it");
    assert!(most(&is) < stays(&is) + 2.5, "never over what it stays at: {:.1}, {:.1}", most(&is), stays(&is));
    assert!(is[8] < stays(&is) - 10.0 && is[15] > stays(&is) - 3.0, "little by little, there within two seconds");
}

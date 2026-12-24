//! Birds in their places (docs/systems/the-lands-voices.md): in a tree that stands there, answered by another, silent as one comes near and after the kawoosh.
use std::collections::BTreeMap;
use std::sync::Arc;

use base::glam::Vec3;
use base::stream::Stream;
use rules::environment::Biome;
use rules::system::Life as Lives;
use sound::beds::{BARE, Land, Of, Patch, ring};
use sound::clips::Clips;
use sound::covers::{COVERS, lot_of};
use sound::ears::{Ears, HEADS};
use sound::layers::{Layer, Place, Told, Voice};
use sound::life::{Class, Moment};
use sound::living::Living;
use sound::loudness::Range;
use sound::made::{Gen, Wind};
use sound::mixer::Order;
use sound::place::{Around, EARTH, Trees};
use sound::score::{Hearing, Listener, Ticket, World};
use sound::wind::{BREEZE, Spot};

const WOODS: u8 = 4;
const MEADOWS: u8 = 5;
const MORNING: Moment = Moment { sun: 18.0, rising: Some(true), season: None, celsius: 20.0, wind: 3.0 };
const STILL: Spot = Spot { breeze: BREEZE, high: 1.7, rough: 0.03, rise: 0.0, from: Vec3::ZERO };

/// A wood with a tree somewhere in each square of 9 m, its ground 1.7 m under an ear so far east and north of its mark; its trees there yet, or not.
#[derive(Clone, Copy)]
struct Wood {
    at: [f32; 2],
    cover: u8,
    grown: bool,
    /// Its sun over the horizon, degrees.
    sun: f32,
}
const SQUARE: f32 = 9.0;
/// A square's tree: where it is, east and north of the mark, and how high it stands.
fn tree_of(i: i32, j: i32) -> ([f32; 2], f32) {
    let h = |k: i32| ((i * 7919 + j * 104_729 + k * 31).wrapping_mul(1_103_515_245) >> 8 & 1023) as f32 / 1023.0;
    ([(i as f32 + 0.1 + 0.8 * h(1)) * SQUARE, (j as f32 + 0.1 + 0.8 * h(2)) * SQUARE], 12.0 + 10.0 * h(3))
}
fn near(at: [f32; 2]) -> impl Iterator<Item = ([f32; 2], f32)> {
    let [i, j] = at.map(|v| (v / SQUARE).floor() as i32);
    (-2..=2).flat_map(move |di| (-2..=2).map(move |dj| tree_of(i + di, j + dj)))
}
impl Land for Wood {
    fn at(&self, _: f32, _: f32) -> Patch {
        let c = &COVERS[usize::from(self.cover)];
        Patch { trees: c.trees, grass: c.grass, of: Of::Cover(self.cover), ..BARE }
    }
}
impl Around for Wood {
    fn ray(&self, _: Vec3, _: Vec3, _: f32) -> Option<sound::place::Met> {
        None
    }
    fn ground(&self, _: f32, _: f32) -> Option<f32> {
        Some(-1.7)
    }
    fn tree(&self, at: [f32; 2], within: f32) -> Trees {
        if !self.grown {
            return Trees::Later;
        }
        let at = [at[0] + self.at[0], at[1] + self.at[1]];
        let off = |t: &([f32; 2], f32)| (t.0[0] - at[0]).hypot(t.0[1] - at[1]);
        let nearest = near(at).min_by(|a, b| off(a).total_cmp(&off(b))).filter(|t| off(t) < within);
        nearest.map_or(Trees::None, |(t, high)| Trees::Tree(Vec3::new(t[0] - self.at[0], -1.7, t[1] - self.at[1]), high))
    }
}
fn ear([east, north]: [f32; 2]) -> Listener {
    Listener { at: [f64::from(east), 1.7, -f64::from(north)], ahead: [0.0, 0.0, -1.0], top: [0.0, 1.0, 0.0], up: [0.0, 1.0, 0.0], air: EARTH }
}
/// A song heard: when it began, s, its number, its voice, where it is east, up and north of the mark (its ground's height none).
#[derive(Clone, Copy, Debug)]
struct Sung {
    t: f64,
    id: u32,
    voice: Voice,
    at: Vec3,
}
/// So many seconds in a wood (nothing made of them), the ear where `goes` has it, `does` told each beat's hearing: each bird's song as it begins.
fn songs(w: Wood, seconds: f32, goes: impl Fn(f64, &[Told]) -> [f32; 2], mut does: impl FnMut(f64, &mut Hearing)) -> Vec<Sung> {
    let (tx, mut rx) = rtrb::RingBuffer::<Order>::new(4096);
    let mut h = Hearing::new(tx, Ears::Headphones(HEADS[1]), Range::Normal, Arc::new(Clips::default()));
    h.world(&World { biome: Biome::Forest, variant: None, lives: Lives::Complex, habitability: 0.8, seed: 11 });
    let mut all: Vec<Sung> = Vec::new();
    for k in 0..(10.0 * seconds) as u32 {
        let t = 0.1 * f64::from(k);
        let at = goes(t, &h.told());
        let w = Wood { at, ..w };
        h.beat(t, &ear(at), &w, &w, &Moment { sun: w.sun, ..MORNING }, &STILL);
        does(t, &mut h);
        while rx.pop().is_ok() {}
        for s in h.told().iter().filter(|s| s.layer == Layer::Birds) {
            let Place::At(from) = s.place else { panic!("a bird is somewhere: {s:?}") };
            if all.iter().rev().take(64).all(|o| o.id != s.id) {
                all.push(Sung { t, id: s.id, voice: s.voice, at: from + Vec3::new(at[0], 1.7, at[1]) });
            }
        }
    }
    all
}
const HERE: Wood = Wood { at: [0.0; 2], cover: WOODS, grown: true, sun: 18.0 };

#[test]
fn a_bird_sings_from_a_tree_that_stands_there_and_stays_in_it() {
    let sung = songs(HERE, 240.0, |_, _| [0.0; 2], |_, _| ());
    assert!(sung.len() > 40, "{} songs in four minutes", sung.len());
    let mut places: BTreeMap<String, usize> = BTreeMap::new();
    for s in &sung {
        let (t, high) =
            near([s.at.x, s.at.z]).min_by(|a, b| (a.0[0] - s.at.x).hypot(a.0[1] - s.at.z).total_cmp(&(b.0[0] - s.at.x).hypot(b.0[1] - s.at.z))).unwrap_or(([1e9; 2], 0.0));
        assert!((t[0] - s.at.x).hypot(t[1] - s.at.z) < 0.05 && s.at.y > 0.14 * high && s.at.y < 0.98 * high, "in no tree: {s:?}, the nearest {t:?}, {high} m");
        *places.entry(format!("{:?} {:.0} {:.0}", s.voice, s.at.x, s.at.z)).or_default() += 1;
    }
    println!("{} songs from {} trees: {places:?}", sung.len(), places.len());
    // (A bird sings again and again from where it is.)
    assert!(sung.len() > 2 * places.len(), "{} songs from {} trees", sung.len(), places.len());
    // Its trees not there yet, none sings; where none ever stands, they sing over the open land.
    assert_eq!(songs(Wood { grown: false, ..HERE }, 30.0, |_, _| [0.0; 2], |_, _| ()).len(), 0);
    assert!(songs(Wood { cover: MEADOWS, ..HERE }, 120.0, |_, _| [0.0; 2], |_, _| ()).len() > 10);
}

#[test]
fn a_bird_is_answered_by_another_of_its_kind() {
    let sung = songs(HERE, 420.0, |_, _| [0.0; 2], |_, _| ());
    // (Of the songs of a kind: how many are followed by the same bird's own in 2 to 7 s, how many by another's.)
    let (mut own, mut others) = (0, 0);
    for (k, s) in sung.iter().enumerate() {
        for o in sung[k + 1..].iter().filter(|o| o.voice == s.voice && (1.5..7.0).contains(&(o.t - s.t))) {
            if o.at.distance(s.at) < 1.0 { own += 1 } else { others += 1 }
        }
    }
    println!("{} songs, {others} followed by another bird's, {own} by its own", sung.len());
    assert!(others > 2 * own && others as f32 > 0.2 * sung.len() as f32, "{others} by another, {own} by its own, of {}", sung.len());
}

#[test]
fn it_falls_silent_as_one_comes_near_and_not_as_one_stands() {
    // (Ten seconds still, then straight at the nearest that sings, at a walk, and on under it.)
    let to = std::cell::Cell::new(None::<([f32; 2], Voice)>);
    let from = std::cell::Cell::new([0.0f32; 2]);
    let was = std::cell::Cell::new(0.0f64);
    let closest = std::cell::Cell::new(f32::MAX);
    let sung = songs(
        HERE,
        90.0,
        |t, told| {
            let dt = (t - was.replace(t)) as f32;
            let at = from.get();
            if t > 10.0 && to.get().is_none() {
                let near = told.iter().filter(|s| s.layer == Layer::Birds).filter_map(|s| if let Place::At(p) = s.place { Some((p, s.voice)) } else { None });
                to.set(near.map(|(p, v)| ([p.x + at[0], p.z + at[1]], v)).next());
            }
            if let Some((b, _)) = to.get() {
                let (e, n) = (b[0] - at[0], b[1] - at[1]);
                let d = e.hypot(n);
                closest.set(closest.get().min(d));
                if d > 1.0 {
                    from.set([at[0] + e / d * 1.4 * dt, at[1] + n / d * 1.4 * dt]);
                }
            }
            from.get()
        },
        |_, _| (),
    );
    let (b, voice) = to.get().unwrap_or_else(|| panic!("none sang in ten seconds"));
    assert!(closest.get() < 2.0, "never under it: {} m", closest.get());
    let its: Vec<f64> = sung.iter().filter(|s| (s.at.x - b[0]).hypot(s.at.z - b[1]) < 0.5).map(|s| s.t).collect();
    let near: Vec<f64> = sung.iter().filter(|s| s.t > 10.0 && s.at.y > 0.0).map(|s| s.t).collect();
    println!("{voice:?} sang there at {its:?}; {} songs in all, {} since one set off", sung.len(), near.len());
    assert!(its.last().is_some_and(|t| *t < 85.0) && near.len() > 5);
}

/// The kawoosh, 12 m from the ear, as loud as the gate's.
fn blast(h: &mut Hearing) -> Ticket {
    h.play("kawoosh", Some([0.0, 1.7, -12.0]), 0.0, Gen::Wind(Wind::new(3, 5.0)), true)
}
#[test]
fn the_kawoosh_silences_the_wood_and_it_comes_back_within_minutes() {
    let mut open = None;
    let mut loud = 0.0f32;
    let sung = songs(
        HERE,
        330.0,
        |_, _| [0.0; 2],
        |t, h| {
            if t > 120.0 && t < 123.0 && open.is_none() {
                open = Some(blast(h));
            }
            if t > 123.0
                && let Some(k) = open.filter(|k| h.playing(*k))
            {
                loud = h.told().iter().filter(|s| s.layer == Layer::Gate).map(|s| s.spl).fold(loud, f32::max);
                h.stop(k);
            }
        },
    );
    let in_all = |from: f64, to: f64| sung.iter().filter(|s| (from..to).contains(&s.t)).count();
    let (before, hushed, soon, back) = (in_all(30.0, 120.0), in_all(120.2, 143.0), in_all(143.0, 188.0), in_all(240.0, 330.0));
    println!("the kawoosh {loud:.0} dB at the ear; songs: {before} in the 90 s before, {hushed} in the 23 s after, {soon} in the next 45, {back} in 90 s two minutes later");
    assert!(before > 12 && hushed == 0 && soon < before / 2 + 4 && back * 2 > before, "{before}, {hushed}, {soon}, {back}");
    assert!(sung.iter().any(|s| (143.0..215.0).contains(&s.t)), "none back within a minute and a half");
}

#[test]
fn the_night_s_insects_stop_too_and_are_back_the_first() {
    let mut open = None;
    let mut insects = Vec::new();
    songs(
        Wood { sun: -30.0, cover: MEADOWS, ..HERE },
        100.0,
        |_, _| [0.0; 2],
        |t, h| {
            if t > 40.0 && open.is_none() {
                open = Some(blast(h));
            }
            if t > 42.0
                && let Some(k) = open.filter(|k| h.playing(*k))
            {
                h.stop(k);
            }
            insects.push((t, h.told().iter().filter(|s| s.layer == Layer::Insects).map(|s| s.spl).fold(0.0, f32::max)));
        },
    );
    let loud = |from: f64, to: f64| insects.iter().filter(|i| (from..to).contains(&i.0)).map(|i| i.1).fold(0.0, f32::max);
    let (before, hushed, back) = (loud(30.0, 40.0), loud(45.0, 49.0), loud(85.0, 100.0));
    println!("insects at night: {before:.0} dB before the kawoosh, {hushed:.0} just after, {back:.0} three quarters of a minute after");
    assert!(before > 30.0 && hushed < before - 15.0 && back > before - 3.0, "{before}, {hushed}, {back}");
}

/// Answers and all, each kind sings as often as its own pace has it.
#[test]
fn they_sing_no_more_nor_less_for_answering() {
    let (mut sung, mut meant) = (0.0, 0.0);
    for seed in 11..31 {
        let w = World { biome: Biome::Forest, variant: None, lives: Lives::Complex, habitability: 0.8, seed };
        let kinds = lot_of(usize::from(WOODS), &w).singers.iter().filter(|s| s.class == Class::Bird).count();
        let (mut living, mut stream, mut due) = (Living::default(), Stream::new(seed, 3), Vec::new());
        living.world(&w);
        for k in 0..6000 {
            if k % 5 == 0 {
                living.round(&ring(&HERE), (Vec3::ZERO, 0.1 * f64::from(k)), &HERE, &mut stream);
            }
            living.calls(0.1, &mut stream, |s| if s.class == Class::Bird { 0.15 } else { 0.0 }, &mut due);
        }
        sung += due.len() as f32;
        meant += 0.15 * 600.0 * kinds as f32;
    }
    println!("{sung} songs, {meant} meant");
    assert!((sung / meant - 1.0).abs() < 0.06, "{sung} songs, {meant} meant");
}

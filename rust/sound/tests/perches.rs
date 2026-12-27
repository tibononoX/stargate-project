//! Birds in their places (docs/systems/the-animals-voices.md): in a tree that stands there, answered by another, silent as one comes near and after the kawoosh.
use std::collections::BTreeMap;
use std::sync::Arc;

use base::glam::Vec3;
use base::stream::Stream;
use rules::environment::Biome;
use rules::system::Life as Lives;
use sound::beds::{BARE, Land, Of, Patch, ring};
use sound::calls::SongKind;
use sound::clips::Clips;
use sound::covers::{COVERS, lot_of};
use sound::ears::{Ears, HEADS};
use sound::events::{Jumper, JumperNow, More};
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

/// Those who live in a wood, asked by themselves: each song from where it is, as the ear goes; those that flew off.
struct Birds {
    living: Living,
    stream: Stream,
    now: f64,
    sung: Vec<(SongKind, Vec3)>,
    flown: Vec<Vec3>,
}
impl Birds {
    fn new(seed: u32) -> Birds {
        let mut living = Living::default();
        living.world(&World { biome: Biome::Forest, variant: None, lives: Lives::Complex, habitability: 0.8, seed });
        Birds { living, stream: Stream::new(seed, 3), now: 0.0, sung: Vec::new(), flown: Vec::new() }
    }
    /// Half a second at a place of a land, each kind singing so many times a second.
    fn on(&mut self, land: &(impl Land + Around), at: [f32; 2], per_s: f32) {
        self.now += 0.5;
        let here = Vec3::new(at[0], 0.0, at[1]);
        self.flown = self.living.round(&ring(land), (here, self.now), land, &mut self.stream);
        let mut due = Vec::new();
        for _ in 0..5 {
            self.living.calls(0.1, &mut self.stream, |s| if s.class == Class::Bird { per_s } else { 0.0 }, &mut due);
        }
        self.sung = due.into_iter().map(|(s, at)| (s.kind, at)).collect();
    }
}
/// How far a place is over the ground, m.
fn over(a: Vec3, at: [f32; 2]) -> f32 {
    (a.x - at[0]).hypot(a.z - at[1])
}

#[test]
fn a_bird_flies_off_as_one_walks_up_and_not_as_one_creeps() {
    let (mut flew, mut stayed) = (0, 0);
    for seed in 11..19 {
        let mut b = Birds::new(seed);
        // Walked straight on, 0.7 m each half second: none sings from within 13 m, and those one comes by fly off.
        let mut at = [0.0; 2];
        for _ in 0..600 {
            at[0] += 0.7;
            b.on(&Wood { at, ..HERE }, at, 1.0);
            flew += b.flown.len();
            assert!(b.flown.iter().all(|f| over(*f, at) < 14.0));
            assert!(b.sung.iter().all(|(_, p)| over(*p, at) > 13.0), "{:?} from {at:?}", b.sung);
        }
        // Crept on, 0.1 m each half second: nobody minds, and they sing right over one.
        for _ in 0..1200 {
            at[0] += 0.1;
            b.on(&Wood { at, ..HERE }, at, 1.0);
            assert!(b.flown.is_empty());
            stayed += b.sung.iter().filter(|(_, p)| over(*p, at) < 13.0).count();
        }
    }
    println!("{flew} flew off in 3.4 km walked; {stayed} songs from within 13 m in 960 m crept");
    assert!(flew > 20 && stayed > 20, "{flew} flew off, {stayed} songs from near");
}

/// Strips of wood 30 m wide between others of meadow.
struct Strips(Wood);
impl Land for Strips {
    fn at(&self, east: f32, _: f32) -> Patch {
        let wood = ((self.0.at[0] + east) / 30.0).rem_euclid(2.0) < 1.0;
        Land::at(&Wood { cover: if wood { WOODS } else { MEADOWS }, ..self.0 }, 0.0, 0.0)
    }
}
impl Around for Strips {
    fn ray(&self, _: Vec3, _: Vec3, _: f32) -> Option<sound::place::Met> {
        None
    }
    fn ground(&self, east: f32, north: f32) -> Option<f32> {
        self.0.ground(east, north)
    }
    fn tree(&self, at: [f32; 2], within: f32) -> Trees {
        self.0.tree(at, within)
    }
}
/// They move after a song and fly off as one comes: none of that may lose them, where only a part of the land is theirs.
#[test]
fn a_wood_s_edge_does_not_empty_as_one_lingers_there() {
    let mut hours = [0usize; 3];
    for seed in 11..19 {
        let mut b = Birds::new(seed);
        for k in 0..21_600u32 {
            // (To and fro, 20 m of it, at a walk; a stop at each end.)
            let at = [(k as f32 * 0.05).sin().clamp(-0.8, 0.8) * 12.5, 0.0];
            b.on(&Strips(Wood { at, ..HERE }), at, 0.1);
            hours[k as usize / 7200] += b.sung.len();
        }
    }
    println!("songs in each of three hours at a wood's edge, eight worlds: {hours:?}");
    assert!(hours[2] as f32 > 0.85 * hours[0] as f32 && hours[0] > 1000, "{hours:?}");
}

/// A sound of the gate's, 12 m from the ear, some 101 dB there and so much softer, dB.
fn blast(h: &mut Hearing, less: f32) -> Ticket {
    h.play("kawoosh", Some([0.0, 1.7, -12.0]), -less, Gen::Wind(Wind::new(3, 5.0)), true)
}
fn heard(h: &Hearing, l: Layer) -> Vec<u32> {
    h.told().iter().filter(|s| s.layer == l).map(|s| s.id).collect()
}
#[test]
fn the_kawoosh_silences_the_wood_and_it_comes_back_within_minutes() {
    let (mut open, mut loud, mut was, mut cut) = (None, 0.0f32, Vec::new(), None);
    let mut from = 0.0;
    let sung = songs(
        HERE,
        360.0,
        |_, _| [0.0; 2],
        |t, h| {
            let now = heard(h, Layer::Birds);
            if let Some(k) = open.filter(|k| h.playing(*k)) {
                // (A beat after it began, what was being sung is no more.)
                cut.get_or_insert(now.len());
                loud = h.told().iter().filter(|s| s.layer == Layer::Gate).map(|s| s.spl).fold(loud, f32::max);
                if t > from + 3.0 {
                    h.stop(k);
                }
            }
            // (Just as one begins to sing.)
            if t > 120.0 && open.is_none() && now.iter().any(|id| !was.contains(id)) {
                (open, from) = (Some(blast(h, 0.0)), t);
            }
            was = now;
        },
    );
    let in_all = |a: f64, b: f64| sung.iter().filter(|s| (from + a..from + b).contains(&s.t)).count();
    let (before, hushed, soon, back) = (in_all(-90.0, 0.0), in_all(0.05, 27.0), in_all(27.0, 70.0), in_all(125.0, 215.0));
    println!("the kawoosh {loud:.0} dB at the ear; songs: {before} in the 90 s before, {hushed} in the 27 s after, {soon} in the next 43, {back} in 90 s two minutes later");
    assert_eq!((cut, hushed), (Some(0), 0));
    assert!(before > 8 && soon <= before / 2 + 3 && back * 2 > before, "{before}, {hushed}, {soon}, {back}");
    assert!(sung.iter().any(|s| (from + 27.0..from + 95.0).contains(&s.t)), "none back within a minute and a half");
}

#[test]
fn a_bird_s_song_is_cut_as_one_comes_upon_it() {
    // (As one begins to sing, the ear is 8 m from it at once; or stays where it is.)
    let lasts = |comes: bool| {
        let (from, whose, beats) = (std::cell::Cell::new([0.0f32; 2]), std::cell::Cell::new(None::<u32>), std::cell::Cell::new(0));
        let was = std::cell::RefCell::new(Vec::<u32>::new());
        songs(
            HERE,
            60.0,
            |t, told| {
                let now: Vec<_> = told.iter().filter(|s| s.layer == Layer::Birds).collect();
                if let Some(id) = whose.get() {
                    beats.set(beats.get() + i32::from(now.iter().any(|s| s.id == id)));
                } else if let Some(s) = now.iter().find(|s| t > 20.0 && s.voice != Voice::Song(SongKind::Chirps) && !was.borrow().contains(&s.id))
                    && let Place::At(p) = s.place
                {
                    whose.set(Some(s.id));
                    if comes {
                        from.set([p.x + 8.0, p.z]);
                    }
                }
                *was.borrow_mut() = now.iter().map(|s| s.id).collect();
                from.get()
            },
            |_, _| (),
        );
        beats.get()
    };
    let (left, cut) = (lasts(false), lasts(true));
    println!("a song of {left} tenths of a second left alone is of {cut} with one 8 m from it");
    assert!(left > 7 && cut <= 6, "{left} left alone, {cut} come upon");
}

/// How loud a meadow's insects are at night, the loudest from one time to another, with a sound of the gate's of 2 s at each of some times, so much softer.
fn at_night(bangs: &[(f64, f32)]) -> impl Fn(f64, f64) -> f32 {
    let (mut insects, mut open) = (Vec::new(), None);
    songs(
        Wood { sun: -30.0, cover: MEADOWS, ..HERE },
        110.0,
        |_, _| [0.0; 2],
        |t, h| {
            let bang = bangs.iter().find(|b| t >= b.0 && t < b.0 + 2.0);
            match (bang, open) {
                (Some(b), None) => open = Some(blast(h, b.1)),
                (None, Some(k)) => {
                    h.stop(k);
                    open = None;
                }
                _ => {}
            }
            insects.push((t, h.told().iter().filter(|s| s.layer == Layer::Insects).map(|s| s.spl).fold(0.0, f32::max)));
        },
    );
    move |a, b| insects.iter().filter(|i| (a..b).contains(&i.0)).map(|i| i.1).fold(0.0, f32::max)
}
#[test]
fn the_night_s_insects_stop_too_are_back_the_first_and_mind_a_lesser_bang_less() {
    let one = at_night(&[(40.0, 0.0)]);
    let (before, hushed, back) = (one(30.0, 40.0), one(45.0, 49.0), one(85.0, 100.0));
    // Some 90 dB in place of 101: they falter, no more.
    let lesser = at_night(&[(40.0, 11.0)])(43.0, 49.0);
    // The great one, then the lesser, which neither calls them back nor sends them off again.
    let two = at_night(&[(40.0, 0.0), (45.0, 11.0), (75.0, 11.0)]);
    let (still, again) = (two(48.0, 50.0), two(77.0, 80.0));
    println!("insects at night: {before:.1} dB before the kawoosh, {hushed:.1} just after, {back:.1} three quarters of a minute after; {lesser:.1} after a lesser one");
    println!("a lesser one 5 s after the great one: {still:.1}; 35 s after: {again:.1}");
    assert!(before > 30.0 && hushed < before - 15.0 && back > before - 3.0, "{before}, {hushed}, {back}");
    assert!(lesser > before - 3.0 && still < before - 15.0 && again > before - 4.0, "{lesser}, {still}, {again}");
}

/// How many songs begin in so many s, wings that beat, in a wood where a jumper comes down 12 m off (from 60 m up, in 10 s), then stands there with its engine running.
#[test]
fn a_jumper_that_comes_down_empties_the_wood_which_fills_again_beside_it() {
    for own in [false, true] {
        let mut jumper = Jumper::default();
        let wings = std::cell::RefCell::new(Vec::<(u32, f64)>::new());
        let sung = songs(
            HERE,
            420.0,
            |_, _| [0.0; 2],
            |t, h| {
                if t >= 120.0 {
                    let high = 1.0 + 6.0 * (130.0 - t).max(0.0);
                    jumper.more(More { followed: own, ..More::default() });
                    jumper.set(h, &JumperNow { up: 1.0, aboard: false, at: [12.0, high, 0.0], strain: 0.1, press: 0.0 }, 5);
                }
                for w in h.told().iter().filter(|s| s.row.name == "wings") {
                    let mut all = wings.borrow_mut();
                    if !all.iter().any(|(id, _)| *id == w.id) {
                        all.push((w.id, t));
                    }
                }
            },
        );
        let songs = |a: f64, b: f64| sung.iter().filter(|s| s.voice != Voice::None && (a..b).contains(&s.t)).count();
        let (before, hushed, back) = (songs(30.0, 120.0), songs(130.0, 150.0), songs(290.0, 380.0));
        let flew = wings.borrow().iter().filter(|w| (120.0..131.0).contains(&w.1)).count();
        println!("a jumper, own {own}: {before} songs in the 90 s before, {hushed} in 20 s once it is down, {back} in 90 s two minutes and a half later; {flew} flew off");
        assert!(hushed <= 1 && back * 2 > before && flew > 0, "own {own}: {before}, {hushed}, {back}, {flew} flew");
    }
}
#[test]
fn a_bird_one_walks_up_to_is_heard_to_fly_off() {
    let mut at: Vec<(u32, f64, Vec3, f32)> = Vec::new();
    songs(
        HERE,
        240.0,
        |t, _| [1.3 * t as f32, 0.0],
        |t, h| {
            for w in h.told().iter().filter(|s| s.row.name == "wings") {
                let Place::At(from) = w.place else { panic!("wings are somewhere: {w:?}") };
                if !at.iter().any(|(id, ..)| *id == w.id) {
                    at.push((w.id, t, from, w.spl));
                }
            }
        },
    );
    let near: Vec<_> = at.iter().filter(|(_, _, from, _)| from.x.hypot(from.z) < 14.5).collect();
    println!("{} flew off within earshot in 310 m walked, the loudest {:.0} dB", near.len(), near.iter().map(|w| w.3).fold(0.0, f32::max));
    assert!((2..40).contains(&near.len()), "{near:?}");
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

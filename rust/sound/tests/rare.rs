//! The land's rare sounds (docs/systems/the-lands-voices.md): each its own, none twice the same, one every few minutes on a cover that has it.
use std::sync::Arc;

use base::glam::Vec3;
use rules::environment::{Biome, Season};
use rules::system::Life as Lives;
use sound::RATE;
use sound::beds::{BARE, Land, Of, Patch, Water};
use sound::clips::{Clips, loudest};
use sound::covers::COVERS;
use sound::ears::{Ears, HEADS};
use sound::layers::Place;
use sound::life::Moment;
use sound::loudness::{NOMINAL, Range};
use sound::made::Gen;
use sound::mixer::Order;
use sound::own::Own;
use sound::place::{Around, EARTH, Met, Nothing, Trees};
use sound::rare::{ALL, Event, OF_COVERS, Rare, nature};
use sound::score::{Hearing, Listener, World};
use sound::wind::{BREEZE, Spot};

fn played(e: Event, seed: u32) -> Vec<f32> {
    let clips = Clips::default();
    let (mut g, mut all, mut out) = (Gen::Rare(Rare::new(e, seed)), Vec::new(), [0.0; 128]);
    while (all.len() as f32) < 60.0 * RATE {
        let on = g.fill(&mut out, &clips, RATE);
        all.extend(out);
        if !on {
            break;
        }
    }
    all
}

#[test]
fn each_is_near_the_nominal_level_ends_and_is_never_twice_the_same() {
    let mut off = Vec::new();
    for e in ALL {
        let (mut mean, mut peak, mut long, mut least, mut most) = (0.0, 0.0f32, 0.0f32, f32::MAX, f32::MIN);
        for seed in 1..17 {
            let x = played(e, seed);
            assert!(x.iter().all(|v| v.is_finite()));
            let told = Rare::new(e, seed).length();
            let s = x.len() as f32 / RATE;
            assert!(s < told + 0.05 && s > 0.8 * told - 0.05 && s < 45.0, "{e:?}: {s} s, told {told}");
            let l = loudest(&x, RATE);
            (least, most) = (least.min(l), most.max(l));
            mean += l / 16.0;
            peak += x.iter().fold(0.0f32, |a, b| a.max(b.abs())) / 16.0;
            long = long.max(s);
        }
        // (What is a tick or a crack is held by its peak: so short, it is never as loud as what lasts.)
        let over = (mean - NOMINAL).max(sound::dsp::db(peak));
        println!("{e:?}: {over:.1} dB off its level; {mean:.1} dBFS ({least:.1} to {most:.1}), peak {peak:.2}, as long as {long:.1} s");
        if over.abs() > 1.5 || most - least > 14.0 {
            off.push(format!("{e:?} {mean:.1}, {least:.1} to {most:.1}"));
        }
        assert_ne!(played(e, 3), played(e, 4));
        assert_eq!(played(e, 3), played(e, 3));
    }
    assert!(off.is_empty(), "far from {NOMINAL}: {off:?}");
}

struct All(u8);
impl Land for All {
    fn at(&self, _: f32, _: f32) -> Patch {
        let c = &COVERS[usize::from(self.0)];
        Patch { trees: c.trees, grass: c.grass, of: Of::Cover(self.0), ..BARE }
    }
}
/// What happens in so many seconds of a land all of one cover: when, what, how far off.
fn seen(cover: u8, m: &Moment, lives: Lives, seconds: f64) -> Vec<(f64, Event, f32)> {
    let all = all_of((Biome::Forest, 5 + u32::from(cover)), &All(cover), &Nothing, m, lives, seconds);
    all.into_iter().map(|(t, e, at)| (t, e, at.length())).collect()
}
/// The same of any land, on a world of a biome and a seed: when, what, where from the ear.
fn all_of((biome, seed): (Biome, u32), land: &dyn Land, around: &dyn Around, m: &Moment, lives: Lives, seconds: f64) -> Vec<(f64, Event, Vec3)> {
    let (tx, mut rx) = rtrb::RingBuffer::<Order>::new(4096);
    let mut h = Hearing::new(tx, Ears::Headphones(HEADS[1]), Range::Normal, Arc::new(Clips::default()));
    h.heard_by(&Own::game());
    h.world(&World { biome, variant: None, lives, habitability: 0.8, seed });
    let l = Listener { at: [0.0, 1.7, 0.0], ahead: [0.0, 0.0, -1.0], top: [0.0, 1.0, 0.0], up: [0.0, 1.0, 0.0], air: EARTH };
    let spot = Spot { breeze: BREEZE, high: 1.7, rough: 0.03, rise: 0.0, from: Vec3::ZERO };
    let (mut all, mut last): (Vec<(f64, Event, Vec3)>, Option<u32>) = (Vec::new(), None);
    for k in 0..(5.0 * seconds) as u32 {
        let t = 0.2 * f64::from(k);
        h.beat(t, &l, around, land, m, &spot);
        while rx.pop().is_ok() {}
        let was = last;
        for s in h.told().iter().filter(|s| ALL.into_iter().any(|e| nature(e).name == s.row.name) && was.is_none_or(|l| s.id > l)) {
            let (Some(e), Place::At(at)) = (ALL.into_iter().find(|e| nature(*e).name == s.row.name), s.place) else { panic!("{s:?}") };
            all.push((t, e, at));
            last = Some(s.id);
        }
    }
    all
}
/// A time at which most of what a cover has may happen: a frost on the cold ones, a warm day on the rest.
fn when(cover: u8) -> Moment {
    let cold = matches!(COVERS[usize::from(cover)].name, "ice" | "taiga" | "frost-broken stone" | "polar desert");
    Moment { sun: 30.0, rising: Some(true), season: cold.then_some(Season::Winter), celsius: if cold { -10.0 } else { 20.0 }, wind: 3.0 }
}

#[test]
fn one_every_few_minutes_never_two_together_on_a_cover_that_has_it() {
    for cover in 0..32u8 {
        let all = seen(cover, &when(cover), Lives::Complex, 3600.0);
        let gaps: Vec<f64> = all.windows(2).map(|w| w[1].0 - w[0].0).collect();
        let least = gaps.iter().copied().fold(f64::MAX, f64::min);
        let mut kinds: Vec<Event> = all.iter().map(|a| a.1).collect();
        kinds.sort_unstable();
        kinds.dedup();
        println!("{}: {} in an hour, {least:.0} s between two at the least, {kinds:?}", COVERS[usize::from(cover)].name, all.len());
        let much = OF_COVERS[usize::from(cover)].0;
        assert!(all.len() >= 5 && all.len() as f32 <= 30.0 * much.max(1.0), "{} in an hour on {cover}", all.len());
        assert!(least >= 59.0, "{least} s between two");
        // (Never as a clock: the longest wait is far over the shortest.)
        assert!(gaps.iter().copied().fold(0.0, f64::max) > 2.0 * least);
        for (t, e, far) in &all {
            let n = nature(*e);
            assert!(OF_COVERS[usize::from(cover)].1.iter().any(|o| o.0 == *e), "{e:?} on {cover} at {t}");
            assert!(*far > 0.9 * n.far[0] && *far < 1.05 * n.far[1], "{e:?} {far} m off");
        }
    }
}

#[test]
fn ice_cracks_in_the_cold_and_nothing_flies_up_where_nothing_lives() {
    let summer = Moment { celsius: 15.0, season: Some(Season::Summer), ..when(0) };
    assert!(seen(0, &summer, Lives::Complex, 1200.0).is_empty());
    let (woods, still) = (seen(4, &when(4), Lives::Complex, 7200.0), seen(4, &when(4), Lives::None, 7200.0));
    let wings = |all: &[(f64, Event, f32)]| all.iter().filter(|a| a.1 == Event::Wings).count();
    assert!(wings(&woods) > 3 && wings(&still) == 0 && still.len() > 10, "{} and {} wings", wings(&woods), wings(&still));
}

/// Trees a good way apart: one each 40 m; or none.
struct Grove(bool);
impl Around for Grove {
    fn ray(&self, _: Vec3, _: Vec3, _: f32) -> Option<Met> {
        None
    }
    fn ground(&self, _: f32, _: f32) -> Option<f32> {
        Some(-1.7)
    }
    fn tree(&self, at: [f32; 2], within: f32) -> Trees {
        let [x, z] = at.map(|v| 40.0 * (v / 40.0).round());
        if self.0 && (x - at[0]).hypot(z - at[1]) < within { Trees::Tree(Vec3::new(x, -1.7, z), 16.0) } else { Trees::None }
    }
}
struct Lake;
impl Land for Lake {
    fn at(&self, _: f32, _: f32) -> Patch {
        Patch { water: Water::Lake, of: Of::Cover(9), ..BARE }
    }
}
/// A tree's own happens at a tree that stands there, as far off as it does, or not at all; no stone rolls on a lake; where no Earth's kind lives no wing beats.
#[test]
fn each_happens_where_it_can() {
    let trees = |e: &Event| matches!(e, Event::Branch | Event::Cone | Event::TrunkGroan | Event::SnowSlide);
    let m = Moment { wind: 4.0, ..when(4) };
    let heard = |biome: Biome, land: &dyn Land, around: &dyn Around| all_of((biome, 9), land, around, &m, Lives::Complex, 7200.0);
    let there = heard(Biome::Forest, &All(4), &Grove(true));
    let at = there.iter().filter(|(_, e, _)| trees(e)).collect::<Vec<_>>();
    println!("{} in two hours in a grove, {} of its trees'", there.len(), at.len());
    assert!(at.len() > 5);
    for (_, e, p) in at {
        let off = |v: f32| (v / 40.0 - (v / 40.0).round()).abs() * 40.0;
        assert!(off(p.x) < 0.1 && off(p.z) < 0.1 && p.length() > 0.89 * nature(*e).far[0], "{e:?} at {p:?}");
    }
    assert!(heard(Biome::Forest, &All(4), &Grove(false)).iter().all(|(_, e, _)| !trees(e)));
    assert!(heard(Biome::Desert, &Lake, &Grove(false)).is_empty(), "a stone on a lake");
    let strange = heard(Biome::Fungal, &All(4), &Grove(true));
    assert!(strange.is_empty(), "{strange:?}");
}

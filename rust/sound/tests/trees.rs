//! The trees that stand near, each from its own crown (docs/systems/the-lands-voices.md): one can be walked up to, and a wood is as loud as it was.
use std::sync::Arc;

use base::glam::Vec3;
use rules::environment::Season;
use sound::RATE;
use sound::beds::{BARE, Land, Of, Patch};
use sound::blown::Through;
use sound::clips::Clips;
use sound::covers::COVERS;
use sound::ears::{Ears, HEADS};
use sound::layers::{Layer, Layers, Place, Told, Voice};
use sound::life::Moment;
use sound::loudness::Range;
use sound::own::Own;
use sound::place::{Around, EARTH, Met, Trees};
use sound::render::{Between, channel, level, longest_gap, worst_click};
use sound::score::{Hearing, Listener};
use sound::wind::{BREEZE, Spot};

/// Land all of one cover, a tree in each square of so many m (one alone, 14 m north of the mark: none), the ear so far north of the mark.
#[derive(Clone, Copy)]
struct Stand {
    cover: &'static str,
    every: Option<f32>,
    /// Whether it tells of its trees.
    tells: bool,
    north: f32,
}
const ALONE: [f32; 2] = [0.0, 40.0];
const HIGH: f32 = 14.0;
impl Land for Stand {
    fn at(&self, _: f32, _: f32) -> Patch {
        let k = COVERS.iter().position(|c| c.name == self.cover).unwrap_or_else(|| panic!("no cover {}", self.cover));
        Patch { trees: COVERS[k].trees, grass: COVERS[k].grass, of: Of::Cover(k as u8), ..BARE }
    }
}
impl Around for Stand {
    fn ray(&self, _: Vec3, _: Vec3, _: f32) -> Option<Met> {
        None
    }
    fn ground(&self, _: f32, _: f32) -> Option<f32> {
        Some(-1.7)
    }
    fn tree(&self, at: [f32; 2], within: f32) -> Trees {
        if !self.tells {
            return Trees::Untold;
        }
        let at = [at[0], at[1] + self.north];
        let of = |i: i32, j: i32, by: f32| {
            let h = |k: i32| ((i * 7919 + j * 104_729 + k * 31).wrapping_mul(1_103_515_245) >> 8 & 1023) as f32 / 1023.0;
            [(i as f32 + 0.1 + 0.8 * h(1)) * by, (j as f32 + 0.1 + 0.8 * h(2)) * by]
        };
        let off = |t: &[f32; 2]| (t[0] - at[0]).hypot(t[1] - at[1]);
        let nearest = match self.every {
            None => Some(ALONE),
            Some(by) => {
                let [i, j] = at.map(|v| (v / by).floor() as i32);
                (-3..=3).flat_map(|a| (-3..=3).map(move |b| (a, b))).map(|(a, b)| of(i + a, j + b, by)).min_by(|a, b| off(a).total_cmp(&off(b)))
            }
        };
        nearest.filter(|t| off(t) < within).map_or(Trees::None, |t| Trees::Tree(Vec3::new(t[0], -1.7, t[1] - self.north), HIGH))
    }
}
fn beat(h: &mut Hearing, t: f64, s: &Stand, season: Option<Season>) {
    let l = Listener { at: [0.0, 1.7, -f64::from(s.north)], ahead: [0.0, 0.0, -1.0], top: [0.0, 1.0, 0.0], up: [0.0, 1.0, 0.0], air: EARTH };
    let m = Moment { sun: 40.0, rising: Some(true), season, celsius: 15.0, wind: 3.0 };
    h.beat(t, &l, s, s, &m, &Spot { breeze: BREEZE, high: 1.7, rough: 0.1, rise: 0.0, from: Vec3::X });
}
fn between(own: &Own) -> Between {
    let mut b = Between::new(Ears::Headphones(HEADS[1]), Range::Normal, Arc::new(Clips::default()), RATE);
    b.hearing.layers = Layers::alone(Layer::Leaves);
    b.hearing.heard_by(own);
    b
}
fn trees(h: &Hearing) -> Vec<Told> {
    h.told().into_iter().filter(|t| t.row.name == "a tree").collect()
}

#[test]
fn a_tree_alone_is_walked_up_to() {
    let meadow = Stand { cover: "meadows", every: None, tells: true, north: 0.0 };
    let mut b = between(&Own::game());
    let mut all: Vec<(f32, f32, f32)> = Vec::new();
    // (From forty metres off to three from its foot, at a walk; then stood by it.)
    let pcm = b.render(34.0, |h, t| {
        let north = (1.4 * t as f32).min(37.0);
        beat(h, t, &Stand { north, ..meadow }, None);
        let near = trees(h);
        assert!(near.len() <= 1, "one tree, once");
        if let Some(n) = near.first() {
            let Place::At(at) = n.place else { panic!("somewhere: {n:?}") };
            assert!(at.x.abs() < 0.1 && (at.z - (ALONE[1] - north)).abs() < 0.8 && at.y > 5.0, "its crown, not {at:?}");
            assert_eq!(n.voice, Voice::Blown(Through::BroadLeaves));
            all.push((ALONE[1] - north, n.spl, h.bed_db[1]));
        }
    });
    let (far, near) = (all[2], all[all.len() - 1]);
    println!("m from its foot, its dB, the grass's round one: come {far:.1?}, stood by {near:.1?}");
    assert!((13.0..18.0).contains(&all[0].0), "{}", all[0].0);
    // (Come softly, and over the grass once one stands by it; what is all round is let out 6 dB under a point.)
    assert!(near.1 > far.1 + 12.0 && near.1 > near.2 - 6.0, "{near:?}");
    let x = channel(&pcm, 2, 0);
    assert!(longest_gap(&x[RATE as usize..], RATE) < 0.02 && worst_click(&x) < 40.0, "{}", worst_click(&x));
    // In winter its twigs; by the bare table no tree speaks.
    let said = |own: &Own, season| {
        let mut b = between(own);
        b.render(2.0, |h, t| beat(h, t, &Stand { north: 36.0, ..meadow }, season));
        trees(&b.hearing).first().map(|t| t.voice)
    };
    assert_eq!([said(&Own::game(), Some(Season::Winter)), said(&Own::default(), None)], [Some(Voice::Blown(Through::BareTwigs)), None]);
}

#[test]
fn a_wood_is_as_loud_as_it_was_and_its_trees_go_by() {
    let walk = |cover: &'static str, tells: bool| {
        let mut b = between(&Own::game());
        let (mut ids, mut most) = (std::collections::BTreeSet::new(), 0);
        // (The great gusts are some ten seconds each: enough of them.)
        let pcm = b.render(120.0, |h, t| {
            beat(h, t, &Stand { cover, every: Some(7.0), tells, north: 1.4 * t as f32 }, None);
            let near = trees(h);
            most = most.max(near.len());
            ids.extend(near.iter().map(|t| t.id));
        });
        let (l, r) = (channel(&pcm, 2, 0), channel(&pcm, 2, 1));
        assert!(longest_gap(&l[RATE as usize..], RATE) < 0.02 && worst_click(&l) < 40.0, "{}", worst_click(&l));
        // (How far one ear is over the other, each half second, about none: what comes from somewhere, not from all round.)
        let half = RATE as usize / 2;
        let apart = l.chunks(half).zip(r.chunks(half)).skip(4).map(|(l, r)| (level(l) - level(r)).abs()).sum::<f32>() / 236.0;
        ((level(&l) + level(&r)) / 2.0, apart, ids.len(), most)
    };
    for cover in ["woods", "taiga", "jungle"] {
        let (was, now) = (walk(cover, false), walk(cover, true));
        println!("{cover}: {:.1} dB, was {:.1}; one ear over the other by {:.2} dB, was {:.2}; {} trees went by in 168 m", now.0, was.0, now.1, was.1, now.2);
        assert!((now.0 - was.0).abs() < 2.5 && now.1 > was.1);
        assert!(now.3 == 2 && (18..90).contains(&now.2) && was.2 == 0, "{now:?}");
    }
}

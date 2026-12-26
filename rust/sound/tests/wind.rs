//! The wind as it goes by: its gusts, first where it comes from, and what it blows through on each side of the ear, at the edge of a wood too.
use std::sync::Arc;

use base::glam::Vec3;
use rules::environment::Season;
use sound::RATE;
use sound::beds::{BARE, Land, Of, Patch, ring};
use sound::blown::{ALL, Through, by_sides, speaks};
use sound::clips::Clips;
use sound::covers::COVERS;
use sound::ears::{Ears, HEADS, Layout};
use sound::layers::{Layer, Layers, Place, Voice};
use sound::life::Moment;
use sound::loudness::Range;
use sound::mixer::Order;
use sound::own::Own;
use sound::place::{EARTH, Nothing};
use sound::render::{Between, channel, level, longest_gap, worst_click};
use sound::score::{Hearing, Listener};
use sound::wind::{BREEZE, FRONTS, FRONTS_PASS, Fronts, Spot, Wind, gust, gust_at};

fn cover(name: &str) -> Of {
    Of::Cover(COVERS.iter().position(|c| c.name == name).unwrap_or_else(|| panic!("no cover {name}")) as u8)
}
/// Pines north of a line, steppe south of it; the ear so far north of it.
struct Edge(f32);
impl Land for Edge {
    fn at(&self, _: f32, north: f32) -> Patch {
        if self.0 + north > 0.0 { Patch { trees: 0.8, grass: 0.1, of: cover("taiga"), ..BARE } } else { Patch { grass: 0.9, of: cover("steppe"), ..BARE } }
    }
}
/// The ear walked north, 0.4 m each tenth of a second, from so far south of the edge.
fn walks(h: &mut Hearing, t: f64, from: f32) {
    let north = from + 4.0 * t as f32;
    // (North is ahead of the frame's own: -z on the planet's flat.)
    let l = Listener { at: [0.0, 1.7, -f64::from(north)], ahead: [0.0, 0.0, -1.0], top: [0.0, 1.0, 0.0], up: [0.0, 1.0, 0.0], air: EARTH };
    let m = Moment { sun: 40.0, rising: Some(true), season: None, celsius: 15.0, wind: 3.0 };
    h.beat(t, &l, &Nothing, &Edge(north), &m, &Spot { breeze: BREEZE, high: 1.7, rough: 0.1, rise: 0.0, from: Vec3::X });
}

#[test]
fn a_gust_comes_and_goes_and_is_one_in_the_mean() {
    let all: Vec<f32> = (0..36_000).map(|k| gust(f64::from(k) * 0.1)).collect();
    let mean = all.iter().sum::<f32>() / all.len() as f32;
    let varies = (all.iter().map(|g| (g - mean).powi(2)).sum::<f32>() / all.len() as f32).sqrt();
    let (least, most) = all.iter().fold((9.0f32, 0.0f32), |(a, b), g| (a.min(*g), b.max(*g)));
    println!("an hour of gusts: {mean:.2} in the mean, {varies:.2} about it, {least:.2} to {most:.2}");
    assert!((mean - 1.0).abs() < 0.03 && (0.12..0.3).contains(&varies) && least > 0.4 && most < 2.0);
    // (Over open ground a wind's speed goes some fifth of itself up and down; it rises quicker than it falls.)
    let steps: Vec<f32> = all.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(steps.iter().all(|s| s.abs() < 0.12), "no step in it");
}

/// It is heard where the wind comes from before it is over the ear, then on the other side, as long as the wind takes there.
#[test]
fn a_gust_goes_by_with_the_wind() {
    let w = Wind { speed: 5.0, from: Vec3::X };
    let late = |to: Vec3| {
        let of = |k: usize, by: f64| gust_at(f64::from(k as u32) * 0.1 + by, &w, None, to);
        (-80..80).min_by_key(|d| ((0..3000).map(|k| (gust(f64::from(k) * 0.1) - of(k as usize, f64::from(*d) * 0.1)).abs()).sum::<f32>() * 1e4) as u64).unwrap_or(0)
    };
    assert_eq!([late(Vec3::X * 20.0), late(Vec3::ZERO), late(-Vec3::X * 20.0)], [-40, 0, 40]);
}

#[test]
fn each_side_speaks_with_its_own_and_keeps_to_it_at_an_edge() {
    let of = |north: f32, was: [Option<Through>; 4], season| {
        let sums = by_sides(&ring(&Edge(north)), season);
        [0, 1, 2, 3].map(|s| speaks(&sums[s], was[s]))
    };
    let at = of(0.0, [None; 4], None);
    println!("on the edge: {at:?}");
    assert_eq!([at[0], at[2]], [Some(Through::Needles), Some(Through::StiffGrass)]);
    // (A step to and fro: none of them changes.)
    let mut was = at;
    for k in 0..40 {
        let now = of(if k % 2 == 0 { 1.5 } else { -1.5 }, was, None);
        assert!(k < 2 || now == was, "{was:?} {now:?}");
        was = now;
    }
    assert_eq!(of(60.0, at, None), [Some(Through::Needles); 4]);
    assert!(ALL.contains(&Through::BareTwigs) && speaks(&[0.0; 11], None).is_none());
    // (Broad leaves in winter are their twigs.)
    let woods = |_: f32| Patch { trees: 0.8, of: cover("woods"), ..BARE };
    struct All<F: Fn(f32) -> Patch>(F);
    impl<F: Fn(f32) -> Patch> Land for All<F> {
        fn at(&self, _: f32, n: f32) -> Patch {
            (self.0)(n)
        }
    }
    let r = ring(&All(woods));
    assert_eq!(speaks(&by_sides(&r, Some(Season::Winter))[1], None), Some(Through::BareTwigs));
}

/// From the steppe into the pines: each side becomes the other in its turn, nothing stops, nothing clicks; on every kind of ears.
#[test]
fn a_wood_is_walked_into_with_no_break() {
    for ears in [Ears::Headphones(HEADS[1]), Ears::Speakers(Layout::Seven1)] {
        let mut b = Between::new(ears, Range::Normal, Arc::new(Clips::default()), RATE);
        b.hearing.layers = Layers::alone(Layer::Leaves);
        b.hearing.heard_by(&Own::game());
        let mut told = Vec::new();
        let pcm = b.render(30.0, |h, t| {
            walks(h, t, -60.0);
            if let Some(v) = h.told().iter().find(|t| t.layer == Layer::Leaves).map(|t| t.voice).filter(|v| told.last() != Some(v)) {
                told.push(v);
            }
        });
        let x = channel(&pcm, ears.channels(), 0);
        let each: Vec<f32> = x.chunks(RATE as usize * 2).map(|x| level(x).round()).collect();
        let steps: Vec<f32> = x.chunks(RATE as usize * 2).map(|x| 1000.0 * x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0f32, f32::max)).collect();
        println!("{ears:?}: {told:?}, each two seconds {each:?}, its largest steps {steps:.1?}, {:.0} dB", worst_click(&x));
        assert_eq!(told, [Voice::Blown(Through::StiffGrass), Voice::Blown(Through::Needles)]);
        // (No larger a step as one becomes the other than the grass's own knocks make, now and then, before.)
        let most = |s: &[f32]| s.iter().copied().fold(0.0f32, f32::max);
        assert!(longest_gap(&x[RATE as usize..], RATE) < 0.02 && most(&steps[5..]) < 2.0 * most(&steps[..5]));
    }
}

/// Only the sides that change are begun again, and none is let go.
#[test]
fn only_what_changes_begins_again() {
    let (tx, mut rx) = rtrb::RingBuffer::<Order>::new(4096);
    let mut h = Hearing::new(tx, Ears::Headphones(HEADS[1]), Range::Normal, Arc::new(Clips::default()));
    h.heard_by(&Own::game());
    let (mut begun, mut sides, mut stops) = (0, Vec::new(), 0);
    for k in 0..300 {
        let t = f64::from(k) * 0.1;
        walks(&mut h, t, -60.0);
        while let Ok(o) = rx.pop() {
            match o {
                Order::Bed(1, ..) => begun += 1,
                Order::BedSide(1, s, _) => sides.push((s, (4.0 * t - 60.0) as i32)),
                Order::BedStop(1) => stops += 1,
                _ => {}
            }
        }
    }
    println!("begun {begun} times, its sides changed as one was so far past the edge, m: {sides:?}");
    assert_eq!((begun, stops), (1, 0));
    let mut of: Vec<usize> = sides.iter().map(|s| s.0).collect();
    of.sort_unstable();
    assert_eq!(of, [0, 1, 2, 3]);
    assert!(sides.iter().position(|s| s.0 == 0) < sides.iter().position(|s| s.0 == 2), "the north side first");
}

#[test]
fn grass_is_heard_from_round_ones_feet_and_leaves_from_over_one() {
    let height = |north: f32| {
        let (tx, _rx) = rtrb::RingBuffer::<Order>::new(4096);
        let mut h = Hearing::new(tx, Ears::Headphones(HEADS[1]), Range::Normal, Arc::new(Clips::default()));
        h.heard_by(&Own::game());
        walks(&mut h, 0.0, north);
        let sides = h.told().iter().find_map(|t| if let (Layer::Leaves, Place::Round(s, ..)) = (t.layer, t.place) { Some(s) } else { None });
        sides.unwrap_or_else(|| panic!("nothing blown")).iter().map(|(d, p)| d.y * p).sum::<f32>()
    };
    let (steppe, pines) = (height(-300.0), height(300.0));
    println!("how high it is heard from: the steppe {steppe:.2}, the pines {pines:.2}");
    assert!(steppe < -0.1 && pines > 0.4);
}

/// What is heard of the gusts is what is seen of them: the numbers are the shaders' own; a front is heard on the side it comes from first, and goes as fast as it is drawn.
#[test]
fn the_gusts_heard_are_those_seen() {
    let read = |name: &str| std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../draw/shaders").join(name)).unwrap_or_default();
    let (trees, grass, tuft) = (read("sway.wgsl"), read("grass/blade_corners.wgsl"), read("grass/tuft.wgsl"));
    for (text, has) in [
        (&trees, "fr.u_wind.xy) * 0.045"),
        (&trees, "- t * 0.16"),
        (&trees, "(0.25 + gust * (0.45 + 0.55 * fract(floor(along) * 0.6180340)))"),
        (&grass, "fract(a_form.w - fr.u_wind.w * 0.16)"),
        (&grass, "smoothstep(1.0, 0.86, front) * smoothstep(0.0, 0.86, front)"),
        (&tuft, "fr.u_wind.xy) * 0.045"),
    ] {
        assert!(text.contains(has), "the shader's gusts are others now: {has}");
    }
    let at = |t: f64| Fronts { at: 1000.0 - t * FRONTS_PASS, from: Vec3::X };
    let (every, n) = (0.05, 20_000);
    let mean = |to: Vec3| (0..n).map(|k| at(f64::from(k) * every).blows(to)).sum::<f32>() / n as f32;
    assert!((mean(Vec3::ZERO) - 0.6125).abs() < 0.01, "{}", mean(Vec3::ZERO));
    // (Seven metres up the wind it is there two seconds sooner: 3.6 m/s.)
    for t in 0..200 {
        let t = f64::from(t) * 0.1;
        let (there, here) = (at(t).blows(Vec3::X * 7.0), at(t + 7.0 * FRONTS / FRONTS_PASS).blows(Vec3::ZERO));
        assert!((there - here).abs() < 0.02, "{t}: {there} {here}");
    }
    let all: Vec<f32> = (0..n).map(|k| at(f64::from(k) * every).heard(Vec3::X * 22.0)).collect();
    let (least, most) = all.iter().fold((9.0f32, 0.0f32), |(a, b), g| (a.min(*g), b.max(*g)));
    println!("the gusts seen, heard: {least:.2} to {most:.2}, {:.2} in the mean", all.iter().sum::<f32>() / n as f32);
    assert!(least > 0.4 && most < 1.8 && most / least > 1.5 && all.windows(2).all(|w| (w[1] - w[0]).abs() < 0.1));
}

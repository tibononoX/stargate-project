//! The sea from afar (docs/systems/the-lands-voices.md): waves one after another along a shore, the open water; as loud as the plain sounds they take the place of.
use std::sync::Arc;

use base::glam::Vec3;
use rules::environment::Biome;
use rules::system::Life;
use sound::RATE;
use sound::beds::{BARE, Land, Of, Patch, Water};
use sound::clips::Clips;
use sound::covers::COVERS;
use sound::dsp::{Biquad, Kind};
use sound::ears::{Ears, HEADS};
use sound::life::Moment;
use sound::loudness::Range;
use sound::made::{Drive, Gen, Sea, Surf};
use sound::mixer::Order;
use sound::own::Own;
use sound::place::{EARTH, Nothing};
use sound::render::{band, level, longest_gap, worst_click};
use sound::score::{Hearing, Listener, World};
use sound::shore::{Open, Shore};
use sound::wind::{BREEZE, Spot};

const SWELL: f32 = 9.0;
fn played(mut g: Gen, seconds: f32) -> Vec<f32> {
    let (clips, mut all, mut out) = (Clips::default(), Vec::new(), [0.0; 128]);
    while (all.len() as f32) < seconds * RATE {
        g.fill(&mut out, &clips, RATE);
        all.extend(out);
    }
    all
}
fn shore(seed: u32, heavy: f32) -> Gen {
    Gen::Shore(Shore::new((seed, 11), heavy, SWELL, 0.0, RATE))
}
/// How loud a band is each quarter of a second, dB.
fn goes(x: &[f32], from: f32, to: f32) -> Vec<f32> {
    let (mut high, mut low) = (Biquad::new(Kind::High, from, 0.7, RATE), Biquad::new(Kind::Low, to, 0.7, RATE));
    x.chunks((0.25 * RATE) as usize).map(|c| 10.0 * (c.iter().map(|v| low.run(high.run(*v)).powi(2)).sum::<f32>() / c.len() as f32).max(1e-12).log10()).collect()
}
fn sorted(x: &[f32]) -> Vec<f32> {
    let mut y = x.to_vec();
    y.sort_by(f32::total_cmp);
    y
}
/// How alike two go when the second is told so many quarters of a second later.
fn alike(a: &[f32], b: &[f32], later: usize) -> f32 {
    let n = a.len().min(b.len()) - later;
    let (a, b) = (&a[..n], &b[later..later + n]);
    let mean = |x: &[f32]| x.iter().sum::<f32>() / n as f32;
    let (ma, mb) = (mean(a), mean(b));
    let dot = |x: &[f32], mx: f32, y: &[f32], my: f32| x.iter().zip(y).map(|(x, y)| (x - mx) * (y - my)).sum::<f32>();
    dot(a, ma, b, mb) / (dot(a, ma, a, ma) * dot(b, mb, b, mb)).sqrt()
}

#[test]
fn each_is_as_loud_as_the_plain_one_with_no_click_nor_stop() {
    let plain = [level(&played(Gen::Surf(Surf::new(7, SWELL, 0.6)), 120.0)), level(&played(Gen::Sea(Sea::new(7, SWELL, RATE)), 60.0))];
    let all = [
        ("a shore, calm", shore(7, 0.35), None),
        ("a shore", shore(7, 0.6), Some(plain[0])),
        ("a shore, heavy", shore(7, 1.0), None),
        ("open water, still", Gen::Open(Open::new(7, 1.0, SWELL, RATE)), Some(plain[1])),
        ("open water", Gen::Open(Open::new(7, 6.0, SWELL, RATE)), Some(plain[1])),
        ("open water, a gale", Gen::Open(Open::new(7, 16.0, SWELL, RATE)), None),
    ];
    let mut off = Vec::new();
    for (name, g, as_loud) in all {
        let x = played(g, 120.0);
        let l = level(&x);
        let peak = x.iter().fold(0.0f32, |a, b| a.max(b.abs()));
        println!(
            "{name}: {l:.1} dBFS, plain {as_loud:.1?}; 60-300 Hz {:.1}, 300-1500 {:.1}, 1.5-6 kHz {:.1}; worst step {:.0} dB, gap {:.2} s, peak {peak:.2}",
            band(&x, 60.0, 300.0, RATE),
            band(&x, 300.0, 1500.0, RATE),
            band(&x, 1500.0, 6000.0, RATE),
            worst_click(&x),
            longest_gap(&x, RATE)
        );
        if as_loud.is_some_and(|p| (p - l).abs() > 1.5) || peak > 1.4 || worst_click(&x) > 30.0 || longest_gap(&x, RATE) > 0.01 {
            off.push(name);
        }
    }
    assert!(off.is_empty(), "{off:?}");
}

#[test]
fn a_wave_roars_then_crashes_then_hisses_and_the_next_is_there_before_it_is_over() {
    let x = played(shore(3, 0.6), 600.0);
    let (roar, hiss) = (goes(&x, 60.0, 250.0), goes(&x, 2500.0, 6000.0));
    let later = (0..20).max_by(|a, b| alike(&roar, &hiss, *a).total_cmp(&alike(&roar, &hiss, *b))).unwrap_or(0);
    let whole = sorted(&goes(&x, 60.0, 6000.0));
    let swing = whole[whole.len() * 9 / 10] - whole[whole.len() / 10];
    println!("its hiss comes {:.2} s after its roar ({:.2} alike); from its softest tenth to its loudest, {swing:.1} dB", 0.25 * later as f32, alike(&roar, &hiss, later));
    assert!((4..=16).contains(&later) && alike(&roar, &hiss, later) > 0.4);
    assert!(swing > 4.0 && swing < 14.0, "{swing}");
}

#[test]
fn the_great_waves_come_in_sets_along_the_whole_shore_and_each_side_in_its_own_time() {
    let sides: Vec<Vec<f32>> = (1..5).map(|s| goes(&played(shore(s, 0.6), 600.0), 60.0, 6000.0)).collect();
    // (Within a wave, each side goes its own way; from set to set, all together.)
    let slow = |x: &[f32]| x.windows(36).step_by(4).map(|w| w.iter().sum::<f32>() / 36.0).collect::<Vec<_>>();
    let (mut each, mut all) = (0.0f32, 1.0f32);
    for a in 0..4 {
        for b in 0..a {
            each += alike(&sides[a], &sides[b], 0) / 6.0;
            all = all.min(alike(&slow(&sides[a]), &slow(&sides[b]), 0));
        }
    }
    let sets = sorted(&slow(&sides[0]));
    let greater = sets[sets.len() * 9 / 10] - sets[sets.len() / 10];
    println!("two sides are {each:.2} alike in the mean, wave by wave; at the least {all:.2}, set by set; a great set {greater:.1} dB over a lesser one");
    assert!(each < 0.75 && all > 0.6 && greater > 1.5, "{each} {all} {greater}");
}

/// A beach, its sea so many metres east.
struct Beach(f32);
impl Land for Beach {
    fn at(&self, east: f32, _: f32) -> Patch {
        let of = Of::Cover(COVERS.iter().position(|c| c.name == "beach").unwrap_or_else(|| panic!("no beach")) as u8);
        if east > self.0 { Patch { water: Water::Sea, over: self.0 - east, of, ..BARE } } else { Patch { of, ..BARE } }
    }
}
#[test]
fn the_game_hears_the_sea_so_and_the_bare_table_the_plain_one() {
    let heard = |h: &mut Hearing, rx: &mut rtrb::Consumer<Order>, from: f64| {
        let l = Listener { at: [0.0, 1.7, 0.0], ahead: [0.0, 0.0, -1.0], top: [0.0, 1.0, 0.0], up: [0.0, 1.0, 0.0], air: EARTH };
        let m = Moment { sun: 30.0, rising: Some(true), season: None, celsius: 15.0, wind: 3.0 };
        let (mut own, mut plain) = (0, 0);
        for k in 0..30 {
            h.beat(from + 0.1 * f64::from(k), &l, &Nothing, &Beach(200.0), &m, &Spot { breeze: BREEZE, high: 1.7, rough: 0.03, rise: 0.0, from: Vec3::ZERO });
            while let Ok(o) = rx.pop() {
                match o {
                    Order::BedOf(_, _, Gen::Shore(_) | Gen::Open(_)) => own += 1,
                    Order::BedOf(_, _, Gen::Surf(_) | Gen::Sea(_)) => plain += 1,
                    _ => {}
                }
            }
        }
        (own, plain)
    };
    let (tx, mut rx) = rtrb::RingBuffer::<Order>::new(4096);
    let mut h = Hearing::new(tx, Ears::Headphones(HEADS[1]), Range::Normal, Arc::new(Clips::default()));
    h.world(&World { biome: Biome::Forest, variant: None, lives: Life::None, habitability: 0.8, seed: 5 });
    let bare = heard(&mut h, &mut rx, 0.0);
    h.heard_by(&Own::game());
    let game = heard(&mut h, &mut rx, 10.0);
    println!("of its own voice, plain: the bare table {bare:?}, then the game {game:?}");
    assert!(bare.0 == 0 && bare.1 >= 4 && game.0 >= 4 && game.1 == 0);
}
/// What of the sea is heard so far from it in a wind of so much, dB: the open water, the shore afar, the waves near.
fn sea_at(away: f32, wind: f32) -> [f32; 3] {
    let (tx, mut rx) = rtrb::RingBuffer::<Order>::new(4096);
    let mut h = Hearing::new(tx, Ears::Headphones(HEADS[1]), Range::Normal, Arc::new(Clips::default()));
    h.heard_by(&Own::game());
    h.world(&World { biome: Biome::Forest, variant: None, lives: Life::None, habitability: 0.8, seed: 5 });
    let l = Listener { at: [0.0, 1.7, 0.0], ahead: [0.0, 0.0, -1.0], top: [0.0, 1.0, 0.0], up: [0.0, 1.0, 0.0], air: EARTH };
    let m = Moment { sun: 30.0, rising: Some(true), season: None, celsius: 15.0, wind };
    for k in 0..60 {
        h.beat(0.1 * f64::from(k), &l, &Nothing, &Beach(away), &m, &Spot { breeze: wind, high: 1.7, rough: 0.03, rise: 0.0, from: Vec3::ZERO });
        while rx.pop().is_ok() {}
    }
    ["sea", "surf", "wash"].map(|name| 10.0 * h.told().iter().filter(|t| t.row.name == name).map(|t| 10.0f32.powf(0.1 * t.spl)).sum::<f32>().max(1.0).log10())
}
#[test]
fn on_a_beach_one_hears_the_waves_that_break_and_the_open_water_as_the_wind_rises() {
    let all: Vec<_> = [(8.0, 4.0), (60.0, 4.0), (300.0, 4.0), (8.0, 16.0)].into_iter().map(|(away, wind)| (away, wind, sea_at(away, wind))).collect();
    for (away, wind, [sea, surf, wash]) in &all {
        println!("{away} m from the sea, a wind of {wind} m/s: open water {sea:.0} dB, the shore afar {surf:.0}, the waves near {wash:.0}");
    }
    let of = |k: usize| all[k].2;
    assert!(of(0)[2] > of(0)[0] + 6.0 && of(0)[2] > of(0)[1], "the waves at one's feet");
    assert!(of(2)[1] > of(2)[0] + 6.0 && of(2)[1] > 45.0, "a shore from afar");
    assert!(of(3)[0] > of(0)[0] + 8.0, "the open water in a gale");
}
/// The more wind, the more crests break: rougher and rougher, up to a gale.
#[test]
fn the_open_water_breaks_the_more_the_more_it_blows() {
    // (Which crests come is chance: three stretches of sea.)
    let of = |wind, seed| band(&played(Gen::Open(Open::new(seed, wind, SWELL, RATE)), 90.0), 500.0, 2500.0, RATE);
    let all = [4.0, 8.0, 12.0, 20.0].map(|wind| [7, 8, 9].map(|seed| of(wind, seed)).iter().sum::<f32>() / 3.0);
    println!("its crests in a wind of 4, 8, 12, 20 m/s: {all:.1?} dBFS");
    assert!(all.windows(2).all(|w| w[1] > w[0] + 1.0), "{all:?}");
}
/// A side turned away from the shore is not played meanwhile; turned back, its waves are where those of the other sides are.
#[test]
fn a_side_that_was_turned_away_keeps_step_with_the_others() {
    let (clips, mut out) = (Clips::default(), [0.0; 128]);
    let (mut played, mut turned) = (shore(3, 0.6), shore(3, 0.6));
    let mut of = [Vec::new(), Vec::new()];
    for k in 0..(150.0 * RATE / 128.0) as usize {
        let t = k as f32 * 128.0 / RATE;
        for (which, g) in [&mut played, &mut turned].into_iter().enumerate() {
            g.drive(Drive { a: 0.6, b: t.floor() + 1.0, ..Drive::default() });
            if which == 0 || !(20.0..33.7).contains(&t) {
                g.fill(&mut out, &clips, RATE);
                if t > 40.0 {
                    of[which].extend(out);
                }
            }
        }
    }
    let alike = alike(&goes(&of[0], 60.0, 6000.0), &goes(&of[1], 60.0, 6000.0), 0);
    println!("turned away for 13.7 s, then as the one that was not: {alike:.2} alike");
    assert!(alike > 0.8, "{alike}");
}

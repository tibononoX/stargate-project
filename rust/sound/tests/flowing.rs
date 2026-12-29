//! Water's voices (`flowing.rs`, along its `banks.rs`), held to what it is made from: bubbles that ring no longer than their size does, a brook that is followed
//! along its bank by ear, a great river nearly silent, waves that run along a beach; all of it in the game.
use std::sync::Arc;

use base::glam::Vec3;
use rules::environment::Biome;
use rules::system::Life;
use sound::RATE;
use sound::banks::{Near, near, reach, shore, waves};
use sound::beds::{BARE, Land, Of, Patch, Ring, Run, Water, ring, within};
use sound::clips::Clips;
use sound::covers::COVERS;
use sound::ears::{Ears, HEADS};
use sound::flowing::{ALL, Flowing, Voice, bubble, nature};
use sound::foley::Ground;
use sound::layers::{Layer, Place};
use sound::life::Moment;
use sound::loudness::Range;
use sound::made::{Gen, River, Surf};
use sound::mixer::Order;
use sound::own::{Own, WATER};
use sound::place::{EARTH, Nothing};
use sound::rapids::{BROOK, CARRIES, WHITES};
use sound::render::{band, level, longest_gap, worst_click};
use sound::score::{Hearing, Listener, World};
use sound::wind::{BREEZE, Spot};

fn played(mut g: Gen, seconds: f32) -> Vec<f32> {
    let clips = Clips::default();
    let mut all = Vec::new();
    let mut out = [0.0; 128];
    while (all.len() as f32) < seconds * RATE {
        g.fill(&mut out, &clips, RATE);
        all.extend(out);
    }
    all
}
fn voice(v: Voice, much: f32, seconds: f32) -> Vec<f32> {
    let of = (v, nature(v));
    played(
        Gen::Flowing(match v {
            Voice::Brook => Flowing::new(of, 7, much, 0.0, RATE),
            Voice::Lap => Flowing::new(of, 7, much, 1.5, RATE),
            _ => Flowing::beach(of, (7, 11), much, 9.0, 0.0, RATE),
        }),
        seconds,
    )
}
/// Some land about its ear, by where on it that is.
struct Lies<F: Fn(f32, f32) -> Patch>(F, [f32; 2]);
impl<F: Fn(f32, f32) -> Patch> Land for Lies<F> {
    fn at(&self, east: f32, north: f32) -> Patch {
        within((self.0)(self.1[0] + east, self.1[1] + north), east.hypot(north))
    }
}
fn number(name: &str) -> Of {
    Of::Cover(COVERS.iter().position(|c| c.name == name).unwrap_or_else(|| panic!("no cover {name}")) as u8)
}
/// A brook 4 m wide, its middle so far north at each east.
fn brook(carries: f32, half: f32, north: impl Fn(f32) -> f32) -> impl Fn(f32, f32) -> Patch {
    move |e, n| {
        // (Its nearest place, looked for along it.)
        let off = (-400..=400).map(|k| (k as f32 * 0.5, north(e + k as f32 * 0.5) - n)).map(|(x, y)| x.hypot(y)).fold(f32::INFINITY, f32::min);
        Patch { water: Water::River(carries), away: (off - half).max(0.0), of: number("meadows"), ..BARE }
    }
}

#[test]
fn each_is_near_todays_level_and_has_no_click_nor_stop() {
    let was = [played(Gen::River(River::new(7, 0.2, RATE)), 12.0), played(Gen::Surf(Surf::new(7, 9.0, 0.6)), 45.0)];
    let today = [level(&was[0]), level(&was[1])];
    println!("today's river {:.1} dBFS, surf {:.1}, its peak {:.2}", today[0], today[1], was[1].iter().fold(0.0f32, |a, b| a.max(b.abs())));
    let mut off = Vec::new();
    for v in ALL {
        for much in [0.15f32, 0.6] {
            let x = voice(v, much, 45.0);
            let l = level(&x);
            println!(
                "{v:?} at {much}: {l:.1} dBFS; 60-500 Hz {:.1}, 500-2000 {:.1}, 2-10 kHz {:.1}; worst step {:.0} dB, longest gap {:.2} s, peak {:.2}",
                band(&x, 60.0, 500.0, RATE),
                band(&x, 500.0, 2000.0, RATE),
                band(&x, 2000.0, 10_000.0, RATE),
                worst_click(&x),
                longest_gap(&x, RATE),
                x.iter().fold(0.0f32, |a, b| a.max(b.abs()))
            );
            assert!(x.iter().all(|v| v.is_finite() && v.abs() < 4.0), "{v:?}");
            // (Between two small waves a still bank is silent.)
            assert!(longest_gap(&x, RATE) < if v == Voice::Lap { 4.0 } else { 0.5 }, "{v:?} stops");
            if much == 0.6 {
                let of = if matches!(v, Voice::Brook | Voice::Lap) { today[0] } else { today[1] };
                off.push((v, l - of));
            }
        }
    }
    assert!(off.iter().all(|o| o.1.abs() < 1.5), "dB over today's: {off:.1?}");
}

#[test]
fn a_bubble_rings_as_long_as_its_size_does_and_no_longer() {
    // (Minnaert's pitch; a millimetre's is gone, 60 dB down, within some 20 ms; a great one tears and dies the sooner.)
    let (hz, dies) = bubble(0.001);
    assert!((hz - 3260.0).abs() < 1.0 && 6.9 / dies < 0.02, "{hz} Hz, {dies} a second");
    let (hz, dies) = bubble(0.01);
    assert!((hz - 326.0).abs() < 1.0 && 6.9 / dies < 0.2, "{hz} Hz, {dies} a second");
}

/// All a place tells, the ear standing at `at`.
fn hears(h: &mut Hearing, now: f64, at: [f32; 2], land: &dyn Land, breeze: f32) {
    let l = Listener { at: [f64::from(at[0]), 1.7, -f64::from(at[1])], ahead: [0.0, 0.0, -1.0], top: [0.0, 1.0, 0.0], up: [0.0, 1.0, 0.0], air: EARTH };
    let m = Moment { sun: 40.0, rising: Some(true), season: None, celsius: 15.0, wind: 3.0 };
    h.beat(now, &l, &Nothing, land, &m, &Spot { breeze, high: 1.7, rough: 0.03, rise: 0.0, from: Vec3::Z });
}
fn hearing(own: Own) -> (Hearing, rtrb::Consumer<Order>) {
    let (tx, rx) = rtrb::RingBuffer::<Order>::new(4096);
    let mut h = Hearing::new(tx, Ears::Headphones(HEADS[1]), Range::Normal, Arc::new(Clips::default()));
    h.heard_by(&own);
    h.world(&World { biome: Biome::Plains, variant: None, lives: Life::None, habitability: 0.0, seed: 11 });
    (h, rx)
}

#[test]
fn a_brook_is_followed_by_ear_along_its_bank() {
    // (A brook winding east; the ear walks beside it, some way south, for a hundred metres.)
    let runs = |e: f32| 9.0 * (e / 22.0).sin();
    let (mut h, mut rx) = hearing(Own::game());
    let (mut worst, mut mean, mut n) = (0.0f32, 0.0, 0);
    for k in 0..700 {
        let now = f64::from(k) * 0.1;
        let e = 1.4 * now as f32;
        let at = [e, runs(e) - 9.0];
        hears(&mut h, now, at, &Lies(brook(0.15, 2.0, runs), at), BREEZE);
        while rx.pop().is_ok() {}
        if k < 30 {
            continue;
        }
        let places: Vec<Vec3> = h.told().iter().filter(|t| t.row.name == "bank").filter_map(|t| if let Place::At(p) = t.place { Some(p) } else { None }).collect();
        assert_eq!(places.len(), 3, "at {now:.1} s");
        for p in &places {
            // (How far each is from the brook's own bed.)
            let (x, z) = (at[0] + p.x, at[1] + p.z);
            let off = brook(0.15, 2.0, runs)(x, z).away;
            (worst, mean, n) = (worst.max(off), mean + off, n + 1);
        }
        let nearest = places.iter().map(|p| p.with_y(0.0).length()).fold(f32::INFINITY, f32::min);
        let own = brook(0.15, 2.0, runs)(at[0], at[1]).away;
        assert!((nearest - own).abs() < 2.5, "at {now:.1} s the nearest is {nearest:.1} m off, the brook {own:.1}");
    }
    println!("off the brook's edge: {:.1} m as a rule, {worst:.1} at the worst", mean / n as f32);
    assert!(mean / (n as f32) < 1.5 && worst < 7.0, "{:.1}, {worst:.1}", mean / n as f32);
}

#[test]
fn standing_in_a_stream_it_runs_past_on_both_sides() {
    let r = ring(&Lies(brook(0.15, 2.0, |_| 0.0), [0.0, 0.3]));
    let (b, carries) = reach(&r).unwrap_or_else(|| panic!("no reach"));
    assert!((carries - 0.15).abs() < 1e-3 && b.far == 0.0);
    let [Some(_), Some(up), Some(down), None] = b.at else { panic!("{b:?}") };
    assert!(up.z.abs() < 2.5 && down.z.abs() < 2.5 && up.x * down.x < 0.0 && up.x.abs() > 5.0, "{up:?}, {down:?}");
}

fn told(near: &Near) -> f32 {
    10.0 * near.wants.iter().flatten().map(|w| 10f32.powf(0.1 * (w.db - 20.0 * w.at.length().max(1.0).log10()))).sum::<f32>().max(1e-20).log10()
}
#[test]
fn a_great_river_is_nearly_silent_and_a_stream_louder_than_a_brook() {
    let at = |carries, half| {
        let r: Ring = ring(&Lies(brook(carries, half, |_| 12.0 + half), [0.0, 0.0]));
        told(&near(&r, BREEZE, Vec3::Z))
    };
    let [trickle, brook, stream, great] = [at(0.02, 1.0), at(0.15, 2.0), at(0.45, 8.0), at(0.9, 60.0)];
    println!("12 m off: a trickle {trickle:.1}, a brook {brook:.1}, a stream {stream:.1}, a great river {great:.1} dB");
    assert!(stream > brook + 3.0 && brook >= trickle && great < brook - 6.0);
}

/// A still reach, a brook over its stones, a torrent, a rapid of a great river, a fall; the great river gliding by.
const STILL: Run = Run { froude: 0.2, fall: 0.0005 };
const STONES: Run = Run { froude: 0.7, fall: 0.012 };
const TORRENT: Run = Run { froude: 1.0, fall: 0.06 };
const FALLS: Run = Run { froude: 1.0, fall: 0.6 };
#[test]
fn a_river_is_heard_by_how_it_runs() {
    let at = |carries, half, run: Run| {
        let lies = brook(carries, half, |_| 12.0 + half);
        let r: Ring = ring(&Lies(move |e, n| Patch { run: Some(run), ..lies(e, n) }, [0.0, 0.0]));
        told(&near(&r, BREEZE, Vec3::Z))
    };
    let [still, stones, torrent, falls] = [STILL, STONES, TORRENT, FALLS].map(|run| at(0.25, 2.5, run));
    let [glides, rapid] = [Run { froude: 0.16, fall: 0.0002 }, Run { froude: 0.85, fall: 0.01 }].map(|run| at(0.95, 60.0, run));
    println!("12 m off: still {still:.1}, over stones {stones:.1}, a torrent {torrent:.1}, a fall {falls:.1}; a great river gliding {glides:.1}, in a rapid {rapid:.1} dB");
    assert!(still < stones - 8.0 && torrent > stones + 3.0 && falls > torrent + 3.0);
    assert!(glides < stones && rapid > glides + 12.0);
    assert!((STONES.white() - BROOK).abs() < 0.15 && STILL.white() < 0.05 && FALLS.white() > 0.9, "{}", STONES.white());
}

/// As loud by itself however white (its level is its place's), no click, never stopping; lower the whiter.
#[test]
fn a_fall_thunders_where_a_brook_babbles() {
    let of = |white: f32, much: f32| played(Gen::Flowing(Flowing::new((Voice::Brook, nature(Voice::Brook)), 7, much, 0.0, RATE).white(white)), 20.0);
    // (How uneven it is: its loudness each twentieth of a second, about its mean, dB.)
    let uneven = |x: &[f32]| {
        let l: Vec<f32> = x.chunks((0.05 * RATE) as usize).skip(4).map(level).collect();
        let mean = l.iter().sum::<f32>() / l.len() as f32;
        (l.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / l.len() as f32).sqrt()
    };
    let mut off = Vec::new();
    for much in CARRIES {
        let own = level(&of(BROOK, much));
        for white in WHITES {
            let x = of(white, much);
            let bands = [60.0, 250.0, 1000.0, 4000.0].map(|lo| band(&x, lo, 4.0 * lo, RATE) - level(&x));
            println!("{white} white, carrying {much}: {:+.1} dB; its bands {bands:.1?}; uneven by {:.1} dB, worst step {:.0} dB", level(&x) - own, uneven(&x), worst_click(&x));
            assert!(x.iter().all(|v| v.is_finite()) && longest_gap(&x, RATE) < 0.5 && worst_click(&x) < 40.0);
            off.push(level(&x) - own);
        }
    }
    for much in CARRIES {
        let [brook, falls] = [BROOK, 1.0].map(|w| of(w, much));
        // (Two real ones are as uneven as each other, the rapid a little more.)
        assert!((0.6..1.6).contains(&(uneven(&falls) / uneven(&brook))), "{:.2}, {:.2}", uneven(&falls), uneven(&brook));
        assert!(band(&falls, 60.0, 300.0, RATE) - level(&falls) > band(&brook, 60.0, 300.0, RATE) - level(&brook) + 1.5, "{much}");
    }
    assert!(off.iter().all(|o| o.abs() < 1.5), "{off:.1?}");
}

/// Beside a still reach with a rapid sixty metres down it: the rapid is what one hears, from its side.
#[test]
fn a_rapid_is_heard_from_down_the_river() {
    let runs = |rapid: bool| {
        let (mut h, mut rx) = hearing(Own::game());
        let lies = brook(0.45, 4.0, |_| 10.0);
        let land = Lies(move |e, n| Patch { run: Some(if rapid && (45.0..90.0).contains(&e) { TORRENT } else { STILL }), ..lies(e, n) }, [0.0, 0.0]);
        for k in 0..60 {
            hears(&mut h, f64::from(k) * 0.1, [0.0, 0.0], &land, BREEZE);
            while rx.pop().is_ok() {}
        }
        h.told().iter().filter(|t| t.layer == Layer::Water).map(|t| t.spl).fold(-200.0f32, f32::max)
    };
    let (still, rapid) = (runs(false), runs(true));
    println!("the river {still:.1} dB, with a rapid down it {rapid:.1}");
    assert!(rapid > still + 6.0);
}

#[test]
fn a_lake_laps_as_the_wind_blows_and_a_marsh_s_pools_do_not() {
    let shore_of = |cover: &'static str| move |e: f32, _: f32| Patch { water: if e > 20.0 { Water::Lake } else { Water::Dry }, over: 0.05 * (20.0 - e), of: number(cover), ..BARE };
    let laps = |cover, wind| {
        let n = near(&ring(&Lies(shore_of(cover), [6.0, 0.0])), wind, Vec3::X);
        n.wants.into_iter().flatten().filter(|w| w.voice == Voice::Lap).collect::<Vec<_>>()
    };
    let (light, fresh) = (laps("meadows", 2.0), laps("meadows", 9.0));
    assert!(light.len() == 2 && fresh.len() == 2 && fresh[0].db > light[0].db + 10.0, "{light:?} {fresh:?}");
    assert!((fresh[0].at.x - 14.0).abs() < 0.5 && fresh[0].at.z.abs() < 2.0, "{:?}", fresh[0].at);
    assert!(laps("meadows", 0.0).is_empty() && laps("marsh", 9.0).is_empty());
    // (A fresh breeze over a kilometre: a hand's breadth.)
    assert!((0.08..0.13).contains(&waves(7.0, 1000.0)), "{}", waves(7.0, 1000.0));
}

#[test]
fn a_beach_is_heard_by_what_it_is_of_and_its_waves_run_along_it() {
    let beach = |g: Ground| {
        move |e: f32, _: f32| Patch {
            water: if e > 40.0 { Water::Sea } else { Water::Dry },
            over: 0.04 * (40.0 - e),
            ground: Some(if e > 40.0 { Ground::Water } else { g }),
            ..BARE
        }
    };
    for (g, v) in [(Ground::Sand, Voice::Sand), (Ground::Gravel, Voice::Shingle), (Ground::Rock, Voice::Rocks), (Ground::Grass, Voice::Sand)] {
        let r = ring(&Lies(beach(g), [22.0, 0.0]));
        let wants: Vec<_> = near(&r, BREEZE, Vec3::X).wants.into_iter().flatten().collect();
        assert!(wants.len() == 4 && wants.iter().all(|w| w.voice == v), "{g:?}: {wants:?}");
        assert!(wants.iter().all(|w| (w.at.x - 18.0).abs() < 1.0), "{wants:?}");
        let mut order: Vec<_> = wants.iter().map(|w| (w.at.z, w.after)).collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        let steps: Vec<f32> = order.windows(2).map(|w| w[1].1 - w[0].1).collect();
        assert!(steps.iter().all(|s| s.abs() > 0.2 && s.signum() == steps[0].signum()), "{order:?}");
        assert_eq!(shore(&r, true, 4).unwrap_or_else(|| panic!("no shore")).2, g);
    }
}

#[test]
fn shingle_rattles_as_the_wave_draws_back_and_sand_does_not() {
    // (How a wave goes on the whole, from many: the loudness of what lies over 1.5 kHz, a tenth of a second at a time, each wave laid on its own loudest.)
    let goes = |v| {
        let x = voice(v, 0.6, 270.0);
        let mut high = sound::dsp::Biquad::new(sound::dsp::Kind::High, 1500.0, 0.7, RATE);
        let mut low = sound::dsp::Biquad::new(sound::dsp::Kind::Low, 500.0, 0.7, RATE);
        let power = |y: &[f32]| y.iter().map(|v| v * v).sum::<f32>() / y.len() as f32;
        let (hi, lo): (Vec<f32>, Vec<f32>) =
            x.chunks(4800).map(|c| (power(&c.iter().map(|s| high.run(*s)).collect::<Vec<_>>()), power(&c.iter().map(|s| low.run(*s)).collect::<Vec<_>>()))).unzip();
        let mut sum = [0.0f32; 60];
        for w in 0..28 {
            let from = w * 90;
            let breaks = (from..from + 60).max_by(|a, b| lo[*a].total_cmp(&lo[*b])).unwrap_or_else(|| panic!("no wave"));
            for (s, h) in sum.iter_mut().zip(&hi[breaks..(breaks + 60).min(hi.len())]) {
                *s += h;
            }
        }
        let mean = |a: usize, b: usize| 10.0 * (sum[a..b].iter().sum::<f32>() / (b - a) as f32).log10();
        // (As it runs up; as it draws back.)
        (mean(5, 15), mean(28, 42))
    };
    let (sand, shingle) = (goes(Voice::Sand), goes(Voice::Shingle));
    println!("up the beach, then back, over 1.5 kHz: sand {:.1}, {:.1}; shingle {:.1}, {:.1} dB", sand.0, sand.1, shingle.0, shingle.1);
    assert!(shingle.1 > shingle.0 && sand.1 < sand.0 - 2.0, "{sand:?} {shingle:?}");
}

#[test]
fn the_bare_table_has_no_voice_and_the_game_has_them_all() {
    let land = |e: f32, n: f32| {
        if e > 30.0 { Patch { water: Water::Sea, over: 30.0 - e, of: number("beach"), ..BARE } } else { Patch { trees: 0.5, grass: 0.4, ..brook(0.2, 2.0, |_| 10.0)(e, n) } }
    };
    let made = |own| {
        let (mut h, mut rx) = hearing(own);
        let mut all = Vec::new();
        for k in 0..60 {
            hears(&mut h, f64::from(k) * 0.1, [0.0, 0.0], &Lies(land, [0.0, 0.0]), BREEZE);
            while let Ok(o) = rx.pop() {
                match o {
                    Order::Start(_, g, _) => all.push(g),
                    Order::BedOf(_, _, g) => all.push(g),
                    _ => {}
                }
            }
        }
        assert!(h.told().iter().any(|t| t.layer == Layer::Water));
        all.into_iter().filter(|g| matches!(g, Gen::Flowing(_) | Gen::Blown(_))).count()
    };
    assert_eq!(made(Own::default()), 0);
    assert!(made(Own::game()) >= 7 + 8);
}

#[test]
fn what_is_proposed_goes_away_as_it_came() {
    let land = brook(0.15, 2.0, |_| 10.0);
    let (mut h, mut rx) = hearing(Own::game());
    let banks = |h: &Hearing| h.told().iter().filter(|t| t.row.name == "bank").count();
    for k in 0..60 {
        h.heard_by(&if (20..40).contains(&k) { Own::default() } else { Own::game() });
        hears(&mut h, f64::from(k) * 0.1, [0.0, 0.0], &Lies(&land, [0.0, 0.0]), BREEZE);
        while rx.pop().is_ok() {}
        if k == 19 || k == 59 {
            assert_eq!(banks(&h), 3);
        }
        if k == 39 {
            assert_eq!(banks(&h), 0);
        }
    }
}

/// One water with a voice of its own, the others go today's way, as loud as they were.
#[test]
fn one_water_proposed_leaves_the_others_as_they_are() {
    let land = |e: f32, n: f32| if e > 30.0 { Patch { water: Water::Sea, over: 30.0 - e, of: number("beach"), ..BARE } } else { brook(0.2, 2.0, |_| 10.0)(e, n) };
    let heard = |own: Own| {
        let (mut h, mut rx) = hearing(own);
        for k in 0..60 {
            hears(&mut h, f64::from(k) * 0.1, [0.0, 0.0], &Lies(land, [0.0, 0.0]), BREEZE);
            while rx.pop().is_ok() {}
        }
        let told = h.told();
        let wide = |name: &str| told.iter().find(|t| t.row.name == name).map_or(0.0, |t| t.spl);
        let many = |name: &str| told.iter().filter(|t| t.row.name == name).count();
        ((wide("river"), wide("surf")), (many("bank"), many("wash")))
    };
    let mut brook_alone = Own::default();
    assert!(brook_alone.lay(WATER, "running water", &[]).is_empty());
    let (today, one, all) = (heard(Own::default()), heard(brook_alone), heard(Own::whole(WATER)));
    println!("river and surf, dB; places of a bank and of a beach: today {today:?}, a brook alone {one:?}, all {all:?}");
    assert_eq!((today.1, one.1), ((0, 0), (3, 0)));
    assert!(all.1.0 == 3 && all.1.1 >= 3);
    assert!((one.0.1 - today.0.1).abs() < 0.01 && all.0.1 < today.0.1 - 5.0, "the surf's own level");
    assert!(one.0.0 < today.0.0 - 5.0, "the river's wide sound is left to its bank");
}

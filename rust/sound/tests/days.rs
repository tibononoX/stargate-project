//! The day's insects (docs/systems/the-animals-voices.md): cicadas in the trees, grasshoppers in the grass, each in its own place; the crowds of their kinds afar.
use std::sync::Arc;

use base::glam::Vec3;
use base::stream::Stream;
use rules::environment::Biome;
use rules::system::Life;
use sound::RATE;
use sound::beds::{BARE, Land, Of, Patch, within};
use sound::calls::{Chorus, ChorusKind, call_of};
use sound::clips::Clips;
use sound::covers::{COVERS, lot_of};
use sound::ears::{Ears, Layout};
use sound::flock::Flock;
use sound::layers::{Place, Voice as Named};
use sound::life::{self, Moment, Warmth, pace};
use sound::loudness::Range;
use sound::made::{Drive, Drone, DroneKind, Gen};
use sound::mixer::Order;
use sound::nights::{Caller, Voice, nature};
use sound::own::{NIGHT, Own};
use sound::place::{Around, EARTH, Met, Trees};
use sound::render::{level, longest_gap, worst_click};
use sound::score::{Hearing, Listener, World};
use sound::strange::Strange;
use sound::swarm::Swarm;
use sound::wind::Spot;
use sound::wings::{FEW, Wings};

fn played(mut g: Gen, seconds: f32) -> Vec<f32> {
    let (clips, mut all, mut out) = (Clips::default(), Vec::new(), [0.0; 128]);
    while (all.len() as f32) < seconds * RATE {
        g.fill(&mut out, &clips, RATE);
        all.extend(out);
    }
    all
}
/// All four sides of a crowd together.
fn round(made: impl Fn(u32) -> Gen, seconds: f32) -> Vec<f32> {
    let sides: Vec<_> = (0..4).map(|k| played(made(k * 7919 + 5), seconds)).collect();
    (0..sides[0].len()).map(|i| sides.iter().map(|s| s[i]).sum::<f32>() * 0.5).collect()
}
/// How loud it is each fifth of a second, dB.
fn goes(x: &[f32]) -> Vec<f32> {
    x.chunks((0.2 * RATE) as usize).map(|c| 10.0 * (c.iter().map(|v| v * v).sum::<f32>() / c.len() as f32).max(1e-9).log10()).collect()
}
/// How much it keeps a beat: how alike it goes to itself some time later, at the most, once it has gone unlike.
fn beats(x: &[f32]) -> f32 {
    let g = goes(x);
    let mean = g.iter().sum::<f32>() / g.len() as f32;
    let dot = |later: usize| g.iter().zip(&g[later..]).map(|(a, b)| (a - mean) * (b - mean)).sum::<f32>() / (g.len() - later) as f32;
    let unlike = (1..100).find(|k| dot(*k) < 0.2 * dot(0)).unwrap_or(100);
    (unlike..100).map(dot).fold(0.0, f32::max) / dot(0)
}
const KINDS: [ChorusKind; 4] = [ChorusKind::Crickets, ChorusKind::Katydids, ChorusKind::Cicadas, ChorusKind::Grasshoppers];

#[test]
fn a_crowd_is_as_loud_as_the_plain_chorus_never_stops_and_keeps_no_beat() {
    let mut off = Vec::new();
    for kind in KINDS {
        let (mut plain, mut own, mut on_beat) = (0.0, 0.0, [0.0f32; 2]);
        for seed in 1..9 {
            let call = call_of(kind, &mut Stream::new(seed, 1));
            let was = round(|k| Gen::Chorus(Chorus::new(call, 2, k ^ seed, RATE)), 90.0);
            let x = round(|k| Gen::Swarm(Swarm::new(kind, call, k ^ seed, RATE)), 90.0);
            plain += 10f32.powf(0.1 * level(&was)) / 8.0;
            own += 10f32.powf(0.1 * level(&x)) / 8.0;
            on_beat = [on_beat[0] + beats(&was) / 8.0, on_beat[1] + beats(&x) / 8.0];
            assert!(
                x.iter().all(|v| v.is_finite() && v.abs() < 3.0) && longest_gap(&x, RATE) < 0.05 && worst_click(&x) < 40.0,
                "{kind:?} {seed}: {} {}",
                longest_gap(&x, RATE),
                worst_click(&x)
            );
        }
        let (plain, own) = (10.0 * plain.log10(), 10.0 * own.log10());
        println!("{kind:?}: {own:.1} dBFS, the plain chorus {plain:.1}; on a beat {:.2}, the plain one {:.2}", on_beat[1], on_beat[0]);
        if (own - plain).abs() > 1.5 || on_beat[1] > 0.45 {
            off.push(kind);
        }
    }
    assert!(off.is_empty(), "{off:?}");
}

/// An alien wood's own: as loud as the plain chorus was, whichever world's; on no beat; now many of them, now few; two worlds' never alike.
#[test]
fn an_alien_wood_is_as_loud_as_before_keeps_no_beat_and_its_calls_run_through_it() {
    let mut off = Vec::new();
    for kind in [ChorusKind::Clicks, ChorusKind::Ticks, ChorusKind::Glass] {
        let (mut plain, mut own, mut beat, mut goes_by, mut its) = (0.0, 0.0, [0.0f32; 2], 0.0, [f32::MAX, f32::MIN]);
        for seed in 1..9 {
            let call = call_of(kind, &mut Stream::new(seed, 1));
            let was = round(|k| Gen::Chorus(Chorus::new(call, 2, k ^ seed, RATE)), 60.0);
            let x = round(|k| Gen::Strange(Strange::new(kind, call, k ^ seed)), 60.0);
            plain += 10f32.powf(0.1 * level(&was)) / 8.0;
            own += 10f32.powf(0.1 * level(&x)) / 8.0;
            beat = [beat[0] + beats(&was) / 8.0, beat[1] + beats(&x) / 8.0];
            let mut by: Vec<f32> = x.chunks(RATE as usize).map(level).collect();
            by.sort_by(f32::total_cmp);
            goes_by += (by[by.len() * 9 / 10] - by[by.len() / 10]) / 8.0;
            its = [its[0].min(level(&x)), its[1].max(level(&x))];
            assert!(x.iter().all(|v| v.is_finite() && v.abs() < 3.0) && longest_gap(&x, RATE) < 3.0, "{kind:?} {seed}: silent for {}", longest_gap(&x, RATE));
        }
        let (plain, own) = (10.0 * plain.log10(), 10.0 * own.log10());
        println!(
            "{kind:?}: {own:.1} dBFS ({:.1} to {:.1}), the plain chorus {plain:.1}; on a beat {:.2}, the plain one {:.2}; over {goes_by:.1} dB",
            its[0], its[1], beat[1], beat[0]
        );
        if (own - plain).abs() > 1.5 || beat[1] > 0.35 || goes_by < 3.0 || its[1] - its[0] > 7.0 {
            off.push(kind);
        }
    }
    assert!(off.is_empty(), "{off:?}");
}

/// The birds afar: one now and then in a slow hour, over one another at dawn, from silence to silence; each song the kind's own.
#[test]
fn birds_afar_sing_over_one_another_at_dawn_and_seldom_by_day() {
    let life::DroneOf::Flock(kinds, _) = (0..COVERS.len()).find_map(|c| lot_of(c, &world()).flock).expect("birds afar") else { panic!("no birds") };
    let sings = |busy: f32| {
        let x = round(
            |k| {
                let mut g = Gen::Flock(Flock::new(kinds, k, RATE));
                g.drive(Drive { a: busy, ..Drive::default() });
                g
            },
            90.0,
        );
        // (How much of the time one is heard.)
        let on = goes(&x).iter().filter(|l| **l > level(&x) - 15.0).count() as f32 / goes(&x).len() as f32;
        (level(&x), on, x.iter().fold(0.0f32, |m, v| m.max(v.abs())), worst_click(&x))
    };
    let (dawn, day) = (sings(1.0), sings(0.1));
    println!("birds afar at dawn {dawn:.2?}, by day {day:.2?}");
    assert!(dawn.1 > 0.6 && day.1 < 0.6 * dawn.1 && day.1 > 0.02 && dawn.2 < 3.0, "{dawn:?} {day:?}");
    assert!((-26.0..-14.0).contains(&dawn.0), "{}", dawn.0);
}

/// Bees, flies and midges, one by one past the ear: as loud as the bees' hum was, never for long as loud as they were a moment ago, now one near, now none.
#[test]
fn insects_on_the_wing_come_and_go_as_loud_as_the_plain_hum() {
    let plain = level(&round(|k| Gen::Drone(Drone::new(DroneKind::Bees(220.0), k, RATE)), 20.0));
    let mut off = Vec::new();
    for hz in [170.0, 220.0, 550.0] {
        let sides: Vec<_> = (0..6).map(|k| round(|s| Gen::Wings(Wings::new(hz, FEW, s ^ (k * 77))), 60.0)).collect();
        let own = 10.0 * (sides.iter().map(|x| 10f32.powf(0.1 * level(x))).sum::<f32>() / 6.0).log10();
        let one = played(Gen::Wings(Wings::new(hz, 2, 5)), 60.0);
        let mut by: Vec<f32> = one.chunks(RATE as usize).map(level).collect();
        by.sort_by(f32::total_cmp);
        let goes_by = by[by.len() * 9 / 10] - by[by.len() / 10];
        let (peak, click) = (sides.iter().flatten().fold(0.0f32, |m, v| m.max(v.abs())), worst_click(&one));
        println!("wings at {hz}: {own:.1} dBFS, the plain hum {plain:.1}; over {goes_by:.1} dB; its peak {peak:.2}, its worst step {click:.0}");
        if (own - plain).abs() > 1.5 || goes_by < 4.0 || peak > 3.0 || click > 45.0 {
            off.push(hz);
        }
    }
    assert!(off.is_empty(), "{off:?}");
}

/// The frogs of a water afar, whichever of their four calls they have: as loud as the plain chorus was, never silent, on no beat, more of them and then fewer.
#[test]
fn a_pond_afar_is_as_loud_as_the_plain_chorus_and_swells_on_no_beat() {
    let calls: Vec<_> = (1..200).map(|s| call_of(ChorusKind::Frogs, &mut Stream::new(s, 1))).collect();
    let mut off = Vec::new();
    for (name, is) in [("peeps", (2400.0, 3200.0)), ("trills", (1400.0, 2399.0)), ("croaks", (301.0, 900.0)), ("snores", (160.0, 300.0))] {
        let (mut plain, mut own, mut beat, mut goes_by, mut its) = (0.0, 0.0, 0.0, 0.0, [f32::MAX, f32::MIN]);
        for (seed, call) in calls.iter().filter(|c| c.hz >= is.0 && c.hz <= is.1).take(6).enumerate() {
            let was = round(|k| Gen::Chorus(Chorus::new(*call, 2, k ^ seed as u32, RATE)), 90.0);
            let x = round(|k| Gen::Swarm(Swarm::new(ChorusKind::Frogs, *call, k ^ seed as u32, RATE)), 90.0);
            plain += 10f32.powf(0.1 * level(&was)) / 6.0;
            own += 10f32.powf(0.1 * level(&x)) / 6.0;
            beat += beats(&x) / 6.0;
            let mut by: Vec<f32> = x.chunks(RATE as usize).map(level).collect();
            by.sort_by(f32::total_cmp);
            goes_by += (by[by.len() * 9 / 10] - by[by.len() / 10]) / 6.0;
            print!("{name} {:.0} Hz, {:.0}/s: {:.1} against {:.1}, worst step {:.0} dB; ", call.hz, call.rate, level(&x), level(&was), worst_click(&x));
            let sound = x.iter().all(|v| v.is_finite() && v.abs() < 3.0) && longest_gap(&x, RATE) < 0.05 && worst_click(&x) < 40.0;
            its = [its[0].min(level(&x)), its[1].max(level(&x))];
            if !sound {
                off.push(name);
            }
        }
        let (plain, own) = (10.0 * plain.log10(), 10.0 * own.log10());
        println!("\n{name}: {own:.1} dBFS, the plain chorus {plain:.1}; on a beat {beat:.2}; from second to second over {goes_by:.1} dB");
        // (Whichever its beat: a quick croak no fainter than a slow one.)
        if (own - plain).abs() > 1.5 || beat > 0.45 || goes_by < 2.0 || its[1] - its[0] > 5.0 {
            off.push(name);
        }
    }
    assert!(off.is_empty(), "{off:?}");
}

/// Open land with trees here and there: one on every place of a grid, 12 m apart.
struct Savanna([f32; 2]);
impl Land for Savanna {
    fn at(&self, east: f32, north: f32) -> Patch {
        let k = COVERS.iter().position(|c| c.name == "Mediterranean scrub").unwrap_or_else(|| panic!("no scrub"));
        within(Patch { trees: 0.3, grass: COVERS[k].grass, over: f32::INFINITY, of: Of::Cover(k as u8), ..BARE }, east.hypot(north))
    }
}
const TALL: f32 = 7.0;
impl Around for Savanna {
    fn ray(&self, _: Vec3, _: Vec3, _: f32) -> Option<Met> {
        None
    }
    fn ground(&self, _: f32, _: f32) -> Option<f32> {
        Some(-1.7)
    }
    fn tree(&self, at: [f32; 2], near: f32) -> Trees {
        let foot = [0, 1].map(|k| ((at[k] + self.0[k]) / 12.0).round() * 12.0 - self.0[k]);
        if (foot[0] - at[0]).hypot(foot[1] - at[1]) < near { Trees::Tree(Vec3::new(foot[0], -1.7, foot[1]), TALL) } else { Trees::None }
    }
}
fn world() -> World {
    let k = COVERS.iter().position(|c| c.name == "Mediterranean scrub").unwrap_or_else(|| panic!("no scrub"));
    let has = |w: &World, kind| lot_of(k, w).crowds.iter().flatten().any(|c| c.0.kind == kind);
    let of = |seed| World { biome: Biome::Forest, variant: None, lives: Life::Complex, habitability: 0.9, seed };
    (1..4000).map(of).find(|w| has(w, ChorusKind::Cicadas) && has(w, ChorusKind::Grasshoppers)).unwrap_or_else(|| panic!("no such world"))
}
struct Day {
    h: Hearing,
    rx: rtrb::Consumer<Order>,
    t: f64,
}
impl Day {
    fn new(own: &Own) -> Day {
        let (tx, rx) = rtrb::RingBuffer::new(8192);
        let mut h = Hearing::new(tx, Ears::Speakers(Layout::Stereo), Range::Normal, Arc::new(Clips::default()));
        h.world(&world());
        h.heard_by(own);
        Day { h, rx, t: 0.0 }
    }
    /// So many seconds at a place, the sun so high; the crowds begun meanwhile, their own and the plain ones.
    fn stands(&mut self, seconds: f32, at: [f32; 2], sun: f32, celsius: f32) -> [usize; 2] {
        let mut begun = [0; 2];
        for _ in 0..(seconds * 30.0) as usize {
            self.t += 1.0 / 30.0;
            let l = Listener { at: [f64::from(at[0]), 1.7, -f64::from(at[1])], ahead: [0.0, 0.0, -1.0], top: [0.0, 1.0, 0.0], up: [0.0, 1.0, 0.0], air: EARTH };
            let m = Moment { sun, rising: Some(false), season: None, celsius, wind: 1.0 };
            let spot = Spot { breeze: 1.0, high: 1.7, rough: 0.05, rise: 0.0, from: Vec3::X };
            self.h.beat(self.t, &l, &Savanna(at), &Savanna(at), &m, &spot);
            while let Ok(o) = self.rx.pop() {
                if let Order::BedOf(_, _, g) = o {
                    begun[0] += usize::from(matches!(g, Gen::Swarm(_)));
                    begun[1] += usize::from(matches!(g, Gen::Chorus(_)));
                }
            }
        }
        begun
    }
    fn near(&self, kind: ChorusKind) -> Vec<(Vec3, f32)> {
        let told = self.h.told();
        told.iter()
            .filter(|t| t.row.name == "an insect" && t.voice == Named::Chorus(kind))
            .filter_map(|t| if let Place::At(at) = t.place { Some((at, t.spl)) } else { None })
            .collect()
    }
}

#[test]
fn cicadas_sing_from_trees_that_stand_there_and_grasshoppers_in_the_grass_by_day() {
    let mut d = Day::new(&Own::whole(NIGHT));
    let begun = d.stands(12.0, [0.0; 2], 60.0, 29.0);
    let (cicadas, hoppers) = (d.near(ChorusKind::Cicadas), d.near(ChorusKind::Grasshoppers));
    println!("at noon, 29 degrees: cicadas {cicadas:.0?}; grasshoppers {hoppers:.0?}; crowds of their own, plain: {begun:?}");
    assert!(!cicadas.is_empty() && !hoppers.is_empty() && begun[0] >= 8 && begun[1] == 0);
    for (at, _) in &cicadas {
        let on = |v: f32| (v / 12.0 - (v / 12.0).round()).abs() < 0.01;
        assert!(on(at.x) && on(at.z) && (at.y - (0.5 * TALL - 1.7)).abs() < 0.1, "a cicada off its tree, {at:?}");
    }
    assert!(hoppers.iter().all(|(at, _)| at.y < -1.0 && at.length() < 20.0), "a grasshopper out of the grass");
    // (The near ones are heard over the crowd of their kind.)
    for (kind, near) in [(ChorusKind::Cicadas, &cicadas), (ChorusKind::Grasshoppers, &hoppers)] {
        let wide = d.h.told().iter().filter(|t| t.row.name == "chorus" && t.voice == Named::Chorus(kind)).map(|t| t.spl).fold(0.0, f32::max);
        let all = 10.0 * near.iter().map(|n| 10f32.powf(0.1 * n.1)).sum::<f32>().log10();
        println!("{kind:?}: near {all:.0} dB, the crowd {wide:.0}");
        assert!(all > wide - 2.0 && wide > 30.0, "{kind:?}: {all} dB near, {wide} afar");
    }
    d.stands(12.0, [0.0; 2], -30.0, 20.0);
    assert!(d.near(ChorusKind::Cicadas).is_empty() && d.near(ChorusKind::Grasshoppers).is_empty(), "the day's, by night");
    let mut plain = Day::new(&Own::default());
    let begun = plain.stands(12.0, [0.0; 2], 60.0, 29.0);
    assert!(begun[0] == 0 && begun[1] >= 8 && plain.near(ChorusKind::Cicadas).is_empty(), "{begun:?}");
    plain.h.heard_by(&Own::whole(NIGHT));
    let begun = plain.stands(3.0, [0.0; 2], 60.0, 29.0);
    assert!(begun[0] >= 8, "a crowd begun again as its own: {begun:?}");
}

#[test]
fn a_cicada_sings_for_long_and_a_grasshopper_in_short_strokes() {
    for (v, kind) in [(Voice::Cicada, ChorusKind::Cicadas), (Voice::Grasshopper, ChorusKind::Grasshoppers)] {
        let mut shares = Vec::new();
        for seed in 1..9 {
            let c = Caller::new((v, nature(v)), call_of(kind, &mut Stream::new(seed, 1)), (seed, 0), 0.0, pace(Warmth::None, 28.0));
            let g = goes(&played(Gen::Caller(c), 60.0));
            let most = g.iter().copied().fold(f32::MIN, f32::max);
            shares.push(g.iter().filter(|l| **l > most - 15.0).count() as f32 / g.len() as f32);
        }
        println!("{v:?}: heard {shares:.2?} of the time, by kind");
        let mean = shares.iter().sum::<f32>() / 8.0;
        assert!(if v == Voice::Cicada { mean > 0.4 } else { mean < 0.5 && mean > 0.05 }, "{v:?}: {mean}");
    }
}

/// Frightened in the middle of its song a cicada stops, and sings again as before: what it had not sung is not sung all at once.
#[test]
fn one_frightened_in_mid_song_comes_back_no_louder_and_one_just_come_is_heard_soon() {
    let clips = Clips::default();
    let (mut worst, mut soon) = (0.0f32, 0);
    for (v, kind) in [(Voice::Cicada, ChorusKind::Cicadas), (Voice::Grasshopper, ChorusKind::Grasshoppers)] {
        for seed in 1..13 {
            let mut g = Gen::Caller(Caller::new((v, nature(v)), call_of(kind, &mut Stream::new(seed, 1)), (seed, 0), 0.0, 1.0));
            let mut out = [0.0; 128];
            let (mut usual, mut after) = (0.0f32, 0.0f32);
            for k in 0..(120.0 * RATE / 128.0) as usize {
                let t = k as f32 * 128.0 / RATE;
                // (Hushed from the 60th second for half of every six.)
                let hushed = t > 60.0 && t % 6.0 < 3.0;
                g.drive(Drive { a: 1.0, b: f32::from(u8::from(hushed)), ..Drive::default() });
                g.fill(&mut out, &clips, RATE);
                let peak = out.iter().fold(0.0f32, |a, b| a.max(b.abs()));
                if t < 60.0 {
                    usual = usual.max(peak)
                } else {
                    after = after.max(peak)
                }
                soon += usize::from(k == (4.0 * RATE / 128.0) as usize && usual > 0.05);
            }
            worst = worst.max(after / usual);
        }
    }
    println!("after a fright, at the most {worst:.2} times as loud as ever before; {soon} of 24 heard within 4 s");
    assert!(worst < 1.2 && soon >= 12, "{worst} {soon}");
}
/// The warmer the higher, those near and their crowd alike.
#[test]
fn a_crowd_sings_at_the_pitch_of_those_near() {
    let call = call_of(ChorusKind::Crickets, &mut Stream::new(3, 1));
    let high = |mut g: Gen, warmth: f32| {
        g.drive(Drive { a: warmth, ..Drive::default() });
        let x = played(g, 20.0);
        // (Its middle, by how often it crosses nought.)
        x.windows(2).filter(|w| (w[0] < 0.0) != (w[1] < 0.0)).count() as f32 / 40.0
    };
    for warmth in [0.5, 1.0, 1.6] {
        let of = call.hz * f32::powf(warmth, 0.15);
        let crowd = high(Gen::Swarm(Swarm::new(ChorusKind::Crickets, call, 5, RATE)), warmth);
        println!("at a pace of {warmth}: a cricket near sings at {of:.0} Hz, the crowd at {crowd:.0}");
        assert!((crowd / of - 1.0).abs() < 0.03, "{crowd} for {of}");
    }
}

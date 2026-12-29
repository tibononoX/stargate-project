//! The air round one (`score/airs.rs`): a wood gives back what sounds in it, what comes from afar wavers, one's own way through the air is wind; the gate and the ships are
//! never touched by any of it.
use std::sync::Arc;

use base::glam::Vec3;
use sound::beds::{BARE, Land, Of, Patch};
use sound::clips::Clips;
use sound::covers::COVERS;
use sound::ears::{Ears, HEADS};
use sound::life::Moment;
use sound::loudness::Range;
use sound::made::Gen;
use sound::mixer::{Order, Placing};
use sound::place::{EARTH, Nothing};
use sound::score::{Hearing, Listener};
use sound::wind::Spot;

struct All(&'static str);
impl Land for All {
    fn at(&self, _: f32, _: f32) -> Patch {
        let k = COVERS.iter().position(|c| c.name == self.0).unwrap_or_else(|| panic!("no cover {}", self.0));
        Patch { trees: COVERS[k].trees, grass: COVERS[k].grass, of: Of::Cover(k as u8), ..BARE }
    }
}
/// The ear gone so fast (m/s) for 12 s over a land; a row played so far off (it goes along): how it is placed each tenth of a second once the ear is used to it, after 6 s; the wind's speeds told.
fn heard(row: &str, far: f64, land: &'static str, goes: f64) -> (Vec<Placing>, Vec<f32>) {
    let (tx, mut rx) = rtrb::RingBuffer::<Order>::new(4096);
    let mut h = Hearing::new(tx, Ears::Headphones(HEADS[1]), Range::Normal, Arc::new(Clips::default()));
    let (mut told, mut winds, mut ticket) = (Vec::new(), Vec::new(), None);
    let (mut its, mut last) = (None, None);
    for k in 0..120 {
        let t = f64::from(k) * 0.1;
        let at = [goes * t, 1.7, 0.0];
        let l = Listener { at, ahead: [0.0, 0.0, -1.0], top: [0.0, 1.0, 0.0], up: [0.0, 1.0, 0.0], air: EARTH };
        let m = Moment { sun: 40.0, rising: Some(true), season: None, celsius: 15.0, wind: 3.0 };
        let from = [at[0], 1.7, -far];
        if let Some(t) = ticket {
            h.moved(t, from);
        }
        h.beat(t, &l, &Nothing, &All(land), &m, &Spot { breeze: 6.0, high: 1.7, rough: 0.1, rise: 0.0, from: Vec3::X });
        if ticket.is_none() {
            while rx.pop().is_ok() {}
            ticket = Some(h.play(row, Some(from), 0.0, Gen::Silent, true));
        }
        while let Ok(o) = rx.pop() {
            match o {
                Order::Start(i, Gen::Silent, p) if its.is_none() => {
                    its = Some(i);
                    last = Some(p);
                }
                Order::Place(i, p) if its == Some(i) => last = Some(p),
                Order::BedDrive(0, d) if t > 2.0 => winds.push(d[0].a),
                _ => {}
            }
        }
        told.extend(last.filter(|_| t > 6.0));
    }
    assert!(told.len() > 50, "{row}: placed {} times", told.len());
    (told, winds)
}
/// How much more or less than another it goes, dB (the ear gets used to the gusts, and lets all out by turns more and less).
fn wavers(p: &[Placing], beside: &[Placing]) -> f32 {
    let db: Vec<f32> = p.iter().zip(beside).map(|(p, b)| 20.0 * (p.gain.max(1e-9) / b.gain.max(1e-9)).log10()).collect();
    let mean = db.iter().sum::<f32>() / db.len() as f32;
    (db.iter().map(|d| (d - mean).powi(2)).sum::<f32>() / db.len() as f32).sqrt()
}

#[test]
fn a_wood_gives_back_what_lives_in_it_and_nothing_of_the_gate_or_a_ship() {
    let of = |row, land| heard(row, 60.0, land, 0.0).0.iter().map(|p| p.bloom / p.gain.max(1e-9)).fold(0.0, f32::max);
    let [wood, open] = ["taiga", "steppe"].map(|l| of("song", l));
    println!("a song 60 m off: {wood:.2} of it from the wood, {open:.2} over the steppe");
    assert!(wood > 0.5 && open < 0.02);
    for row in ["chevron", "kawoosh", "wormhole", "dhd key", "engine", "breaks"] {
        assert_eq!(of(row, "taiga"), 0.0, "{row}");
    }
}
#[test]
fn what_is_far_wavers_and_the_gate_and_the_ships_do_not() {
    let of = |row, far| wavers(&heard(row, far, "steppe", 0.0).0, &heard(row, 3.0, "steppe", 0.0).0);
    let ([near, far], [gate, ship]) = ([6.0, 300.0].map(|m| of("song", m)), ["wormhole", "engine"].map(|r| of(r, 300.0)));
    println!("beside one at 3 m, a song strays by {near:.2} dB at 6 m, {far:.2} at 300; the wormhole {gate:.2}, an engine {ship:.2}");
    assert!(near < 0.4 && (0.8..4.5).contains(&far));
    assert!(gate < 0.6 * far && ship < 0.6 * far);
}
#[test]
fn one_who_runs_makes_ones_own_wind_and_a_jump_from_place_to_place_makes_none() {
    let most = |goes| heard("song", 5.0, "steppe", goes).1.iter().copied().fold(0.0f32, f32::max);
    let [still, runs, carried] = [0.0, 7.0, 200.0].map(most);
    println!("the wind at one's ears: {still:.1} m/s standing, {runs:.1} running into it, {carried:.1} carried off at 200 m/s");
    assert!(runs > still + 3.0 && (carried - still).abs() < 0.5);
}

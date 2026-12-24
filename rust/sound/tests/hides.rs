//! What hides a sound besides the hills, as proposed (docs/systems/sounds-proposed.md): no window, no world, no device.
use std::cell::Cell;
use std::sync::Arc;

use base::glam::Vec3;
use rules::environment::Biome;
use rules::system::Life;
use sound::beds::{BARE, DIRS, DISTS, Land, Of, Patch, Ring};
use sound::clips::Clips;
use sound::covers::COVERS;
use sound::ears::{Ears, Layout};
use sound::flowing::{Flowing, Voice, nature as water};
use sound::hides::{Thing, Veil, nature, past, through, woods};
use sound::life::Moment;
use sound::loudness::Range;
use sound::made::Gen;
use sound::place::{Around, EARTH, Met, NO_AIR, Nothing, Way, way};
use sound::proposed::{Proposed, Proposition, Set, read, written};
use sound::score::{Hearing, Listener, World};
use sound::wind::Spot;

const GATE: Vec3 = Vec3::new(0.0, 0.9, 6.0);
/// The way of a sound of 80 dB behind a thing, and with nothing there.
fn behind(at: Vec3, t: Thing) -> (Way, Way) {
    let open = way(at, 80.0, 0.5, &EARTH, &Nothing);
    let mut w = open;
    past(&mut w, at, &[t], &nature(Veil::Things), &EARTH);
    (w, open)
}

#[test]
fn behind_the_gate_the_far_side_is_dulled() {
    let at = Vec3::new(0.0, 0.5, 16.0);
    let (filled, open) = behind(at, Thing::Hoop(GATE, Vec3::Z, 3.4, 0.0));
    let (rest, _) = behind(at, Thing::Hoop(GATE, Vec3::Z, 3.4, 2.6));
    println!(
        "straight behind it: {:.1} dB, highs to {:.0} Hz; at rest {:.1} dB, {:.0} Hz; nothing there {:.1} dB, {:.0} Hz",
        filled.spl, filled.cut, rest.spl, rest.cut, open.spl, open.cut
    );
    assert!(open.spl - filled.spl > 8.0 && filled.cut < 3000.0, "an open gate hides what is behind it");
    assert!((open.spl - rest.spl).abs() < 0.1 && rest.cut == open.cut, "through its empty ring all is heard");
    // (Seen from the side, or with the sound on one's own side of it: nothing.)
    let (side, open) = behind(Vec3::new(-12.0, 0.5, 6.0), Thing::Hoop(GATE, Vec3::Z, 3.4, 0.0));
    assert!((open.spl - side.spl).abs() < 0.1);
    let (own, open) = behind(Vec3::new(1.0, 0.5, 4.0), Thing::Hoop(GATE, Vec3::Z, 3.4, 0.0));
    assert!((open.spl - own.spl).abs() < 0.1 && own.cut == open.cut);
}

#[test]
fn a_small_thing_hides_little_and_a_great_one_much() {
    let at = Vec3::new(0.0, 0.0, 12.0);
    let lost = |r: f32| {
        let (w, open) = behind(at, Thing::Ball(Vec3::new(0.0, 0.0, 5.0), r));
        (open.spl - w.spl, w.cut)
    };
    let all = [0.3, 0.8, 1.8, 4.0].map(lost);
    println!("a boulder of 0.3, 0.8, 1.8, 4 m between: {all:.1?} dB, Hz");
    assert!(all[0].0 < 2.5 && all[3].0 > 9.0, "{all:?}");
    assert!(all.windows(2).all(|w| w[1].0 >= w[0].0 && w[1].1 <= w[0].1), "{all:?}");
    // (Whoever stands against it, or in it, hears what is beside him as it is; no air, no change.)
    let mut w = way(at, 80.0, 0.5, &NO_AIR, &Nothing);
    let was = w;
    past(&mut w, at, &[Thing::Ball(Vec3::new(0.0, 0.0, 5.0), 4.0)], &nature(Veil::Things), &NO_AIR);
    assert_eq!(w, was);
}

#[test]
fn past_a_jumper_or_a_boulder_it_goes_and_comes_back_with_no_jump() {
    let jumper = Thing::Box(Vec3::ZERO, [Vec3::X, Vec3::Y, Vec3::Z], Vec3::new(4.55, 1.38, 1.8));
    for (name, thing) in [
        ("a jumper", jumper),
        ("a boulder", Thing::Ball(Vec3::ZERO, 1.8)),
        ("a gate", Thing::Hoop(Vec3::ZERO, Vec3::Z, 3.4, 2.6)),
        ("an open gate", Thing::Hoop(Vec3::ZERO, Vec3::Z, 3.4, 0.0)),
    ] {
        let walk: Vec<(f32, f32)> = (-150..=150)
            .map(|k| {
                let ear = Vec3::new(k as f32 * 0.1, 0.2, -5.0);
                let (w, open) = behind(Vec3::new(0.0, -0.4, 10.0) - ear, thing.moved(-ear));
                (open.spl - w.spl, w.cut.min(16_000.0))
            })
            .collect();
        let most = walk.iter().map(|w| w.0).fold(0.0, f32::max);
        let step = walk.windows(2).map(|w| (w[1].0 - w[0].0).abs()).fold(0.0, f32::max);
        let cut = walk.windows(2).map(|w| (w[1].1 / w[0].1).log2().abs()).fold(0.0, f32::max);
        println!("past {name}: {most:.1} dB lost at the most; the greatest step in 0.1 m {step:.2} dB, {cut:.2} octaves");
        assert!(walk[0].0 < 0.5 && walk[300].0 < 0.5, "{name} hides nothing from afar on its sides");
        assert!(step < 1.0 && cut < 0.8, "{name}: {step} dB, {cut} octaves in a tenth of a metre");
    }
}

#[test]
fn a_voice_deep_in_a_wood_is_soft_and_dull() {
    let k = COVERS.iter().position(|c| c.name == "woods").unwrap();
    let wood = Patch { trees: COVERS[k].trees, of: Of::Cover(k as u8), ..BARE };
    let r = Ring { here: wood, out: [[wood; DISTS.len()]; DIRS] };
    // (A clearing about the ear, the wood from 40 m on.)
    let clearing = Ring { here: BARE, out: std::array::from_fn(|_| std::array::from_fn(|j| if DISTS[j] < 40.0 { BARE } else { wood })) };
    let at = Vec3::new(60.0, 3.0, 80.0);
    let lost = |r: &Ring| {
        let open = way(at, 88.0, 0.0, &EARTH, &Nothing);
        let mut w = open;
        through(&mut w, woods(r, at), &nature(Veil::Woods));
        (woods(r, at), open.spl - w.spl, w.cut)
    };
    let (deep, edge, none) = (lost(&r), lost(&clearing), lost(&Ring { here: BARE, out: [[BARE; DISTS.len()]; DIRS] }));
    println!("100 m off, metres of wood, dB, Hz: deep in it {deep:.1?}, from its clearing {edge:.1?}, none {none:.1?}");
    assert!(deep.1 > 3.0 && deep.2 < 4000.0 && edge.1 < deep.1 && edge.1 > 1.0);
    assert!(none.0 == 0.0 && none.1 == 0.0);
    // (From high over the crowns, hardly any of it.)
    assert!(woods(&r, Vec3::new(60.0, -300.0, 80.0)) < 0.1 * deep.0);
}

#[test]
fn what_hides_is_proposed_in_words_too() {
    let p = read("hides woods # thicker\nloss 8\nhighs 20\n").unwrap();
    let Proposition::Hides(s) = p else { panic!("{p:?}") };
    assert_eq!(s.among(Veil::Woods, |v| v == Veil::Woods).1.loss, 8.0);
    // (The other kind keeps its own.)
    assert_eq!(s.among(Veil::Things, |v| v == Veil::Things).1, nature(Veil::Things));
    assert_eq!(read(&written(&p)).unwrap(), p);
    assert_eq!(read("hides own").unwrap(), Proposition::Hides(Set::OWN));
    assert_eq!(Proposed::default().hides, None);
}

/// An open gate six metres north; how often what stands there was asked.
struct Gate(Cell<u32>);
impl Around for Gate {
    fn ray(&self, _: Vec3, _: Vec3, _: f32) -> Option<Met> {
        None
    }
    fn things(&self, each: &mut dyn FnMut(Thing)) {
        self.0.set(self.0.get() + 1);
        each(Thing::Hoop(GATE, Vec3::Z, 3.4, 0.0));
    }
}
struct Flat;
impl Land for Flat {
    fn at(&self, _: f32, _: f32) -> Patch {
        BARE
    }
}
#[test]
fn the_game_does_not_ask_what_stands_near_and_a_tool_hears_it() {
    let heard = |proposed| {
        let (tx, mut rx) = rtrb::RingBuffer::new(4096);
        let mut h = Hearing::new(tx, Ears::Speakers(Layout::Stereo), Range::Normal, Arc::new(Clips::default()));
        h.world(&World { biome: Biome::Plains, variant: None, lives: Life::None, habitability: 0.0, seed: 3 });
        h.proposed = proposed;
        let gate = Gate(Cell::new(0));
        let l = Listener { at: [0.0, 1.7, 0.0], ahead: [0.0, 0.0, -1.0], top: [0.0, 1.0, 0.0], up: [0.0, 1.0, 0.0], air: EARTH };
        let m = Moment { sun: 30.0, rising: None, season: None, celsius: 15.0, wind: 1.0 };
        for k in 0..120 {
            if k == 2 {
                let g = Flowing::new((Voice::Brook, water(Voice::Brook)), 5, 0.3, 0.0, sound::RATE);
                h.play("bank", Some([0.0, 2.2, -16.0]), 0.0, Gen::Flowing(g), true);
            }
            h.beat(f64::from(k) / 60.0, &l, &gate, &Flat, &m, &Spot { breeze: 1.0, high: 1.7, rough: 0.05, rise: 0.0, from: Vec3::X });
            while rx.pop().is_ok() {}
        }
        (h.told().iter().find(|t| t.row.name == "bank").unwrap().spl, gate.0.get())
    };
    let (today, asked) = heard(Proposed::default());
    assert_eq!(asked, 0, "the game asks what stands near");
    let (new, asked) = heard(Proposed { hides: Some(Set::OWN), ..Proposed::default() });
    println!("a brook behind an open gate: {today:.1} dB as today, {new:.1} as proposed, asked {asked} times in two seconds");
    assert!(today - new > 8.0 && (2..=6).contains(&asked));
}

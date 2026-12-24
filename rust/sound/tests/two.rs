//! Two ways of hearing one place (`two.rs`): they stay in step, a swap makes no click, what comes out is handed back.
use std::sync::Arc;
use std::sync::atomic::Ordering;

use base::glam::Vec3;
use rules::environment::Biome;
use rules::system::Life;
use sound::beds::{BARE, Land, Of, Patch};
use sound::blown::Through;
use sound::clips::Clips;
use sound::ears::{Ears, HEADS};
use sound::layers::{Layer, Layers, Voice};
use sound::life::Moment;
use sound::loudness::Range;
use sound::own::Own;
use sound::place::{EARTH, Nothing};
use sound::render::{band, channel, level, worst_click};
use sound::score::{Hearing, Listener, World};
use sound::two::{Ends, Two};
use sound::wind::{BREEZE, Spot, rough_of};
use sound::{BLOCK, RATE};

/// Pines all round, their cover the fourth.
struct Pines;
impl Land for Pines {
    fn at(&self, _: f32, _: f32) -> Patch {
        Patch { trees: 0.7, grass: 0.4, of: Of::Cover(3), ..BARE }
    }
}
struct Heard {
    two: Two,
    ends: Ends,
    hearings: [Hearing; 2],
    now: f64,
}
impl Heard {
    fn new() -> Heard {
        let (ears, clips) = (Ears::Headphones(HEADS[1]), Arc::new(Clips::default()));
        let (two, mut ends) = Two::new(ears, RATE, &clips);
        let mut hearings = std::mem::replace(&mut ends.orders, [rtrb::RingBuffer::new(1).0, rtrb::RingBuffer::new(1).0]).map(|tx| Hearing::new(tx, ears, Range::Normal, clips.clone()));
        hearings.iter_mut().for_each(|h| h.world(&World { biome: Biome::Forest, variant: None, lives: Life::Complex, habitability: 0.8, seed: 11 }));
        Heard { two, ends, hearings, now: 0.0 }
    }
    fn on(&mut self, seconds: f32) -> Vec<f32> {
        let l = Listener { at: [0.0, 1.7, 0.0], ahead: [0.0, 0.0, -1.0], top: [0.0, 1.0, 0.0], up: [0.0, 1.0, 0.0], air: EARTH };
        let m = Moment { sun: 3.0, rising: Some(true), season: None, celsius: 14.0, wind: 1.0 };
        let spot = Spot { breeze: BREEZE, high: 1.7, rough: rough_of(0.7, 0.4, false), rise: 0.0, from: Vec3::Z };
        let mut out = vec![0.0; (seconds * RATE) as usize / BLOCK * BLOCK * 2];
        for (k, b) in out.chunks_mut(2 * BLOCK).enumerate() {
            if k % 6 == 0 {
                self.now += 6.0 * BLOCK as f64 / f64::from(RATE);
                self.hearings.iter_mut().for_each(|h| h.beat(self.now, &l, &Nothing, &Pines, &m, &spot));
            }
            self.two.block(b);
        }
        out
    }
    fn calls(&self) -> [Vec<(String, i32)>; 2] {
        [0, 1].map(|k| self.hearings[k].told().iter().filter(|t| matches!(t.voice, Voice::Song(_))).map(|t| (format!("{:?} {:?}", t.voice, t.place), t.spl as i32)).collect())
    }
}

/// The second hears the wind in the needles; its birds are the first's, at the same instants and places, however long they go on.
#[test]
fn two_ways_stay_in_step_and_part_only_where_they_were_told_to() {
    let mut h = Heard::new();
    h.hearings[1].heard_by(&Own::voiced());
    let mut sung = 0;
    // (Two minutes: a pine wood has few birds, one to three kinds, and those that answer sing in turns, then none for a while.)
    for _ in 0..240 {
        h.on(0.5);
        let [a, b] = h.calls();
        assert_eq!(a, b);
        sung += a.len();
    }
    assert!(sung > 10, "{sung} calls told");
    let voice = |k: usize| h.hearings[k].told().iter().find(|t| t.layer == Layer::Leaves).map(|t| t.voice);
    assert_eq!([voice(0), voice(1)], [Some(Voice::None), Some(Voice::Blown(Through::Needles))]);
}

/// The first alone is today's sound, sample for sample as one mixer plays it; the second let out is another, no click between them.
#[test]
fn a_swap_is_heard_at_once_with_no_click_and_what_came_out_is_handed_back() {
    let mut h = Heard::new();
    h.hearings.iter_mut().for_each(|h| h.layers = Layers::alone(Layer::Leaves));
    h.hearings[1].heard_by(&Own { brought: Some((Layers::alone(Layer::Leaves), 6.0)), ..Own::voiced() });
    let took = |h: &mut Heard| std::iter::from_fn(|| h.ends.came.pop().ok()).collect::<Vec<f32>>();
    h.on(3.0);
    took(&mut h);
    let first = h.on(0.9);
    assert_eq!(took(&mut h), first);
    h.ends.second.store(true, Ordering::Relaxed);
    let swapped = channel(&h.on(0.9), 2, 0);
    // (Long enough for its gusts to come and go.)
    let second = h.on(20.0);
    let (a, b) = (level(&channel(&first, 2, 0)), level(&channel(&second, 2, 0)));
    assert!(b > a + 5.0, "the crowns' wind, louder: {a:.1} then {b:.1}");
    // (Of another shape by pitch, whatever its loudness: a sigh in place of a hiss.)
    let shape = |x: &[f32]| [(100.0, 400.0), (400.0, 1600.0), (1600.0, 6400.0)].map(|(lo, hi)| band(x, lo, hi, RATE) - level(x));
    let (hiss, sigh) = (shape(&channel(&first, 2, 0)), shape(&channel(&second, 2, 0)));
    assert!(hiss.iter().zip(sigh).any(|(a, b)| (a - b).abs() > 3.0), "today's {hiss:.1?}, the needles {sigh:.1?}");
    assert!(worst_click(&swapped) < worst_click(&channel(&second, 2, 0)) + 6.0);
}

/// Another voice, another recording from the next beat on; a sound's level saved is its level at the ear.
#[test]
fn what_it_is_heard_by_changes_as_it_plays() {
    let mut h = Heard::new();
    h.on(1.0);
    let leaves = |h: &Heard| h.hearings[0].told().iter().find(|t| t.layer == Layer::Leaves).map_or(0.0, |t| t.spl);
    let was = leaves(&h);
    let mut own = Own::default();
    assert!(own.lay(sound::own::SOUNDS, "leaves", &[("level".into(), vec![9.0])]).is_empty());
    h.hearings[0].heard_by(&own);
    h.on(0.6);
    assert!((leaves(&h) - was - 9.0).abs() < 0.01, "{was} then {}", leaves(&h));
}

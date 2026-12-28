//! Through a gate and back out of it, then in for good, as the game tells it: for its test, and to be listened to (`examples/ride.rs`).
use std::sync::Arc;

use base::glam::Vec3;
use rules::environment::Biome;
use rules::system::Life;
use sound::RATE;
use sound::beds::{BARE, Land, Patch};
use sound::beyond::{Behind, Water};
use sound::clips::Clips;
use sound::dsp::smooth;
use sound::ears::Ears;
use sound::events::{Body, GateLoops, GateNow, body};
use sound::foley::Ground;
use sound::frame::Frame;
use sound::life::Moment;
use sound::loudness::Range;
use sound::place::{EARTH, Nothing};
use sound::render::Between;
use sound::ride::{Band, Riding, STILL, Told};
use sound::score::{Hearing, Listener};
use sound::wind::{BREEZE, Spot};

const AT: [f64; 3] = [6.4e6, 0.0, 0.0];
struct Meadow;
impl Land for Meadow {
    fn at(&self, _: f32, _: f32) -> Patch {
        Patch { grass: 0.8, ..BARE }
    }
}
/// In at 3 s, out again at 6, in for good at 9; taken at 10.5; all white at 22.5; out of the water there at 23.4.
pub const IN: f32 = 3.0;
pub const OUT: f32 = 6.0;
pub const AGAIN: f32 = 9.0;
pub const TAKEN: f32 = 10.5;
pub const WHITE: f32 = 22.5;
pub const THERE: f32 = 23.4;
pub const LONG: f32 = 28.0;

/// How far before the water one is at a time, m.
pub fn before(t: f32) -> f32 {
    let way: [[f32; 2]; 9] = [[0.0, 3.6], [IN, 0.0], [IN + 0.45, -0.45], [OUT - 0.4, -0.45], [OUT, 0.0], [OUT + 1.2, 1.4], [AGAIN - 1.2, 1.4], [AGAIN, 0.0], [TAKEN, -1.3]];
    if t >= TAKEN {
        return if t < THERE - 1.2 { -1.3 } else { (-1.3 + 1.3 / 1.2 * (t - THERE + 1.2)).min(0.7) };
    }
    way.windows(2).find(|w| t < w[1][0]).map_or(-1.3, |w| w[0][1] + (w[1][1] - w[0][1]) * (t - w[0][0]) / (w[1][0] - w[0][0]))
}
/// Led out through the water at `out` s by the way through that `pick` chooses, the game drawing so many frames a second; nothing else heard. (Its test's alone.)
#[allow(dead_code)]
pub fn led_out(clips: &Arc<Clips>, pick: u32, frames: f32, out: f32) -> Vec<f32> {
    let mut b = Between::new(Ears::Headphones(sound::ears::HEADS[1]), Range::Normal, clips.clone(), RATE);
    let f = Frame::at(AT, [1.0, 0.0, 0.0]);
    let (mut behind, mut told) = (Behind::default(), -1i32);
    let moment = Moment { sun: 40.0, rising: Some(false), season: None, celsius: 18.0, wind: 0.0 };
    let spot = Spot { breeze: 0.0, high: 1.7, rough: 0.03, rise: 0.0, from: Vec3::X };
    let Between { hearing: h, mixer, orders, .. } = &mut b;
    sound::render::render(mixer, out + 1.0, |m, t| {
        // (Told at each picture the game draws, and no sooner.)
        let frame = (t * frames) as i32;
        if std::mem::replace(&mut told, frame) != frame {
            let ways = |v: Vec3| f.planet_way(v);
            let l = Listener { at: f.planet(Vec3::ZERO), ahead: ways(Vec3::Z), top: ways(Vec3::Y), up: [1.0, 0.0, 0.0], air: EARTH };
            h.beat(f64::from(t), &l, &Nothing, &Meadow, &moment, &spot);
            let within = t < out;
            behind.set(h, &Water { ear: 0.0, body: within, near: 0.0, taken: None, out_in: within.then_some(out - t) }, pick);
            while let Ok(o) = orders.pop() {
                m.order(o);
            }
        }
    })
}
/// Heard so, one's own eyes the ear's place; `each`: what is heard at each beat, asked.
pub fn gone_through(clips: &Arc<Clips>, ears: Ears, mut each: impl FnMut(&Hearing, f32)) -> Vec<f32> {
    let mut b = Between::new(ears, Range::Normal, clips.clone(), RATE);
    b.hearing.world(&sound::score::World { biome: Biome::Plains, variant: None, lives: Life::None, habitability: 0.0, seed: 4 });
    let f = Frame::at(AT, [1.0, 0.0, 0.0]);
    let (mut behind, mut gate, mut told, mut strides) = (Behind::default(), GateLoops::default(), 0usize, 0u32);
    let moment = Moment { sun: 40.0, rising: Some(false), season: None, celsius: 18.0, wind: 4.0 };
    let spot = Spot { breeze: 0.8 * BREEZE, high: 1.7, rough: 0.03, rise: 0.0, from: Vec3::X };
    b.render(LONG, |h, t64| {
        let (t, z) = (t64 as f32, before(t64 as f32));
        let ways = |v: Vec3| f.planet_way(v);
        let l = Listener { at: f.planet(Vec3::new(0.0, 0.0, -z)), ahead: ways(Vec3::Z), top: ways(Vec3::Y), up: [1.0, 0.0, 0.0], air: EARTH };
        h.beat(t64, &l, &Nothing, &Meadow, &moment, &spot);
        let ring = f.planet(Vec3::new(0.0, 1.5, 0.0));
        let within = z < 0.0;
        // (Another gate there: its wormhole shuts a while after.)
        gate.set(h, &GateNow { at: ring, wormhole: true, iris: false, alarm: None, ring: None });
        let riding = (TAKEN..WHITE + 0.3).contains(&t);
        let near = if within { smooth(0.7, 1.3, -z) } else { 0.0 };
        behind.set(h, &Water { ear: f32::from(within), body: within, near, taken: riding.then_some(t - TAKEN), out_in: None }, 3);
        // (A step every 0.55 s, but where one stands or rides.)
        if !riding && (z - before(t + 0.05)).abs() > 1e-3 && t / 0.55 > strides as f32 {
            strides = (t / 0.55) as u32 + 1;
            body(h, Body::Step, if within { Ground::Pale } else { Ground::Grass }, 0.3, 0.0, Some(f.planet(Vec3::new(0.0, -1.6, -z))), strides);
        }
        if (TAKEN..WHITE + 1.15).contains(&t) {
            if told == 0 {
                h.ride(Told::Begins(77));
            }
            let s = t - TAKEN;
            h.ride(Told::Goes(Riding { t: s, leans: (s * 0.7).sin(), bend: 0.4, white: (s > 8.0).then_some(WHITE - TAKEN), ..STILL }));
            while told < 9 && 1.0 + 1.2 * (told as f32) < s + 8.0 {
                h.ride(Told::Passes(Band { at: 1.0 + 1.2 * told as f32, goes: if told % 3 == 0 { 9.0 } else { -7.5 }, long: 2.6, bright: 0.9 }));
                told += 1;
            }
        } else if t > WHITE {
            h.ride(Told::Over);
        }
        each(h, t);
    })
}

//! What the mixer costs, a part at a time, of one core and with no device: nothing playing, a point of each kind of source, a wide sound of each, the
//! full scene its test plays, the same once all of it has gone quiet; and the game's side, a beat. To be run alone on the machine:
//! `node F:/devWeb/stargate-react/scripts/turn.mjs --who=<you> --timing -- cargo run --profile live -p sound --example cost`.
mod kinds;

use std::sync::Arc;
use std::time::Instant;

use base::glam::{Quat, Vec3};
use rules::environment::Biome;
use rules::system::Life;
use sound::beds::{BARE, Land, Patch, Water};
use sound::clips::Clips;
use sound::ears::{Ears, HEADS, Layout};
use sound::life::Moment;
use sound::loudness::Range;
use sound::made::{Gen, Wind};
use sound::meter::Meter;
use sound::mixer::{HERE, Mixer, Order, POINTS, Placing, STREAMS, Sides, bed};
use sound::place::{EARTH, Nothing};
use sound::render::{Between, render};
use sound::score::{Listener, World};
use sound::shore::{Open, Shore};
use sound::wind::{BREEZE, Spot};
use sound::{BLOCK, RATE};

use kinds::{points, wides};

/// s of sound a setup is timed over, and how many times: the least is kept.
const LONG: f32 = 4.0;
const TIMES: usize = 5;
/// How many wide sounds are timed at once.
const WIDE: usize = 8;

/// A tone, then the jumper's, made.
fn clips() -> Arc<Clips> {
    let mut c = Clips::default();
    c.add("a tone".into(), (0..48_000).map(|k| (k as f32 * 0.05).sin()).collect(), RATE);
    Arc::new(c.made())
}
/// Per cent of a core, for a sound that plays on: `set` readies a mixer, `each` is called a block.
fn percent((clips, ears): (&Arc<Clips>, Ears), set: &dyn Fn(&mut Mixer), each: &dyn Fn(&mut Mixer, usize)) -> f32 {
    let mut m = Mixer::new(ears, RATE, clips.clone());
    set(&mut m);
    let mut out = vec![0.0; BLOCK * m.channels()];
    let blocks = (LONG * RATE) as usize / BLOCK;
    let mut least = f32::MAX;
    for _ in 0..TIMES {
        let from = Instant::now();
        for b in 0..blocks {
            each(&mut m, b);
            m.block(&mut out);
        }
        least = least.min(from.elapsed().as_secs_f32());
    }
    100.0 * least / LONG
}
fn about(i: usize) -> Placing {
    let a = i as f32 * 0.7;
    Placing { dir: Vec3::new(a.sin(), 0.1, a.cos()), gain: 0.2, late: 0.02 * i as f32, cut: 9000.0, send: 0.05, lfe: 0.02, ..HERE }
}
fn round() -> Sides {
    Sides { sides: std::array::from_fn(|k| (Vec3::new((k as f32).sin(), 0.0, (k as f32).cos()), 0.5)), spread: 0.3, gain: 0.3, cut: 8000.0, send: 0.05, lfe: 0.1 }
}
/// The scene of `a_full_scene_plays_with_no_gap_under_a_twentieth_of_a_core`, s of a core for a minute of it.
fn full_minute(clips: &Arc<Clips>, ears: Ears) -> f32 {
    let mut m = Mixer::new(ears, RATE, clips.clone());
    full(&mut m);
    let from = Instant::now();
    render(&mut m, 60.0, |m, t| m.order(Order::Head(Quat::from_rotation_y(t * 0.8))));
    from.elapsed().as_secs_f32()
}
fn full(m: &mut Mixer) {
    for i in 0..POINTS {
        m.order(Order::Start(i, Gen::Wind(Wind::new(i as u32 + 1, 5.0)), Placing { gain: 1.0, send: 0.3, lfe: 0.1, late: 0.0, ..about(i) }));
    }
    for b in 0..WIDE {
        let gens = std::array::from_fn(|k| {
            let seed = (b * 4 + k) as u32;
            if b % 2 == 0 { Gen::Open(Open::new(seed, 9.0, 9.0, RATE)) } else { Gen::Shore(Shore::new((seed, 11), 0.5, 9.0, 0.0, RATE)) }
        });
        bed(b, gens, Sides { send: 0.2, ..round() }).for_each(|o| m.order(o));
    }
    let mut room = sound::echoes::OPEN;
    (room.tail, room.tail_gain) = (1.5, 0.3);
    m.order(Order::Room(room));
}
struct Wood;
impl Land for Wood {
    fn at(&self, east: f32, north: f32) -> Patch {
        if (north - 25.0).abs() < 10.0 { Patch { water: Water::River(0.4), ..BARE } } else { Patch { trees: 0.7, grass: if east > 0.0 { 0.4 } else { 0.8 }, ..BARE } }
    }
}
/// A wood by a brook at dawn, as the game tells it: µs a beat of the game's side; per cent of a core of the mixer with it.
fn a_wood_at_dawn(clips: &Arc<Clips>, ears: Ears) -> (f32, f32) {
    let mut b = Between::new(ears, Range::Normal, clips.clone(), RATE);
    b.hearing.world(&World { biome: Biome::Forest, variant: None, lives: Life::Complex, habitability: 0.8, seed: 11 });
    let up = [0.0, 1.0, 0.0];
    let l = Listener { at: [0.0, 1.7, 0.0], ahead: [0.0, 0.0, -1.0], top: up, up, air: EARTH };
    let moment = Moment { sun: 2.0, rising: Some(true), season: None, celsius: 14.0, wind: 2.0 };
    let spot = Spot { breeze: BREEZE, high: 1.7, rough: 0.7, rise: 0.0, from: Vec3::X };
    let (mut beats, mut spent) = (0u32, 0.0f32);
    let from = Instant::now();
    let long = 40.0;
    b.render(long, |h, t| {
        let from = Instant::now();
        h.beat(t, &l, &Nothing, &Wood, &moment, &spot);
        spent += from.elapsed().as_secs_f32();
        beats += 1;
    });
    (1e6 * spent / beats as f32, 100.0 * (from.elapsed().as_secs_f32() - spent) / long)
}

fn main() {
    let all = [("headphones", Ears::Headphones(HEADS[1])), ("two speakers", Ears::Speakers(Layout::Stereo)), ("7.1", Ears::Speakers(Layout::Seven1))];
    let c = &clips();
    println!("per cent of one core, the least of {TIMES} times {LONG} s of sound; {}", all.map(|a| a.0).join(", "));
    let line = |name: &str, of: &dyn Fn(Ears) -> f32| println!("{name:<44}{}", all.map(|(_, e)| format!("{:>9.3}", of(e))).join(""));
    let nothing: Vec<f32> = all.iter().map(|(_, e)| percent((c, *e), &|_| {}, &|_, _| {})).collect();
    let bare = |e: Ears| all.iter().position(|a| a.1 == e).map_or(0.0, |k| nothing[k]);
    line("nothing playing", &bare);
    for (name, make) in points(c) {
        let long = LONG * RATE / BLOCK as f32;
        // (A phrase ends: each is begun again every second.)
        let start = |m: &mut Mixer| (0..POINTS).for_each(|i| m.order(Order::Start(i, make(i as u32 + 1), about(i))));
        let ends = matches!(make(1), Gen::Phrase(_) | Gen::Song(_) | Gen::Rare(_) | Gen::Beast(_));
        line(&format!("a point: {name}"), &|e| {
            (percent((c, e), &start, &|m, b| {
                if ends && b % (long / LONG) as usize == 0 {
                    start(m)
                }
            }) - bare(e))
                / POINTS as f32
        });
    }
    for (name, make) in wides() {
        let start = |m: &mut Mixer| (0..WIDE).for_each(|i| bed(i, std::array::from_fn(|k| make((i * STREAMS + k) as u32 + 1)), round()).for_each(|o| m.order(o)));
        line(&format!("a wide sound, four sides: {name}"), &|e| (percent((c, e), &start, &|_, _| {}) - bare(e)) / WIDE as f32);
    }
    line("the full scene of the test", &|e| full_minute(c, e).min(full_minute(c, e)) / 0.6);
    line("all quiet, some s after it", &|e| {
        percent(
            (c, e),
            &|m| {
                full(m);
                render(m, 0.5, |_, _| {});
                (0..POINTS).for_each(|i| m.order(Order::Stop(i)));
                (0..WIDE).for_each(|i| m.order(Order::BedStop(i)));
                render(m, 4.0, |_, _| {});
            },
            &|_, _| {},
        )
    });
    let wood = all.map(|(_, e)| a_wood_at_dawn(c, e));
    println!("{:<44}{}", "a wood at dawn by a brook, as the game has it", wood.map(|w| format!("{:>9.3}", w.1)).join(""));
    println!("the game's side of it: {:.1} µs a beat", wood.iter().map(|w| w.0).fold(f32::MAX, f32::min));
    let mut meter = Meter::new(all[0].1, RATE);
    let pcm: Vec<f32> = (0..(LONG * RATE) as usize * 2).map(|k| (k as f32 * 0.3).sin() * 0.3).collect();
    let from = Instant::now();
    pcm.chunks(BLOCK * 2).for_each(|b| meter.hear(b));
    println!("the loudness meter, two channels (a tool's, not the game's): {:.3}", 100.0 * from.elapsed().as_secs_f32() / LONG);
}

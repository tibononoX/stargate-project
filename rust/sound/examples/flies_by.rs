//! Each ship going by one who stands on the ground, written as recordings and told each quarter of a second: `cargo run --profile live -p sound --example flies_by -- <folder>`.
//! Slow and near, at a fly by's pace, fast, and as fast as each goes; from 6 s before it is at its nearest to 6 s after.
use std::sync::Arc;

use base::glam::Vec3;
use sound::RATE;
use sound::beds::{BARE, Land, Patch};
use sound::clips::Clips;
use sound::craft::Ship;
use sound::ears::{Ears, HEADS};
use sound::events::{Jumper, JumperNow, More};
use sound::frame::Frame;
use sound::life::Moment;
use sound::loudness::Range;
use sound::place::{EARTH, Nothing};
use sound::render::{Between, band, channel, level, worst_click, write_wav};
use sound::score::Listener;
use sound::wind::{BREEZE, Spot};

const AT: [f64; 3] = [6.4e6, 0.0, 0.0];
const NOON: Moment = Moment { sun: 40.0, rising: Some(false), season: None, celsius: 18.0, wind: 0.0 };
const STILL: Spot = Spot { breeze: BREEZE, high: 1.7, rough: 0.0002, rise: 0.0, from: Vec3::ZERO };
const HALF: f32 = 6.0;
struct Flat;
impl Land for Flat {
    fn at(&self, _: f32, _: f32) -> Patch {
        BARE
    }
}
/// So fast, m/s, so far off at its nearest, m; the most it goes there; so much faster each second, and as fast as that at its nearest.
fn goes_by(clips: &Arc<Clips>, ship: Ship, [fast, off, most, pushed]: [f32; 4]) -> Vec<f32> {
    let mut b = Between::new(Ears::Headphones(HEADS[1]), Range::Normal, clips.clone(), RATE);
    b.every = 1.0 / 60.0;
    let f = Frame::at(AT, [1.0, 0.0, 0.0]);
    let l = Listener { at: AT, ahead: f.planet_way(Vec3::Z), top: f.planet_way(Vec3::Y), up: [1.0, 0.0, 0.0], air: EARTH };
    let mut j = Jumper::default();
    // (From its left to its right before one, some of the way up.)
    b.render(2.0 * HALF, |h, t| {
        h.beat(t, &l, &Nothing, &Flat, &NOON, &STILL);
        let t = t as f32 - HALF;
        let at = Vec3::new(fast * t + pushed / 2.0 * t * t, 0.6 * off, 0.8 * off);
        let fast = fast + pushed * t;
        let flies = fast > 40.0;
        j.more(More {
            left: f.planet_way(Vec3::Z),
            nose: f.planet_way(Vec3::X),
            pods: Some(if flies { 1.0 } else { 0.0 }),
            moves: if flies { 0.0 } else { 1.0 },
            goes: f.planet_way(Vec3::X * fast),
            ship,
            ..More::default()
        });
        j.set(h, &JumperNow { up: 1.0, aboard: false, at: f.planet(at), strain: 0.35, press: (fast / most).powi(2).min(1.0) }, 77);
    })
}
fn main() {
    let folder = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "out/flies".into()));
    std::fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    let clips = Arc::new(Clips::default().made());
    for (name, ship, most) in [("jumper", Ship::Jumper, 510.0), ("teltak", Ship::Teltak, 408.0)] {
        for (how, fast, off, pushed) in [
            ("slow", 20.0, 15.0, 0.0),
            ("by", 80.0, 30.0, 0.0),
            ("fast", 200.0, 40.0, 0.0),
            ("fastest", most, 60.0, 0.0),
            ("fastest, far", most, 900.0, 0.0),
            ("through", 343.0, 150.0, 20.0),
        ] {
            let pcm = goes_by(&clips, ship, [fast, off, most, pushed]);
            write_wav(&folder.join(format!("{name} {how}.wav")), &pcm, 2, RATE).unwrap_or_else(|e| panic!("{e}"));
            let (l, r) = (channel(&pcm, 2, 0), channel(&pcm, 2, 1));
            let both: Vec<f32> = l.iter().zip(&r).map(|(a, b)| (a + b) / 2.0).collect();
            println!("{name} {how}, {fast} m/s, {off} m off: its worst click {:.0}", worst_click(&l));
            let each = |of: &dyn Fn(&[f32]) -> f32| both.chunks((0.5 * RATE) as usize).map(|x| format!("{:4.0}", of(x))).collect::<String>();
            println!("  all     {}", each(&level));
            println!("  lows    {}", each(&|x| band(x, 40.0, 160.0, RATE)));
            println!("  middle  {}", each(&|x| band(x, 300.0, 1200.0, RATE)));
            println!("  highs   {}", each(&|x| band(x, 2000.0, 8000.0, RATE)));
            let sides: String = l.chunks((0.5 * RATE) as usize).zip(r.chunks((0.5 * RATE) as usize)).map(|(a, b)| format!("{:4.0}", level(a) - level(b))).collect();
            println!("  left    {sides}");
        }
    }
}

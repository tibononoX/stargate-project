//! The ear in a ship's room whose air is its own: as ever while that is as the Earth's; emptied, only what comes through the floor and one's own body; a shut door before the hatch; the rush of air.
use std::sync::Arc;

use base::glam::Vec3;
use sound::RATE;
use sound::beds::{BARE, Land, Patch};
use sound::clips::Clips;
use sound::craft::{Does, Engine, Ship};
use sound::ears::{Ears, HEADS};
use sound::events::{self, Body, Jumper, JumperNow, Leaks, More};
use sound::foley::Ground;
use sound::frame::Frame;
use sound::life::Moment;
use sound::loudness::Range;
use sound::made::Gen;
use sound::place::{Air, EARTH, NO_AIR, Nothing};
use sound::render::{Between, band, channel, level};
use sound::score::{Hearing, Listener};
use sound::wind::{BREEZE, Spot};

const NOON: Moment = Moment { sun: 40.0, rising: Some(false), season: None, celsius: 18.0, wind: 0.0 };
const STILL: Spot = Spot { breeze: BREEZE, high: 1.7, rough: 0.0002, rise: 0.0, from: Vec3::ZERO };
struct Flat;
impl Land for Flat {
    fn at(&self, _: f32, _: f32) -> Patch {
        BARE
    }
}
fn made() -> Arc<Clips> {
    static MADE: std::sync::OnceLock<Arc<Clips>> = std::sync::OnceLock::new();
    MADE.get_or_init(|| Arc::new(Clips::default().made())).clone()
}
/// What is heard at the left ear, the world's air and the room's so (none: in the open): its level, and that of its highs, dB, its first half second left out; and how loud the loudest is at the ear as it ends, dB SPL, whatever the ear is used to.
fn heard(outside: Air, within: Option<Air>, mut each: impl FnMut(&mut Hearing, &Frame, f64)) -> [f32; 3] {
    let at = [6.4e6, 0.0, 0.0];
    let mut b = Between::new(Ears::Headphones(HEADS[1]), Range::Normal, made(), RATE);
    let f = Frame::at(at, [1.0, 0.0, 0.0]);
    let l = Listener { at, ahead: f.planet_way(Vec3::Z), top: f.planet_way(Vec3::Y), up: [1.0, 0.0, 0.0], air: outside };
    let mut most = f32::MIN;
    let pcm = b.render(2.0, |h, t| {
        h.in_air(within);
        h.beat(t, &l, &Nothing, &Flat, &NOON, &STILL);
        each(h, &f, t);
        most = h.told().iter().map(|t| t.spl).fold(f32::MIN, f32::max);
    });
    let left = channel(&pcm[RATE as usize..], 2, 0);
    [level(&left), band(&left, 1500.0, 6000.0, RATE), most]
}
fn thin(by: f32) -> Air {
    Air { density: 1.225 * by, ..EARTH }
}
/// Its engine from its cabin.
fn cabin(outside: Air, within: Option<Air>) -> [f32; 3] {
    let mut j = Jumper::default();
    heard(outside, within, move |h, f, _| {
        j.more(More { left: f.planet_way(-Vec3::X), nose: f.planet_way(Vec3::Z), ..More::default() });
        j.set(h, &JumperNow { up: 1.0, aboard: true, at: f.planet(Vec3::ZERO), strain: 0.6, press: 0.0 }, 9);
    })
}
#[test]
fn a_room_with_the_earths_air_is_heard_as_ever() {
    let (was, now, void) = (cabin(EARTH, None), cabin(EARTH, Some(EARTH)), cabin(NO_AIR, Some(EARTH)));
    assert!((was[0] - now[0]).abs() < 0.2 && (was[1] - now[1]).abs() < 0.2 && (was[0] - void[0]).abs() < 0.5, "{was:?} {now:?}, over a world without air {void:?}");
}
/// As its air goes it is quieter and quieter; with none left, what comes through the floor, dull.
#[test]
fn a_room_emptied_leaves_what_comes_through_the_floor() {
    let [full, half, third, none] = [1.0, 0.3, 0.02, 0.0].map(|by| cabin(EARTH, Some(thin(by))));
    // (The ear gets used to less: what comes out falls by less than what there is.)
    assert!(full[0] > half[0] && half[0] > third[0] + 1.0 && none[0] < full[0] - 8.0 && none[0] > -80.0, "{full:?} {half:?} {third:?} {none:?}");
    assert!(full[2] > half[2] + 4.0 && half[2] > third[2] + 4.0 && none[2] < full[2] - 11.0, "{full:?} {half:?} {third:?} {none:?}");
}
/// What is outside is not heard in a room without air; nor from the void in one that has some; one's own steps go by the room's.
#[test]
fn what_is_outside_comes_by_the_air_of_both() {
    let engine = |outside, within| {
        heard(outside, within, |h, f, t| {
            if t == 0.0 {
                let g = Engine::of((Ship::Jumper, &Ship::Jumper.voice()), h.clips(), 0, false, 3, RATE);
                h.play("engine", Some(f.planet(Vec3::new(0.0, 0.0, 20.0))), 0.0, Gen::Engine(g), true);
            }
        })[0]
    };
    let (open, both, room, void) = (engine(EARTH, None), engine(EARTH, Some(EARTH)), engine(EARTH, Some(NO_AIR)), engine(NO_AIR, Some(EARTH)));
    assert!((open - both).abs() < 0.2 && room < -90.0 && void < -90.0, "{open} {both} {room} {void}");
    let step = |outside, within| {
        heard(outside, within, |h, _, t| {
            if (t * 4.0).fract() < 0.02 {
                events::body(h, Body::Step, Ground::Metal, 0.5, 0.0, None, 3);
            }
        })[0]
    };
    let (land, cabin, empty) = (step(EARTH, None), step(NO_AIR, Some(EARTH)), step(EARTH, Some(NO_AIR)));
    assert!((land - cabin).abs() < 2.5 && empty < land - 2.0 && empty > -80.0, "a step on land {land}, in a cabin over the void {cabin}, in one emptied {empty}");
}
/// The hatch from the next room, the door between shut: quieter and duller.
#[test]
fn a_shut_door_muffles_the_hatch() {
    const PARKED: Does = Does { on: false, pods: 0.0, ramp: 0.0, lamps: [false; 4], slide: 0.0, door: 0.0, down: false };
    let hatch = |behind| {
        let mut j = Jumper::default();
        heard(EARTH, Some(EARTH), move |h, f, t| {
            j.more(More { left: f.planet_way(-Vec3::X), nose: f.planet_way(Vec3::Z), behind, ..More::default() });
            let now = JumperNow { up: 0.0, aboard: true, at: f.planet(Vec3::ZERO), strain: 0.0, press: 0.0 };
            j.set(h, &now, 9);
            j.does(h, &now, Does { ramp: if t > 0.1 { 0.3 } else { 0.0 }, ..PARKED });
        })
    };
    let (open, shut) = (hatch(0.0), hatch(1.0));
    assert!(shut[0] < open[0] - 4.0 && shut[1] < open[1] - 14.0, "{open:?}, behind a shut door {shut:?}");
}
/// The rush by an opening: loud while there is air to carry it, gone when nothing goes.
#[test]
fn air_is_heard_to_rush_out() {
    let rush = |within, kg: f32| {
        let mut j = Jumper::default();
        heard(NO_AIR, Some(within), move |h, f, _| {
            j.more(More { left: f.planet_way(-Vec3::X), nose: f.planet_way(Vec3::Z), ..More::default() });
            j.leaks(h, Some(Leaks { kg, wide: 0.05, off: [0.0, 0.0, -2.0], behind: 0.0 }), 4);
        })
    };
    let (full, little, thin, still) = (rush(EARTH, 10.0), rush(EARTH, 0.1), rush(thin(0.03), 10.0), rush(EARTH, 0.0));
    assert!(full[2] > little[2] + 14.0 && full[2] > thin[2] + 11.0 && still[0] < -90.0 && full[0] < -6.0, "{full:?} {little:?} {thin:?} {still:?}");
}
